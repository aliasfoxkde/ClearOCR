#!/usr/bin/env python3
"""APP-027: deterministic OCR benchmark runner.

Orchestrates the full reproducible benchmark pipeline:

1. Validate the corpus manifest (rights, provenance, hashes, split isolation).
2. Record SHA-256 of the corpus manifest, ground truth, and every image.
3. Record SHA-256 of the model artifacts (detector + recognizer ONNX).
4. Record runtime identity (Python, ONNX Runtime, platform).
5. Run the native pipeline (subprocess, venv Python) over the frozen corpus.
6. Score predictions against ground truth (subprocess).
7. Emit a single report JSON containing every hash, the runtime identity,
   the exact commands, the metrics, and the synthetic-data caveat.

The runner itself is standard-library only so it can execute in CI without
the imaging stack; the pipeline and scorer subprocesses use the venv.

Acceptance (docs/tasks/P11-ocr-application.md APP-027):
  "reports include corpus/version/runtime/model hashes and provenance.
   Synthetic-only results are never presented as production accuracy."

Usage:
  python3 run_benchmark.py --tier small
  python3 run_benchmark.py --tier small --skip-run   # reuse existing predictions
  python3 run_benchmark.py --tier small --out ../results/bench_small.json
"""
from __future__ import annotations

import argparse
import hashlib
import json
import platform
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parent.parent
CORPUS = HERE / "corpus"
MODELS = HERE / "models"
RESULTS = HERE / "results"
VENV_PYTHON = HERE / ".venv" / "bin" / "python"


def rel(path: Path) -> str:
    """Repo-relative path for provenance records (no local absolute paths).

    Tries the lexical path first (so symlinked interpreters such as the venv
    python stay repo-relative), then falls back to the resolved path.
    """
    p = Path(path)
    for candidate in (p, p.resolve()):
        try:
            return str(candidate.relative_to(REPO_ROOT))
        except ValueError:
            continue
    return str(p)

SYNTHETIC_CAVEAT = (
    "Synthetic corpus only; results are NOT production or real-world accuracy. "
    "See docs/planning/OCR_CORPUS_AND_BENCHMARK_PLAN.md for corpus tiers."
)


def sha256_file(path: Path) -> str:
    """SHA-256 hex digest of a file."""
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def collect_corpus_hashes(corpus: Path) -> dict:
    """Hash the fixture manifest, ground truth, and every corpus image."""
    manifest_path = corpus / "corpus_manifest.json"
    gt_path = corpus / "ground_truth.json"
    images_dir = corpus / "images"

    manifest = json.loads(manifest_path.read_text())
    image_hashes = {}
    if images_dir.is_dir():
        for img in sorted(images_dir.glob("*.png")):
            image_hashes[img.name] = sha256_file(img)

    return {
        "manifest_sha256": sha256_file(manifest_path),
        "ground_truth_sha256": sha256_file(gt_path),
        "documents": manifest.get("documents"),
        "slices": manifest.get("slices", []),
        "provenance": manifest.get("provenance", "unknown"),
        "generated_utc": manifest.get("generated_utc"),
        "seed": manifest.get("seed"),
        "tier": manifest.get("tier"),
        "image_count": len(image_hashes),
        "image_sha256": image_hashes,
    }


def collect_model_hashes(models: Path, tier: str) -> dict:
    """Hash the detector and recognizer ONNX artifacts for a tier."""
    det_dir = models / f"PaddlePaddle__PP-OCRv6_{tier}_det_onnx"
    rec_dir = models / f"PaddlePaddle__PP-OCRv6_{tier}_rec_onnx"
    out = {"tier": tier}
    for role, d in (("det", det_dir), ("rec", rec_dir)):
        onnx = d / "inference.onnx"
        if onnx.is_file():
            out[role] = {
                "path": rel(onnx),
                "sha256": sha256_file(onnx),
                "bytes": onnx.stat().st_size,
            }
        else:
            out[role] = {"path": rel(onnx), "sha256": None, "bytes": None}
    return out


def runtime_info() -> dict:
    """Record the runtime identity of the benchmark environment."""
    info = {
        "python": platform.python_version(),
        "platform": platform.platform(),
        "machine": platform.machine(),
    }
    try:
        import onnxruntime  # noqa: PLC0415

        info["onnxruntime"] = onnxruntime.__version__
    except ImportError:
        info["onnxruntime"] = "not-importable (stdlib runner)"
    return info


def build_report(
    *,
    tier: str,
    corpus_hashes: dict,
    model_hashes: dict,
    runtime: dict,
    commands: list[str],
    metrics: dict | None,
    generated_utc: str,
) -> dict:
    """Assemble the final benchmark report (pure; testable without I/O)."""
    return {
        "benchmark": f"ppocrv6-native-{tier}",
        "generated_utc": generated_utc,
        "corpus": corpus_hashes,
        "models": model_hashes,
        "runtime": runtime,
        "commands": commands,
        "metrics": metrics,
        "caveats": [SYNTHETIC_CAVEAT],
    }


