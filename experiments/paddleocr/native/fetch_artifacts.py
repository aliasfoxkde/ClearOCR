#!/usr/bin/env python3
"""PAD-001: pin Hugging Face PP-OCRv6 ONNX artifacts.

For each repo: query the HF API for the immutable commit revision and file
metadata, download every file at that revision, record SHA-256/bytes, and
write a machine-readable manifest. Model binaries land under
experiments/paddleocr/models/ (gitignored); the manifest is committed.

Usage: python3 fetch_artifacts.py [--out DIR]
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
import time
import urllib.request
from pathlib import Path

REPOS = [
    "PaddlePaddle/PP-OCRv6_tiny_det_onnx",
    "PaddlePaddle/PP-OCRv6_tiny_rec_onnx",
    "PaddlePaddle/PP-OCRv6_small_det_onnx",
    "PaddlePaddle/PP-OCRv6_small_rec_onnx",
    "PaddlePaddle/PP-OCRv6_medium_det_onnx",
    "PaddlePaddle/PP-OCRv6_medium_rec_onnx",
]

API = "https://huggingface.co/api/models/{repo}"
RESOLVE = "https://huggingface.co/{repo}/resolve/{rev}/{path}"


def http_json(url: str):
    req = urllib.request.Request(url, headers={"User-Agent": "clearocr-p10-spike"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return json.loads(r.read().decode())


def download(url: str, dest: Path) -> tuple[int, str]:
    dest.parent.mkdir(parents=True, exist_ok=True)
    tmp = dest.with_suffix(dest.suffix + ".part")
    h = hashlib.sha256()
    size = 0
    req = urllib.request.Request(url, headers={"User-Agent": "clearocr-p10-spike"})
    with urllib.request.urlopen(req, timeout=300) as r, open(tmp, "wb") as f:
        while chunk := r.read(1 << 20):
            f.write(chunk)
            h.update(chunk)
            size += len(chunk)
    tmp.replace(dest)
    return size, h.hexdigest()


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(Path(__file__).resolve().parents[1] / "models"))
    args = ap.parse_args()
    out_root = Path(args.out)

    manifest: dict = {
        "generated_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "source": "huggingface.co API + resolve endpoints",
        "repos": [],
    }
    for repo in REPOS:
        meta = http_json(API.format(repo=repo))
        rev = meta["sha"]
        entry = {
            "repo": repo,
            "revision": rev,
            "license_tag": (meta.get("cardData") or {}).get("license"),
            "tags": meta.get("tags", []),
            "downloads": meta.get("downloads"),
            "lastModified": meta.get("lastModified"),
            "files": [],
        }
        for sib in meta.get("siblings", []):
            path = sib["rfilename"]
            url = RESOLVE.format(repo=repo, rev=rev, path=path)
            dest = out_root / repo.replace("/", "__") / path
            size, sha = download(url, dest)
            entry["files"].append({
                "path": path,
                "bytes": size,
                "sha256": sha,
                "local": str(dest.relative_to(out_root.parent)),
            })
            print(f"{repo}@{rev[:8]} {path}: {size} bytes sha256={sha[:16]}…", flush=True)
        manifest["repos"].append(entry)

    out = Path(__file__).resolve().parents[1] / "manifest" / "hf-artifacts.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"manifest written: {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())