#!/usr/bin/env python3
"""Calibrate the selective router's accept threshold (APP-026).

Sweeps the router acceptance threshold over a corpus split and reports the
risk/coverage tradeoff:

- **coverage**: fraction of ground-truth lines matched (IoU >= 0.5) by an
  accepted classical line.
- **risk** (false fast-path acceptance rate): fraction of accepted lines
  whose text does not exactly match the matched ground-truth line.

Method
------
The classical engine's glyph scores are template similarity values that do
not depend on the acceptance threshold. The router accepts a line iff every
glyph score is >= the threshold (``router.rs::line_is_uncertain``). So we run
the engine once per fixture at ``--min-score 0.0`` (all glyphs accepted, no
replacement characters), record per-glyph scores, and evaluate every
threshold offline. This is exactly equivalent to running the router at each
threshold, without N subprocess runs per fixture.

Line matching uses the same greedy best-first IoU assignment as ``score.py``
(reused via import), so calibration metrics are comparable to benchmark
metrics.

Usage
-----
  python3 calibrate_router.py                          # Tier-C validation split
  python3 calibrate_router.py --split development      # other split
  python3 calibrate_router.py --corpus . --split held-out

Results are written next to the corpus manifest as ``router_calibration.json``
(or ``--out``). The report records the split, fixture count and line count so
measurements are never presented without their provenance.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path
from typing import Dict, List

HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parent.parent.parent
BINARY = REPO_ROOT / "target" / "release" / "clearocr"

sys.path.insert(0, str(HERE))
from score import iou, normalize  # noqa: E402

# Threshold sweep: fine-grained around the default (0.66), coarse at the ends.
DEFAULT_THRESHOLDS = [
    0.30, 0.40, 0.50, 0.55, 0.60, 0.62, 0.64, 0.66, 0.68, 0.70,
    0.75, 0.80, 0.85, 0.90, 0.95,
]


def load_manifest(corpus_dir: Path) -> Dict:
    with open(corpus_dir / "corpus_manifest.json") as f:
        return json.load(f)


def load_ground_truth(corpus_dir: Path) -> Dict[str, Dict]:
    """Load ground truth indexed by fixture ID (same logic as measure_router)."""
    gt: Dict[str, Dict] = {}
    single = corpus_dir / "ground_truth.json"
    if single.exists():
        with open(single) as f:
            for item in json.load(f):
                gt[item["id"]] = item
    gt_dirs = [corpus_dir, corpus_dir / "fixtures"]
    for gt_file in sorted(f for d in gt_dirs for f in d.glob("ground_truth_*.json")):
        fixture_id = gt_file.stem[len("ground_truth_"):]
        with open(gt_file) as f:
            data = json.load(f)
        if isinstance(data, list):
            for item in data:
                gt.setdefault(item["id"], item)
        elif isinstance(data, dict):
            gt.setdefault(data.get("id", fixture_id), data)
    return gt


def run_ocr_all_glyphs(image_path: Path) -> Dict:
    """Run OCR with min-score 0.0 so every glyph keeps its real character."""
    if not BINARY.exists():
        raise RuntimeError(
            f"Binary not found: {BINARY}. Run 'cargo build --release --bin clearocr' first."
        )
    result = subprocess.run(
        [str(BINARY), str(image_path), "--json", "--min-score", "0.0"],
        capture_output=True,
        text=True,
        timeout=300,
    )
    if result.returncode != 0:
        raise RuntimeError(f"OCR failed: {result.stderr}")
    return json.loads(result.stdout)


def bounds_to_quad(bounds: Dict) -> List[List[float]]:
    """Convert a BoundingBox to a quad in the same order as GT quads."""
    x, y = bounds["x"], bounds["y"]
    x1 = x + bounds["width"]
    y1 = y + bounds["height"]
    return [[x, y], [x1, y], [x1, y1], [x, y1]]


def collect_lines(doc: Dict) -> List[Dict]:
    """Extract per-line text, quad and minimum glyph score from a document."""
    lines = []
    for page in doc.get("pages", []):
        for line in page.get("lines", []):
            glyphs = line.get("glyphs", [])
            min_score = min((g.get("score", 0.0) for g in glyphs), default=0.0)
            lines.append({
                "text": line.get("text", ""),
                "quad": bounds_to_quad(line["bounds"]),
                "min_score": min_score,
            })
    return lines


def greedy_match(pred_lines: List[Dict], gt_lines: List[Dict], iou_thr: float = 0.5):
    """Greedy best-first IoU matching, same algorithm as score.py.

    Returns list of (gt_index, pred_index, iou) pairs.
    """
    candidates = []
    for pi, p in enumerate(pred_lines):
        best_gi, best_iou = None, iou_thr
        for gi, g in enumerate(gt_lines):
            v = iou(g["quad"], p["quad"])
            if v >= best_iou:
                best_gi, best_iou = gi, v
        if best_gi is not None:
            candidates.append((best_gi, pi, best_iou))
    # Best-first assignment: highest IoU first, each GT/pred used once.
    candidates.sort(key=lambda c: -c[2])
    used_gt, used_pred, pairs = set(), set(), []
    for gi, pi, v in candidates:
        if gi in used_gt or pi in used_pred:
            continue
        used_gt.add(gi)
        used_pred.add(pi)
        pairs.append((gi, pi, v))
    return pairs


def evaluate_threshold(
    fixture_lines: List[Dict],
    gt_lines: List[Dict],
    threshold: float,
) -> Dict:
    """Evaluate one threshold on one fixture's lines."""
    accepted = [ln for ln in fixture_lines if ln["min_score"] >= threshold]
    pairs = greedy_match(accepted, gt_lines)

    matched_gt = len(pairs)
    false_fast_path = 0
    for gi, pi, _ in pairs:
        if normalize(accepted[pi]["text"]) != normalize(gt_lines[gi]["text"]):
            false_fast_path += 1

    return {
        "total_lines": len(fixture_lines),
        "accepted_lines": len(accepted),
        "matched_gt_lines": matched_gt,
        "false_fast_path": false_fast_path,
    }


