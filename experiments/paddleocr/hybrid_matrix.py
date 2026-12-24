#!/usr/bin/env python3
"""Hybrid quantization matrix: mix det/rec schemes to minimize total size.

Question: can recognition size be reduced below FP16 (10.6 MB) while keeping
FP16 detection (which is accuracy-safe)?

Combinations tested (det x rec):
  fp16_det      + fp16_rec        (baseline, 15.6 MB)
  fp16_det      + int8_dynamic    (rec-only INT8 dynamic)
  fp16_det      + int8_static     (rec-only INT8 static)
  int8_dynamic  + fp16_rec        (det-only INT8 dynamic)
  int8_dynamic  + int8_dynamic    (full INT8 dynamic, reference)

Output: results/hybrid_{det}_{rec}.json in the same format as quant_matrix.py,
scored afterwards with corpus/score.py.
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from quant_matrix import (  # noqa: E402
    CORPUS, RESULTS, QUANT_DIR, MODELS,
    get_charset, load_session, run_full_pipeline,
)


def model_path(tier: str, kind: str, scheme: str) -> Path:
    """Resolve a model file for (tier, kind, scheme)."""
    if scheme == "fp32":
        return MODELS / f"PaddlePaddle__PP-OCRv6_{tier}_{kind}_onnx" / "inference.onnx"
    return QUANT_DIR / f"{tier}_{kind}_{scheme}" / "inference.onnx"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--tier", default="small")
    ap.add_argument("--combos", default=(
        "fp16+fp16,fp16+int8_dynamic,fp16+int8_static,"
        "int8_dynamic+fp16,int8_dynamic+int8_dynamic"))
    args = ap.parse_args()

    gt = json.loads((CORPUS / "ground_truth.json").read_text())
    charset = get_charset(args.tier)

    print(f"=== Hybrid Matrix: PP-OCRv6 {args.tier.capitalize()} ===\n")
    print(f"{'combo':32s} {'det_MB':>7s} {'rec_MB':>7s} {'total_MB':>8s} "
          f"{'det_ms':>7s} {'rec_ms':>7s}")
    print("-" * 72)

    for combo in args.combos.split(","):
        det_scheme, rec_scheme = combo.split("+")
        det_path = model_path(args.tier, "det", det_scheme)
        rec_path = model_path(args.tier, "rec", rec_scheme)
        if not det_path.exists() or not rec_path.exists():
            print(f"{combo:32s} SKIP (missing model)")
            continue

        det_sess = load_session(det_path)
        rec_sess = load_session(rec_path)

        results = []
        total_det_ms = 0.0
        total_rec_ms = 0.0
        errors = 0
        for doc in gt:
            try:
                r = run_full_pipeline(CORPUS / doc["image"], det_sess, rec_sess, charset)
                r["id"] = doc["id"]
                r["slice"] = doc["slice"]
                results.append(r)
                total_det_ms += r["det_ms"]
                total_rec_ms += r["rec_ms"]
            except Exception as e:
                errors += 1
                print(f"  {doc['id']}: RUN FAIL {str(e)[:80]}")

        det_mb = det_path.stat().st_size / 1e6
        rec_mb = rec_path.stat().st_size / 1e6
        avg_det = total_det_ms / len(gt)
        avg_rec = total_rec_ms / len(gt)

        out_file = RESULTS / f"hybrid_{det_scheme}_{rec_scheme}.json"
        out_file.write_text(json.dumps(results, indent=2, ensure_ascii=False) + "\n")

        status = "" if errors == 0 else f"  ({errors} ERRORS)"
        print(f"{combo:32s} {det_mb:7.1f} {rec_mb:7.1f} {det_mb+rec_mb:8.1f} "
              f"{avg_det:7.1f} {avg_rec:7.1f}{status}")

    print(f"\nScore with: .venv/bin/python corpus/score.py --pred results/hybrid_<combo>.json --corpus corpus")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())