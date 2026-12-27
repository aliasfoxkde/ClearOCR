#!/usr/bin/env python3
"""PAD-003: native CPU PP-OCRv6 pipeline prototype on ONNX Runtime.

Implements the full detection+recognition contract validated against the
paddleocr.dev sample set (see docs/knowledge/PP_OCRV6.md):

- det: resize long side to <=960 rounded to a multiple of 32, normalize
  (x/255-0.5)/0.5, BGR CHW; DB postprocess thresh=0.2, box_thresh=0.45,
  unclip_ratio=1.4 (inner-scale expansion), min contour area 3.
- rec: perspective-crop the quad, resize to height 48 preserving aspect
  ratio (width capped at 3200), pad width to a multiple of 32 with black,
  normalize (x/255-0.5)/0.5, BGR CHW.
- CTC: logit index 0 is blank; index k>=1 maps to charset[k-1] where
  charset = inference.yml character_dict + [" "] (use_space_char).

This is a parity prototype, not production code.

Usage:
  python3 pipeline.py --tier small --corpus ../corpus --out ../results/native_small.json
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
import yaml

HERE = Path(__file__).resolve().parent
MODELS = HERE.parent / "models"

DET_THRESH = 0.2
DET_BOX_THRESH = 0.45
DET_UNCLIP_RATIO = 1.4
DET_MIN_SIZE = 3
REC_H = 48
REC_MAX_W = 3200


def load_session(path: Path) -> ort.InferenceSession:
    so = ort.SessionOptions()
    so.graph_optimization_level = ort.GraphOptimizationLevel.ORT_ENABLE_ALL
    return ort.InferenceSession(str(path), sess_options=so,
                                providers=["CPUExecutionProvider"])


def det_resize(img: np.ndarray, limit_side_len: int = 960):
    """DetResizeForTest (limit_type='max'): limit long side, round to
    multiple of 32. Returns (resized, (ratio_h, ratio_w)) where the ratios
    are the ACTUAL resize factors, matching PaddleOCR's data['shape']."""
    h, w = img.shape[:2]
    ratio = 1.0
    if max(h, w) > limit_side_len:
        ratio = limit_side_len / max(h, w)
    nh = max(32, int(round(h * ratio / 32)) * 32)
    nw = max(32, int(round(w * ratio / 32)) * 32)
    resized = cv2.resize(img, (nw, nh), interpolation=cv2.INTER_LINEAR)
    return resized, (nh / float(h), nw / float(w))


def normalize(img: np.ndarray):
    x = img.astype(np.float32) / 255.0
    x = (x - 0.5) / 0.5
    return x.transpose(2, 0, 1)[None]


def order_points(pts: np.ndarray) -> np.ndarray:
    """Order 4 points: TL, TR, BR, BL."""
    pts = np.array(pts, dtype=np.float32).reshape(-1, 2)
    s = pts.sum(axis=1)
    d = np.diff(pts, axis=1).ravel()
    return np.array([pts[np.argmin(s)], pts[np.argmin(d)],
                     pts[np.argmax(s)], pts[np.argmax(d)]], dtype=np.float32)


def unclip(poly: np.ndarray, ratio: float) -> np.ndarray:
    """DB unclip: offset the polygon outward by distance = area*ratio/perimeter.

    Miter join (sharp corners) instead of pyclipper's round join; equivalent
    for convex text polygons and avoids the pyclipper 1.4 / Python 3.13 issue.
    """
    poly = np.asarray(poly, dtype=np.float32).reshape(-1, 2)
    n = len(poly)
    if n < 3:
        return poly
    area = cv2.contourArea(poly)
    perimeter = cv2.arcLength(poly, True)
    if area <= 0 or perimeter <= 0:
        return poly
    distance = area * ratio / perimeter
    # Outward normals: rotate each edge direction by -90 deg (CCW polygon).
    edges = np.roll(poly, -1, axis=0) - poly
    normals = np.stack([edges[:, 1], -edges[:, 0]], axis=1)
    norms = np.linalg.norm(normals, axis=1, keepdims=True)
    normals = normals / np.maximum(norms, 1e-9)
    out = np.empty_like(poly)
    for i in range(n):
        n_prev, n_next = normals[(i - 1) % n], normals[i]
        bis = n_prev + n_next
        denom = float(np.dot(bis, n_next))
        if abs(denom) < 1e-6:  # degenerate 180-degree turn
            out[i] = poly[i] + distance * n_next
        else:
            out[i] = poly[i] + distance * bis / denom
    return out