def calibrate(corpus_dir: Path, split: str, thresholds: List[float]) -> Dict:
    manifest = load_manifest(corpus_dir)
    fixtures = [f for f in manifest.get("fixtures", []) if f.get("split") == split]
    if not fixtures:
        raise SystemExit(f"No fixtures with split '{split}' in {corpus_dir}")

    ground_truth = load_ground_truth(corpus_dir)

    # Run each fixture once at min-score 0.0 and collect lines.
    fixture_data = []
    for fixture in fixtures:
        image_path = corpus_dir / fixture["image"]
        if not image_path.exists():
            print(f"Warning: missing image {image_path}", file=sys.stderr)
            continue
        try:
            doc = run_ocr_all_glyphs(image_path)
        except Exception as e:
            print(f"Warning: failed to process {image_path}: {e}", file=sys.stderr)
            continue
        gt_lines = ground_truth.get(fixture["id"], {}).get("lines", [])
        fixture_data.append({
            "id": fixture["id"],
            "family": fixture.get("family", ""),
            "lines": collect_lines(doc),
            "gt_lines": gt_lines,
        })

    total_gt_lines = sum(len(fd["gt_lines"]) for fd in fixture_data)
    total_pred_lines = sum(len(fd["lines"]) for fd in fixture_data)

    # Sweep thresholds.
    sweep = []
    for threshold in thresholds:
        agg = {
            "total_lines": 0,
            "accepted_lines": 0,
            "matched_gt_lines": 0,
            "false_fast_path": 0,
        }
        for fd in fixture_data:
            r = evaluate_threshold(fd["lines"], fd["gt_lines"], threshold)
            for k in agg:
                agg[k] += r[k]

        accepted = agg["accepted_lines"]
        matched = agg["matched_gt_lines"]
        ffp = agg["false_fast_path"]
        sweep.append({
            "threshold": threshold,
            "total_lines": agg["total_lines"],
            "accepted_lines": accepted,
            "acceptance_rate": round(accepted / agg["total_lines"], 4) if agg["total_lines"] else 0.0,
            "coverage": round(matched / total_gt_lines, 4) if total_gt_lines else 0.0,
            "false_fast_path": ffp,
            "risk": round(ffp / accepted, 4) if accepted else 0.0,
        })

    return {
        "corpus_tier": manifest.get("tier") or corpus_dir.name,
        "split": split,
        "fixtures": len(fixture_data),
        "fixture_ids": [fd["id"] for fd in fixture_data],
        "families": sorted({fd["family"] for fd in fixture_data}),
        "total_gt_lines": total_gt_lines,
        "total_pred_lines": total_pred_lines,
        "default_threshold": 0.66,
        "sweep": sweep,
        "note": (
            "Descriptive single-split measurement. Glyph scores are template "
            "similarity, not calibrated probabilities. Risk/coverage on this "
            "split does not generalize to other source families until the "
            "corpus is expanded (APP-027 gate)."
        ),
    }


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--corpus", default=str(HERE / "tier_c"),
                    help="Corpus directory containing corpus_manifest.json.")
    ap.add_argument("--split", default="validation",
                    help="Manifest split to calibrate on (default: validation).")
    ap.add_argument("--thresholds", default=None,
                    help="Comma-separated thresholds (default: built-in sweep).")
    ap.add_argument("--out", default=None,
                    help="Results file (default: <corpus>/router_calibration.json).")
    args = ap.parse_args()

    corpus_dir = Path(args.corpus)
    thresholds = (
        [float(t) for t in args.thresholds.split(",")]
        if args.thresholds
        else DEFAULT_THRESHOLDS
    )

    print(f"Calibrating router threshold on {corpus_dir} split '{args.split}'")
    report = calibrate(corpus_dir, args.split, thresholds)

    print(f"\nCorpus tier: {report['corpus_tier']}")
    print(f"Fixtures: {report['fixtures']} ({', '.join(report['families'])})")
    print(f"GT lines: {report['total_gt_lines']}, predicted lines: {report['total_pred_lines']}")
    print(f"\n{'threshold':>9} | {'accepted':>8} | {'accept%':>8} | {'coverage':>8} | {'risk':>8} | {'ffp':>4}")
    print("-" * 62)
    for row in report["sweep"]:
        marker = " <-- default" if abs(row["threshold"] - report["default_threshold"]) < 1e-9 else ""
        print(
            f"{row['threshold']:>9.2f} | {row['accepted_lines']:>8} | "
            f"{100 * row['acceptance_rate']:>7.1f}% | {100 * row['coverage']:>7.1f}% | "
            f"{100 * row['risk']:>7.1f}% | {row['false_fast_path']:>4}{marker}"
        )

    results_file = Path(args.out) if args.out else corpus_dir / "router_calibration.json"
    with open(results_file, "w") as f:
        json.dump(report, f, indent=2)
    print(f"\nReport written to {results_file}")


if __name__ == "__main__":
    main()