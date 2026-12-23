#!/usr/bin/env python3
"""PAD-004: build uncompressed ustar TAR archives from Hugging Face ONNX files.

The PaddleOCR.js custom-model contract requires an uncompressed ustar .tar
containing inference.onnx and inference.yml (matched by basename). The
inference.yml model_name must match the configured SDK model name.

Usage: python3 make_archives.py [--out DIR]
"""
from __future__ import annotations

import argparse
import tarfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
MODELS = HERE.parent / "models"

TIERS = ["tiny", "small", "medium"]


def build_archive(tier: str, kind: str, out_dir: Path) -> Path:
    src = MODELS / f"PaddlePaddle__PP-OCRv6_{tier}_{kind}_onnx"
    out = out_dir / f"PP-OCRv6_{tier}_{kind}_onnx_infer.tar"
    with tarfile.open(out, "w", format=tarfile.USTAR_FORMAT) as tar:
        for name in ("inference.onnx", "inference.yml"):
            tar.add(src / name, arcname=name)
    return out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(HERE / "assets"))
    args = ap.parse_args()
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    for tier in TIERS:
        for kind in ("det", "rec"):
            p = build_archive(tier, kind, out_dir)
            print(f"{p.name}: {p.stat().st_size / 1e6:.1f} MB")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