def run_subprocess(cmd: list[str], cwd: Path) -> str:
    """Run a command, raising on failure with captured output."""
    proc = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise RuntimeError(
            f"command failed ({proc.returncode}): {' '.join(cmd)}\n"
            f"stdout:\n{proc.stdout}\nstderr:\n{proc.stderr}"
        )
    return proc.stdout


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--tier", choices=["tiny", "small", "medium"], default="small")
    ap.add_argument("--corpus", default=str(CORPUS))
    ap.add_argument("--models", default=str(MODELS))
    ap.add_argument("--out", default=None)
    ap.add_argument(
        "--split",
        default=None,
        choices=["development", "validation", "held-out"],
        help="score only one split (held-out-only evaluation); report is split-tagged",
    )
    ap.add_argument(
        "--skip-run",
        action="store_true",
        help="reuse existing predictions instead of re-running the pipeline",
    )
    ap.add_argument(
        "--python",
        default=str(VENV_PYTHON),
        help="Python interpreter for pipeline/score subprocesses",
    )
    args = ap.parse_args()

    corpus = Path(args.corpus)
    models = Path(args.models)
    python = Path(args.python)

    # 1. Validate the fixture-format corpus manifest (APP-027 protocol).
    sys.path.insert(0, str(corpus))
    from validate_corpus import CorpusValidationError, validate_manifest  # noqa: PLC0415

    manifest_path = corpus / "corpus_manifest.json"
    if not manifest_path.is_file():
        print(
            f"missing {manifest_path}; run corpus/build_manifest.py first",
            file=sys.stderr,
        )
        return 1
    manifest = json.loads(manifest_path.read_text())
    manifest["_base_dir"] = str(corpus)
    try:
        validate_manifest(manifest, verify_hashes=True)
    except CorpusValidationError as e:
        print(f"corpus validation FAILED: {e}", file=sys.stderr)
        return 1
    print("corpus manifest validated")

    # 2-4. Hashes and runtime identity.
    corpus_hashes = collect_corpus_hashes(corpus)
    model_hashes = collect_model_hashes(models, args.tier)
    runtime = runtime_info()
    print(f"corpus: {corpus_hashes['image_count']} images hashed")
    print(f"models: det={model_hashes['det']['sha256'][:12]}… rec={model_hashes['rec']['sha256'][:12]}…")

    commands = []
    pred_path = RESULTS / f"native_{args.tier}.json"
    scored_path = RESULTS / f"native_{args.tier}.scored.json"
    if args.split:
        scored_path = RESULTS / f"native_{args.tier}.scored.{args.split}.json"

    # 5. Run the pipeline.
    if not args.skip_run:
        cmd = [str(python), str(HERE / "native" / "pipeline.py"),
               "--tier", args.tier, "--corpus", str(corpus), "--out", str(pred_path)]
        commands.append(" ".join([rel(python), rel(HERE / "native" / "pipeline.py"),
                                  "--tier", args.tier, "--corpus", rel(corpus),
                                  "--out", rel(pred_path)]))
        print(f"running pipeline: {' '.join(cmd)}")
        run_subprocess(cmd, cwd=HERE)
    else:
        if not pred_path.is_file():
            print(f"--skip-run but no predictions at {pred_path}", file=sys.stderr)
            return 1
        commands.append(f"(reused {rel(pred_path)})")

    # 6. Score. The manifest enables per-split aggregation; --split restricts
    # the run to one split (held-out-only evaluation).
    cmd = [str(python), str(corpus / "score.py"),
           "--corpus", str(corpus), "--pred", str(pred_path), "--out", str(scored_path),
           "--manifest", str(corpus / "corpus_manifest.json")]
    if args.split:
        cmd += ["--split", args.split]
    commands.append(" ".join([rel(python), rel(corpus / "score.py"),
                              "--corpus", rel(corpus), "--pred", rel(pred_path),
                              "--out", rel(scored_path),
                              "--manifest", rel(corpus / "corpus_manifest.json")]
                             + (["--split", args.split] if args.split else [])))
    print(f"scoring: {' '.join(cmd)}")
    run_subprocess(cmd, cwd=corpus)

    # 7. Assemble the report.
    scored = json.loads(scored_path.read_text())
    metrics = {
        "by_slice": scored.get("by_slice", {}),
        "per_doc": scored.get("per_doc", {}),
    }
    if "by_split" in scored:
        metrics["by_split"] = scored["by_split"]
    if "split_filter" in scored:
        metrics["split_filter"] = scored["split_filter"]
    report = build_report(
        tier=args.tier,
        corpus_hashes=corpus_hashes,
        model_hashes=model_hashes,
        runtime=runtime,
        commands=commands,
        metrics=metrics,
        generated_utc=datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    )

    if args.out:
        out = Path(args.out)
    elif args.split:
        out = RESULTS / f"bench_{args.tier}_{args.split}.json"
    else:
        out = RESULTS / f"bench_{args.tier}.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    print(f"report: {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())