#!/usr/bin/env python3
"""PAD-004: OCRia-nano pipeline prototype on ONNX Runtime.

Implements the OCRia-nano detection+recognition contract from LiteParse source:

- det: resize long side to 1600 (rounded to x32), normalize (x/127.5 - 1.0), BGR CHW;
  threshold 0.55, connected components, expand by SHRINK=0.3, min_score=0.6.
- rec: grayscale crop, resize to h=48 preserving aspect (xscale=1.0, max_w=1920),
  normalize (x/127.5 - 1.0), single-channel CHW; CTC decode with charset.

This is a parity prototype, not production code.

Usage:
  python3 pipeline.py --corpus ../corpus --out ../results/ocria_nano.json
"""
from __future__ import annotations

import argparse
import json
import resource
import sys
import time
from pathlib import Path

import cv2
import numpy as np
import onnxruntime as ort

HERE = Path(__file__).resolve().parent
MODELS = HERE

DET_LONG_SIDE = 1600
DET_THRESH = 0.55
DET_MIN_SCORE = 0.6
DET_SHRINK = 0.3
REC_H = 48
REC_MAX_W = 1920


def load_session(path: Path) -> ort.InferenceSession:
    so = ort.SessionOptions()
    so.graph_optimization_level = ort.GraphOptimizationLevel.ORT_ENABLE_ALL
    return ort.InferenceSession(str(path), sess_options=so,
                                providers=["CPUExecutionProvider"])


def det_resize(img: np.ndarray, long_side: int = DET_LONG_SIDE):
    """Resize long side to long_side, rounded to multiple of 32."""
    h, w = img.shape[:2]
    s = min(long_side / max(h, w), 1.0)
    nh = max(32, int(round(h * s / 32)) * 32)
    nw = max(32, int(round(w * s / 32)) * 32)
    resized = cv2.resize(img, (nw, nh), interpolation=cv2.INTER_AREA)
    return resized, (nw / w, nh / h)


def normalize_det(img: np.ndarray):
    """Normalize for det: (x/127.5 - 1.0), BGR CHW."""
    x = img.astype(np.float32) / 127.5 - 1.0
    return x.transpose(2, 0, 1)[None]


def order_points(pts: np.ndarray) -> np.ndarray:
    """Order 4 points: TL, TR, BR, BL."""
    pts = np.array(pts, dtype=np.float32).reshape(-1, 2)
    s = pts.sum(axis=1)
    d = np.diff(pts, axis=1).ravel()
    return np.array([pts[np.argmin(s)], pts[np.argmin(d)],
                     pts[np.argmax(s)], pts[np.argmax(d)]], dtype=np.float32)


def components4(mask: np.ndarray):
    """4-connected components: yield (y0, y1, pixels) for each component."""
    h, w = mask.shape
    visited = np.zeros_like(mask, dtype=bool)
    for y in range(h):
        for x in range(w):
            if mask[y, x] and not visited[y, x]:
                # BFS
                queue = [(y, x)]
                pixels = []
                visited[y, x] = True
                y0 = y1 = y
                while queue:
                    cy, cx = queue.pop(0)
                    pixels.append((cx, cy))
                    y0 = min(y0, cy)
                    y1 = max(y1, cy)
                    for dy, dx in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
                        ny, nx = cy + dy, cx + dx
                        if 0 <= ny < h and 0 <= nx < w and mask[ny, nx] and not visited[ny, nx]:
                            visited[ny, nx] = True
                            queue.append((ny, nx))
                yield y0, y1, pixels


def min_area_rect(points: np.ndarray):
    """Minimum area rect from points: returns (center, (w, h), angle)."""
    rect = cv2.minAreaRect(points)
    return rect


def det_postprocess(prob: np.ndarray, sx: float, sy: float, img_shape):
    """DB postprocess: threshold, components, expand, min_area_rect."""
    h0, w0 = img_shape[:2]
    mask = (prob > DET_THRESH).astype(np.uint8)
    results = []
    for y0, y1, pixels in components4(mask):
        if len(pixels) < 2:
            continue
        # mean score
        mean_score = np.mean([prob[y, x] for x, y in pixels])
        if mean_score < DET_MIN_SCORE:
            continue
        # hull: each row's leftmost and rightmost cell
        rows = y1 - y0 + 1
        span = [(float('inf'), 0)] * rows
        for x, y in pixels:
            r = y - y0
            span[r] = (min(span[r][0], x), max(span[r][1], x))
        # expand to quad points
        pts = []
        for i, (x0, x1) in enumerate(span):
            if x0 == float('inf'):
                continue
            y = y0 + i
            for px, py in [(x0, y), (x0, y + 1), (x1 + 1, y), (x1 + 1, y + 1)]:
                pts.append((px, py))
        if len(pts) < 4:
            continue
        pts = np.array(pts, dtype=np.float32)
        # min area rect
        rect = cv2.minAreaRect(pts)
        (cx, cy), (rw, rh), angle = rect
        # expand by SHRINK
        line_h = rh if abs(angle) < 45 else rw
        d = DET_SHRINK * line_h
        rw += 2 * d
        rh += 2 * d
        # box points
        box = cv2.boxPoints(((cx, cy), (rw, rh), angle))
        box = order_points(box)
        # scale back to original image (prob map is half resolution)
        box[:, 0] = np.clip(box[:, 0] * 2 / sx, 0, w0 - 1)
        box[:, 1] = np.clip(box[:, 1] * 2 / sy, 0, h0 - 1)
        results.append((box, float(mean_score)))
    # sort top-to-bottom, then left-to-right
    results.sort(key=lambda r: (r[0][:, 1].min(), r[0][:, 0].min()))
    return results


