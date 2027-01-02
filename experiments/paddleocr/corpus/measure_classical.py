#!/usr/bin/env python3
"""Measure classical-engine text quality on a corpus (fusioncore adoption gate).

Runs the deterministic classical engine on every fixture of a corpus split and
scores recognized text against ground truth:

- **recall**: ground-truth lines matched (IoU >= 0.5) by a predicted line.
- **exact**: fraction of matched lines whose normalized text equals GT.
- **CER / WER**: character/word error rate over matched pairs
  (Levenshtein, same normalization as ``score.py``).

The engine is run at ``--min-score 0.0`` so every glyph keeps its real
character; this measures raw recognition quality (segmentation + template
matching) rather than router acceptance behavior.

The binarization strategy is selectable so the same harness produces the
Otsu baseline and the Sauvola candidate for comparison:

  python3 measure_classical.py --corpus tier_c --split development
  python3 measure_classical.py --corpus tier_c --split development --binarization sauvola

Results are written next to the corpus manifest as ``classical_measurement.json``
(or ``--out``). The report records corpus, split, binarization mode, engine
commit and fixture/line counts so measurements are never presented without
their provenance.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path
from typing import Dict, List

HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parent.parent.parent
BINARY = REPO_ROOT / "target" / "release" / "clearocr"

sys.path.insert(0, str(HERE))
from score import iou, levenshtein, normalize  # noqa: E402


def load_manifest(corpus_dir: Path) -> Dict:
    with open(corpus_dir / "corpus_manifest.json") as f:
        return json.load(f)


def load_ground_truth(corpus_dir: Path) -> Dict[str, Dict]:
    """Load ground truth indexed by fixture ID (same logic as calibrate_router)."""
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


def run_ocr(image_path: Path, binarization: str) -> Dict:
    """Run the classical engine on one image at min-score 0.0."""
    if not BINARY.exists():
        raise RuntimeError(
            f"Binary not found: {BINARY}. Run 'cargo build --release --bin clearocr' first."
        )
    result = subprocess.run(
        [
            str(BINARY),
            str(image_path),
            "--json",
            "--min-score",
            "0.0",
            "--binarization",
            binarization,
        ],
        capture_output=True,
        text=True,
        timeout=300,
    )
    if result.returncode != 0:
        raise RuntimeError(f"OCR failed: {result.stderr}")
    return json.loads(result.stdout)


def bounds_to_quad(bounds: Dict) -> List[List[float]]:
    x, y = bounds["x"], bounds["y"]
    x1 = x + bounds["width"]
    y1 = y + bounds["height"]
    return [[x, y], [x1, y], [x1, y1], [x, y1]]


def collect_lines(doc: Dict) -> List[Dict]:
    lines = []
    for page in doc.get("pages", []):
        for line in page.get("lines", []):
            lines.append({"text": line.get("text", ""), "quad": bounds_to_quad(line["bounds"])})
    return lines


def greedy_match(pred_lines: List[Dict], gt_lines: List[Dict], iou_thr: float = 0.5):
    """Greedy best-first IoU matching, same algorithm as score.py."""
    candidates = []
    for pi, p in enumerate(pred_lines):
        best_gi, best_iou = None, iou_thr
        for gi, g in enumerate(gt_lines):
            v = iou(g["quad"], p["quad"])
            if v >= best_iou:
                best_gi, best_iou = gi, v
        if best_gi is not None:
            candidates.append((best_gi, pi, best_iou))
    candidates.sort(key=lambda c: -c[2])
    used_gt, used_pred, pairs = set(), set(), []
    for gi, pi, v in candidates:
        if gi in used_gt or pi in used_pred:
            continue
        used_gt.add(gi)
        used_pred.add(pi)
        pairs.append((gi, pi, v))
    return pairs


def engine_commit() -> str:
    try:
        out = subprocess.run(
            ["git", "-C", str(REPO_ROOT), "rev-parse", "HEAD"],
            capture_output=True, text=True, timeout=10,
        )
        return out.stdout.strip()
    except Exception:
        return "unknown"


def measure(corpus_dir: Path, split: str, binarization: str) -> Dict:
    manifest = load_manifest(corpus_dir)
    fixtures = [f for f in manifest.get("fixtures", []) if f.get("split") == split]
    if not fixtures:
        raise SystemExit(f"No fixtures with split '{split}' in {corpus_dir}")

    ground_truth = load_ground_truth(corpus_dir)

    total_gt = matched = exact = 0
    cer_chars = cer_errors = 0
    wer_words = wer_errors = 0
    per_fixture = []

    for fixture in fixtures:
        image_path = corpus_dir / fixture["path"]
        if not image_path.exists():
            print(f"Warning: missing image {image_path}", file=sys.stderr)
            continue
        try:
            doc = run_ocr(image_path, binarization)
        except Exception as e:
            print(f"Warning: failed to process {image_path}: {e}", file=sys.stderr)
            continue
        gt_lines = ground_truth.get(fixture["id"], {}).get("lines", [])
        pred_lines = collect_lines(doc)
        pairs = greedy_match(pred_lines, gt_lines)

        f_exact = 0
        for gi, pi, _ in pairs:
            gt_text = normalize(gt_lines[gi]["text"])
            pred_text = normalize(pred_lines[pi]["text"])
            if gt_text == pred_text:
                exact += 1
                f_exact += 1
            cer_chars += len(gt_text)
            cer_errors += levenshtein(pred_text, gt_text)
            gt_words = gt_text.split()
            pred_words = pred_text.split()
            wer_words += len(gt_words)
            wer_errors += levenshtein(pred_words, gt_words)
        total_gt += len(gt_lines)
        matched += len(pairs)
        per_fixture.append({
            "id": fixture["id"],
            "gt_lines": len(gt_lines),
            "matched": len(pairs),
            "exact": f_exact,
        })

    return {
        "corpus": corpus_dir.name,
        "split": split,
        "binarization": binarization,
        "engine_commit": engine_commit(),
        "measured_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "fixtures": len(per_fixture),
        "gt_lines": total_gt,
        "matched_lines": matched,
        "recall": matched / total_gt if total_gt else 0.0,
        "exact_line_accuracy": exact / matched if matched else 0.0,
        "cer": cer_errors / cer_chars if cer_chars else 0.0,
        "wer": wer_errors / wer_words if wer_words else 0.0,
        "per_fixture": per_fixture,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--corpus", default="tier_c", help="corpus directory name under this dir")
    parser.add_argument("--split", default="development", help="manifest split to measure")
    parser.add_argument("--binarization", default="otsu", choices=["otsu", "sauvola"])
    parser.add_argument("--out", default=None, help="output JSON path")
    args = parser.parse_args()

    corpus_dir = HERE / args.corpus
    report = measure(corpus_dir, args.split, args.binarization)
    out = Path(args.out) if args.out else corpus_dir / "classical_measurement.json"
    with open(out, "w") as f:
        json.dump(report, f, indent=2)
    print(json.dumps({k: v for k, v in report.items() if k != "per_fixture"}, indent=2))
    print(f"wrote {out}")


if __name__ == "__main__":
    main()