def get_mini_boxes(contour: np.ndarray):
    """PaddleOCR get_mini_boxes: minAreaRect points ordered TL,TR,BR,BL."""
    bounding_box = cv2.minAreaRect(contour)
    points = sorted(list(cv2.boxPoints(bounding_box)), key=lambda x: x[0])
    index_1, index_2, index_3, index_4 = 0, 1, 2, 3
    if points[1][1] > points[0][1]:
        index_1, index_4 = 0, 1
    else:
        index_1, index_4 = 1, 0
    if points[3][1] > points[2][1]:
        index_2, index_3 = 2, 3
    else:
        index_2, index_3 = 3, 2
    box = [points[index_1], points[index_2], points[index_3], points[index_4]]
    return box, min(bounding_box[1])


def box_score_fast(bitmap: np.ndarray, box: np.ndarray) -> float:
    h, w = bitmap.shape[:2]
    box = box.reshape(-1, 2)
    xmin, xmax = int(np.clip(box[:, 0], 0, w - 1).min()), int(np.clip(box[:, 0], 0, w - 1).max())
    ymin, ymax = int(np.clip(box[:, 1], 0, h - 1).min()), int(np.clip(box[:, 1], 0, h - 1).max())
    mask = np.zeros((ymax - ymin + 1, xmax - xmin + 1), np.uint8)
    cv2.fillPoly(mask, [(box - [xmin, ymin]).astype(np.int32)], 1)
    return float(cv2.mean(bitmap[ymin:ymax + 1, xmin:xmax + 1], mask)[0])


def db_postprocess(pred: np.ndarray, ratio, img_shape):
    """DB postprocess matching PaddleOCR DBPostProcess -> (quad, score) list."""
    prob = pred[0, 0]
    bitmap = (prob > DET_THRESH).astype(np.uint8)
    contours, _ = cv2.findContours((bitmap * 255).astype(np.uint8),
                                   cv2.RETR_LIST, cv2.CHAIN_APPROX_SIMPLE)
    h0, w0 = img_shape[:2]
    results = []
    for cnt in contours:
        points, sside = get_mini_boxes(cnt)
        if sside < DET_MIN_SIZE:
            continue
        score = box_score_fast(prob, np.array(points))
        if score < DET_BOX_THRESH:
            continue
        box = unclip(np.array(points, dtype=np.float32), DET_UNCLIP_RATIO)
        box, sside = get_mini_boxes(box)
        if sside < DET_MIN_SIZE + 2:
            continue
        box = np.array(box, dtype=np.float32)
        box[:, 0] /= ratio[1]
        box[:, 1] /= ratio[0]
        box[:, 0] = np.clip(np.round(box[:, 0]), 0, w0 - 1)
        box[:, 1] = np.clip(np.round(box[:, 1]), 0, h0 - 1)
        results.append((box, score))
    results.sort(key=lambda r: (r[0][:, 1].min(), r[0][:, 0].min()))
    return results


