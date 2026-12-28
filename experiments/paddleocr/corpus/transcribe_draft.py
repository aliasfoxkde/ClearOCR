#!/usr/bin/env python3
"""OCR-assisted transcription helper for Tier-C GT expansion.

Runs the PP-OCRv6 Small pipeline on selected fixture images and emits
detected lines (text + quad) as a transcription draft. The draft is a
starting point only: every line must be visually verified against the
image before it becomes ground truth (GT quality rule: Unicode-exact,
human-verified).

Usage:
  python3 transcribe_draft.py --images tiger_1900_p008.png tiger_1900_p009.png \
      --out /tmp/draft.json
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import yaml

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "native"))
from pipeline import MODELS, load_session, run_pipeline  # noqa: E402


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--images", nargs="+", required=True)
    ap.add_argument("--corpus", default=str(HERE / "tier_c"))
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    corpus = Path(args.corpus)
    mdir = MODELS / "PaddlePaddle__PP-OCRv6_small_det_onnx"
    rdir = MODELS / "PaddlePaddle__PP-OCRv6_small_rec_onnx"
    rec_yml = yaml.safe_load((rdir / "inference.yml").read_text())
    charset = rec_yml["PostProcess"]["character_dict"] + [" "]
    det_sess = load_session(mdir / "inference.onnx")
    rec_sess = load_session(rdir / "inference.onnx")

    results = []
    for name in args.images:
        path = corpus / "fixtures" / "images" / name
        r = run_pipeline(path, det_sess, rec_sess, charset)
        r["id"] = Path(name).stem
        results.append(r)
        print(f"{r['id']}: {len(r['lines'])} lines", flush=True)

    Path(args.out).write_text(json.dumps(results, indent=2, ensure_ascii=False) + "\n")
    print(f"written {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())