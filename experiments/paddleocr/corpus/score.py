#!/usr/bin/env python3
"""PAD-002 scorer: match predicted lines to ground truth, report metrics.

Matching: predicted quads are matched to GT quads by IoU (>=0.5) with greedy
best-first assignment. Metrics per document and aggregated by slice:
- detection recall (GT lines with a matched prediction)
- mean IoU of matched pairs
- exact-line accuracy (normalized text equality)
- CER / WER over matched pairs (Levenshtein on characters/words)
Normalization: strip whitespace; case-sensitive by default (OCR fidelity).

Usage: python3 score.py --corpus . --pred ../results/native_small.json
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

# numpy/shapely are only needed for scoring; deferring them keeps this module
# importable (for pure helpers like load_split_map) on a bare interpreter.


def normalize(text: str) -> str:
    return re.sub(r"\s+", "", text)


def levenshtein(a: str, b: str) -> int:
    if len(a) < len(b):
        a, b = b, a
    prev = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        cur = [i]
        for j, cb in enumerate(b, 1):
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (ca != cb)))
        prev = cur
    return prev[-1]


def _polygon_area(poly) -> float:
    """Shoelace area of a simple polygon (list of [x, y])."""
    n = len(poly)
    if n < 3:
        return 0.0
    s = 0.0
    for i in range(n):
        x1, y1 = poly[i]
        x2, y2 = poly[(i + 1) % n]
        s += x1 * y2 - x2 * y1
    return abs(s) / 2.0


def _clip_polygon(subject, clip) -> list:
    """Sutherland-Hodgman clipping of ``subject`` by the convex ``clip``.

    Both polygons are normalized to counter-clockwise winding first, because
    the inside test assumes CCW (positive cross product).
    """
    def signed_area(poly):
        n = len(poly)
        s = 0.0
        for i in range(n):
            x1, y1 = poly[i]
            x2, y2 = poly[(i + 1) % n]
            s += x1 * y2 - x2 * y1
        return s / 2.0

    subject = list(subject)
    clip = list(clip)
    if signed_area(subject) < 0:
        subject.reverse()
    if signed_area(clip) < 0:
        clip.reverse()
    output = subject
    m = len(clip)
    for i in range(m):
        ax, ay = clip[i]
        bx, by = clip[(i + 1) % m]
        input_poly = output
        output = []
        if not input_poly:
            break
        def inside(p):
            return (bx - ax) * (p[1] - ay) - (by - ay) * (p[0] - ax) >= 0
        def intersect(p, q):
            # Intersection of segment p->q with the clip edge A->B.
            d1x, d1y = bx - ax, by - ay
            d2x, d2y = q[0] - p[0], q[1] - p[1]
            denom = d2x * d1y - d2y * d1x
            if denom == 0:
                return q  # parallel; keep the endpoint
            t = ((ax - p[0]) * d1y - (ay - p[1]) * d1x) / denom
            return [p[0] + t * d2x, p[1] + t * d2y]
        s = input_poly[-1]
        for e in input_poly:
            if inside(e):
                if not inside(s):
                    output.append(intersect(s, e))
                output.append(e)
            elif inside(s):
                output.append(intersect(s, e))
            s = e
    return output


def _iou_pure(q1, q2) -> float:
    """IoU of two quads via convex clipping; no external dependencies."""
    inter = _polygon_area(_clip_polygon(q1, q2))
    union = _polygon_area(q1) + _polygon_area(q2) - inter
    return inter / union if union > 0 else 0.0


def iou(q1, q2) -> float:
    try:
        from shapely.geometry import Polygon  # noqa: PLC0415

        p1, p2 = Polygon(q1), Polygon(q2)
        if not p1.is_valid or not p2.is_valid or p1.intersection(p2).area <= 0:
            return 0.0
        return p1.intersection(p2).area / p1.union(p2).area
    except ImportError:
        # shapely is optional; the pure clipper keeps scoring (and the CI
        # harness tests) runnable on a bare interpreter.
        return _iou_pure(q1, q2)
    except Exception:
        return 0.0


def score_doc(gt_lines, pred_lines, iou_thr=0.4):
    import numpy as np  # noqa: PLC0415

    pairs = []
    used = set()
    for p in sorted(pred_lines, key=lambda l: -l.get("score", 0)):
        best, best_iou = None, iou_thr
        for gi, g in enumerate(gt_lines):
            if gi in used:
                continue
            v = iou(g["quad"], p["quad"])
            if v >= best_iou:
                best, best_iou = gi, v
        if best is not None:
            used.add(best)
            pairs.append((best, p, best_iou))
    recall = len(pairs) / len(gt_lines) if gt_lines else 1.0
    mean_iou = float(np.mean([v for _, _, v in pairs])) if pairs else 0.0
    exact = cer_num = cer_den = wer_num = wer_den = 0
    for gi, p, _ in pairs:
        g, pr = normalize(gt_lines[gi]["text"]), normalize(p["text"])
        exact += int(g == pr)
        cer_num += levenshtein(g, pr)
        cer_den += max(len(g), 1)
        # Whitespace-split WER is meaningless for spaceless scripts (CJK);
        # skip those pairs and report WER over the remaining ones.
        g_raw, p_raw = gt_lines[gi]["text"], p["text"]
        if re.search(r"[\u3000-\u9fff\uff00-\uffef]", g_raw):
            continue
        gw, pw = g_raw.split(), p_raw.split()
        wer_num += levenshtein(gw, pw) if gw or pw else 0
        wer_den += max(len(gw), 1)
    return {"recall": recall, "mean_iou": mean_iou, "exact": exact / len(pairs) if pairs else 0.0,
            "cer": cer_num / cer_den if cer_den else 0.0,
            "wer": wer_num / wer_den if wer_den else 0.0,
            "gt_lines": len(gt_lines), "pred_lines": len(pred_lines), "matched": len(pairs)}


def abstention_metrics(gt_lines, pred_lines, iou_thr=0.4, score_thr=0.5):
    """Detection abstention and false fast-path acceptance (pure).

    A GT line with no matched prediction is a detection miss (abstention): the
    pipeline produced no region there. A matched prediction whose text is wrong
    is a false fast-path acceptance: the pipeline confidently returned a region
    but misrecognized it. ``score_thr`` is the confidence below which a matched
    line is treated as low-confidence (an abstention candidate) rather than a
    confident acceptance.
    """
    pairs = []
    used = set()
    for p in sorted(pred_lines, key=lambda l: -l.get("score", 0)):
        best, best_iou = None, iou_thr
        for gi, g in enumerate(gt_lines):
            if gi in used:
                continue
            v = iou(g["quad"], p["quad"])
            if v >= best_iou:
                best, best_iou = gi, v
        if best is not None:
            used.add(best)
            pairs.append((best, p, best_iou))
    matched_gt = {gi for gi, _, _ in pairs}
    gt_misses = len(gt_lines) - len(matched_gt)
    false_accepts = sum(
        1 for gi, p, _ in pairs
        if normalize(gt_lines[gi]["text"]) != normalize(p["text"])
    )
    low_conf = sum(1 for _, p, _ in pairs if p.get("score", 0) < score_thr)
    gt_n = len(gt_lines)
    return {
        "gt_lines": gt_n,
        "matched": len(pairs),
        "gt_misses": gt_misses,
        "false_accepts": false_accepts,
        "low_confidence": low_conf,
        "abstention_rate": gt_misses / gt_n if gt_n else 0.0,
        "false_accept_rate": false_accepts / len(pairs) if pairs else 0.0,
        "low_confidence_rate": low_conf / len(pairs) if pairs else 0.0,
    }


def aggregate(ms: list[dict]) -> dict:
    """Mean metrics over a list of per-document metric dicts (pure)."""
    import numpy as np  # noqa: PLC0415

    out = {k: round(float(np.mean([m[k] for m in ms])), 4)
           for k in ["recall", "mean_iou", "exact", "cer", "wer",
                     "abstention_rate", "false_accept_rate", "low_confidence_rate"]}
    out["det_ms"] = round(float(np.mean([m["det_ms"] for m in ms])), 1)
    out["rec_ms"] = round(float(np.mean([m["rec_ms"] for m in ms])), 1)
    return out


def load_split_map(manifest_path: Path) -> dict[str, str]:
    """Map fixture id -> split from a fixture-format corpus manifest (pure)."""
    manifest = json.loads(manifest_path.read_text())
    return {f["id"]: f["split"] for f in manifest.get("fixtures", [])}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--corpus", default=str(Path(__file__).resolve().parent))
    ap.add_argument("--pred", required=True)
    ap.add_argument("--out", default=None)
    ap.add_argument("--manifest", default=None,
                    help="corpus_manifest.json; enables per-split aggregation")
    ap.add_argument("--split", default=None,
                    help="restrict scoring to one split (development/validation/held-out)")
    ap.add_argument("--score-threshold", type=float, default=0.5,
                    help="confidence below which a matched line counts as low-confidence")
    args = ap.parse_args()

    corpus = Path(args.corpus)
    gt = {d["id"]: d for d in json.loads((corpus / "ground_truth.json").read_text())}
    preds = json.loads(Path(args.pred).read_text())

    # Resolve the split map. --split implies the manifest; default to the
    # corpus manifest when present so held-out-only runs need no extra flag.
    split_by_doc: dict[str, str] = {}
    manifest_path = Path(args.manifest) if args.manifest else corpus / "corpus_manifest.json"
    if args.split or manifest_path.is_file():
        if not manifest_path.is_file():
            print(f"manifest not found: {manifest_path}", file=sys.stderr)
            return 1
        split_by_doc = load_split_map(manifest_path)

    if args.split:
        preds = [p for p in preds if split_by_doc.get(p["id"]) == args.split]
        if not preds:
            print(f"no predictions in split '{args.split}'", file=sys.stderr)
            return 1

    per_doc, by_slice, by_split = {}, defaultdict(list), defaultdict(list)
    for p in preds:
        doc = gt[p["id"]]
        m = score_doc(doc["lines"], p["lines"])
        m["det_ms"], m["rec_ms"] = p["det_ms"], p["rec_ms"]
        m.update(abstention_metrics(doc["lines"], p["lines"], score_thr=args.score_threshold))
        split = split_by_doc.get(p["id"])
        if split:
            m["split"] = split
        per_doc[p["id"]] = m
        by_slice[doc["slice"]].append(m)
        if split:
            by_split[split].append(m)

    agg = {sl: aggregate(ms) for sl, ms in sorted(by_slice.items())}
    split_agg = {sp: aggregate(ms) for sp, ms in sorted(by_split.items())}

    # Record the prediction path relative to the corpus dir so reports never
    # leak local absolute paths (AGENTS.md data/privacy rule).
    try:
        pred_ref = str(Path(args.pred).resolve().relative_to(corpus.resolve()))
    except ValueError:
        pred_ref = Path(args.pred).name
    report = {"pred": pred_ref, "per_doc": per_doc, "by_slice": agg}
    if split_agg:
        report["by_split"] = split_agg
    if args.split:
        report["split_filter"] = args.split
    out = Path(args.out) if args.out else Path(args.pred).with_suffix(".scored.json")
    out.write_text(json.dumps(report, indent=2) + "\n")

    print(f"{'slice':<18}{'recall':>8}{'IoU':>7}{'exact':>8}{'CER':>8}{'WER':>8}"
          f"{'abst':>7}{'false':>7}{'lowcf':>7}{'det_ms':>9}{'rec_ms':>9}")
    for sl, m in agg.items():
        print(f"{sl:<18}{m['recall']:>8.3f}{m['mean_iou']:>7.3f}{m['exact']:>8.3f}"
              f"{m['cer']:>8.4f}{m['wer']:>8.4f}{m['abstention_rate']:>7.3f}"
              f"{m['false_accept_rate']:>7.3f}{m['low_confidence_rate']:>7.3f}"
              f"{m['det_ms']:>9.1f}{m['rec_ms']:>9.1f}")
    if split_agg:
        print(f"\n{'split':<18}{'recall':>8}{'IoU':>7}{'exact':>8}{'CER':>8}{'WER':>8}"
              f"{'abst':>7}{'false':>7}{'lowcf':>7}{'det_ms':>9}{'rec_ms':>9}")
        for sp, m in split_agg.items():
            print(f"{sp:<18}{m['recall']:>8.3f}{m['mean_iou']:>7.3f}{m['exact']:>8.3f}"
                  f"{m['cer']:>8.4f}{m['wer']:>8.4f}{m['abstention_rate']:>7.3f}"
                  f"{m['false_accept_rate']:>7.3f}{m['low_confidence_rate']:>7.3f}"
                  f"{m['det_ms']:>9.1f}{m['rec_ms']:>9.1f}")
    print(f"report: {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())