def rec_crop(img: np.ndarray, quad: np.ndarray):
    """Perspective-crop a quad, resize to h=48 keeping aspect, pad to x32."""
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
    new_w = max(1, int(round(crop_w * REC_H / crop_h)))
    new_w = min(new_w, REC_MAX_W)
    crop = cv2.resize(crop, (new_w, REC_H), interpolation=cv2.INTER_LINEAR)
    pad_w = ((new_w + 31) // 32) * 32
    if pad_w > new_w:
        crop = cv2.copyMakeBorder(crop, 0, 0, 0, pad_w - new_w,
                                  cv2.BORDER_CONSTANT, value=(0, 0, 0))
    return normalize(crop)


def ctc_decode(logits: np.ndarray, charset: list[str]) -> tuple[str, float]:
    """Greedy CTC decode. Logit index 0 = blank; k>=1 maps to charset[k-1].

    Returns (text, mean max-softmax confidence over emitted steps).
    """
    idx = logits.argmax(axis=-1)
    # Softmax over the charset axis (axis 0) per timestep. The previous
    # axis=-1 normalized over the time axis, which is meaningless and made
    # every confidence collapse to ~0.
    p = np.exp(logits - logits.max(axis=0, keepdims=True))
    p /= p.sum(axis=0, keepdims=True)
    out, confs, prev = [], [], -1
    for i, c in enumerate(idx):
        if c > 0 and c != prev:
            d = c - 1
            if d < len(charset):
                out.append(charset[d])
                confs.append(float(p[i].max()))
        prev = c
    text = "".join(out)
    mean_conf = float(np.mean(confs)) if confs else 0.0
    return text, mean_conf


def run_pipeline(image_path: Path, det_sess, rec_sess, charset):
    img = cv2.imread(str(image_path))
    if img is None:
        raise ValueError(f"cannot read {image_path}")
    t0 = time.perf_counter()
    resized, ratio = det_resize(img)
    det_out = det_sess.run(None, {"x": normalize(resized)})[0]
    quads = db_postprocess(det_out, ratio, img.shape)
    t_det = time.perf_counter() - t0

    lines = []
    t1 = time.perf_counter()
    for quad, score in quads:
        crop = rec_crop(img, quad)
        logits = rec_sess.run(None, {"x": crop})[0][0]
        text, conf = ctc_decode(logits, charset)
        if text:
            lines.append({"text": text, "score": round(conf, 4),
                          "quad": quad.tolist()})
    t_rec = time.perf_counter() - t1
    return {"image": str(image_path), "det_ms": round(t_det * 1000, 1),
            "rec_ms": round(t_rec * 1000, 1), "lines": lines}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--tier", choices=["tiny", "small", "medium"], default="small")
    ap.add_argument("--corpus", default=str(HERE.parent / "corpus"))
    ap.add_argument("--out", default=None)
    args = ap.parse_args()

    corpus = Path(args.corpus)
    gt = json.loads((corpus / "ground_truth.json").read_text())
    mdir = MODELS / f"PaddlePaddle__PP-OCRv6_{args.tier}_det_onnx"
    rdir = MODELS / f"PaddlePaddle__PP-OCRv6_{args.tier}_rec_onnx"
    rec_yml = yaml.safe_load((rdir / "inference.yml").read_text())
    # PaddleOCR trains with use_space_char=true: space is appended AFTER the
    # base dictionary (index len(dict)); the HF inference.yml omits it.
    charset = rec_yml["PostProcess"]["character_dict"] + [" "]
    det_sess = load_session(mdir / "inference.onnx")
    rec_sess = load_session(rdir / "inference.onnx")

    results = []
    peak_rss_kb = 0
    for doc in gt:
        r = run_pipeline(corpus / doc["image"], det_sess, rec_sess, charset)
        r["id"] = doc["id"]
        r["slice"] = doc["slice"]
        results.append(r)
        peak_rss_kb = max(peak_rss_kb, resource.getrusage(resource.RUSAGE_SELF).ru_maxrss)
        print(f"{doc['id']}: {len(r['lines'])} lines det={r['det_ms']}ms rec={r['rec_ms']}ms",
              flush=True)

    out = Path(args.out) if args.out else HERE.parent / "results" / f"native_{args.tier}.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(results, indent=2, ensure_ascii=False) + "\n")
    print(f"written {out}")
    print(f"peak RSS: {peak_rss_kb / 1024:.1f} MB")
    return 0


if __name__ == "__main__":
    sys.exit(main())