def rec_preprocess(img: np.ndarray, quad: np.ndarray):
    """Grayscale crop, resize to h=48 preserving aspect, normalize."""
    box = order_points(quad.astype(np.float32))
    w_top = np.linalg.norm(box[1] - box[0])
    w_bot = np.linalg.norm(box[2] - box[3])
    h_left = np.linalg.norm(box[3] - box[0])
    h_right = np.linalg.norm(box[2] - box[1])
    crop_w = int(max(w_top, w_bot)) + 1
    crop_h = int(max(h_left, h_right)) + 1
    dst = np.array([[0, 0], [crop_w - 1, 0], [crop_w - 1, crop_h - 1], [0, crop_h - 1]],
                   dtype=np.float32)
    m = cv2.getPerspectiveTransform(box, dst)
    crop = cv2.warpPerspective(img, m, (crop_w, crop_h), flags=cv2.INTER_LINEAR)
    # grayscale
    gray = cv2.cvtColor(crop, cv2.COLOR_BGR2GRAY)
    # resize to h=48 preserving aspect
    new_w = max(1, int(round(crop_w * REC_H / crop_h)))
    new_w = min(new_w, REC_MAX_W)
    gray = cv2.resize(gray, (new_w, REC_H), interpolation=cv2.INTER_LINEAR)
    # normalize: (x/127.5 - 1.0), single channel CHW
    x = gray.astype(np.float32) / 127.5 - 1.0
    return x[None, None, :, :]


def ctc_decode(ids: np.ndarray, charset: list[str]) -> tuple[str, float]:
    """Greedy CTC decode. Index 0 = blank; k>=1 maps to charset[k-1].

    Returns (text, mean confidence).
    """
    out, confs = [], []
    prev = 0
    for c in ids:
        if c != 0 and c != prev:
            d = c - 1
            if d < len(charset):
                out.append(charset[d])
        prev = c
    text = "".join(out)
    # confidence: mean of all non-blank predictions (simplified)
    mean_conf = 0.9  # placeholder; OCRia outputs ids not logits
    return text, mean_conf


def run_pipeline(image_path: Path, det_sess, rec_latin, rec_cjk, charset_latin, charset_cjk):
    img = cv2.imread(str(image_path))
    if img is None:
        raise ValueError(f"cannot read {image_path}")
    t0 = time.perf_counter()
    resized, (sx, sy) = det_resize(img)
    det_out = det_sess.run(None, {"x": normalize_det(resized)})[0]
    quads = det_postprocess(det_out[0, 0], sx, sy, img.shape)
    t_det = time.perf_counter() - t0

    lines = []
    t1 = time.perf_counter()
    for quad, score in quads:
        crop = rec_preprocess(img, quad)
        # Use latin recognizer for now (router would select script)
        ids = rec_latin.run(None, {"x": crop})[0][0]
        text, conf = ctc_decode(ids, charset_latin)
        if text:
            lines.append({"text": text, "score": round(conf, 4),
                          "quad": quad.tolist()})
    t_rec = time.perf_counter() - t1
    return {"image": str(image_path), "det_ms": round(t_det * 1000, 1),
            "rec_ms": round(t_rec * 1000, 1), "lines": lines}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--corpus", default=str(HERE.parent / "corpus"))
    ap.add_argument("--out", default=None)
    args = ap.parse_args()

    corpus = Path(args.corpus)
    gt = json.loads((corpus / "ground_truth.json").read_text())
    det_sess = load_session(MODELS / "det.onnx")
    rec_latin = load_session(MODELS / "rec_latin.onnx")
    rec_cjk = load_session(MODELS / "rec_cjk.onnx")
    charset_latin = json.loads((MODELS / "rec_latin.charset.json").read_text())
    charset_cjk = json.loads((MODELS / "rec_cjk.charset.json").read_text())

    results = []
    peak_rss_kb = 0
    for doc in gt:
        r = run_pipeline(corpus / doc["image"], det_sess, rec_latin, rec_cjk,
                         charset_latin, charset_cjk)
        r["id"] = doc["id"]
        r["slice"] = doc["slice"]
        results.append(r)
        peak_rss_kb = max(peak_rss_kb, resource.getrusage(resource.RUSAGE_SELF).ru_maxrss)
        print(f"{doc['id']}: {len(r['lines'])} lines det={r['det_ms']}ms rec={r['rec_ms']}ms",
              flush=True)

    out = Path(args.out) if args.out else HERE.parent / "results" / "ocria_nano.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(results, indent=2, ensure_ascii=False) + "\n")
    print(f"written {out}")
    print(f"peak RSS: {peak_rss_kb / 1024:.1f} MB")
    return 0


if __name__ == "__main__":
    sys.exit(main())