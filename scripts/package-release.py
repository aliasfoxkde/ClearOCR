#!/usr/bin/env python3
"""Package the CLI and MCP executables for a named release target."""

from __future__ import annotations

import argparse
import json
import shutil
import tarfile
import tempfile
import zipfile
from pathlib import Path


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--version", required=True)
    parser.add_argument("--target", required=True)
    parser.add_argument("--platform", choices=("linux", "windows", "macos"), required=True)
    parser.add_argument("--architecture", choices=("x64", "arm64"), required=True)
    parser.add_argument("--binary-dir", type=Path, required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--commit", required=True)
    args = parser.parse_args()

    root = Path(__file__).resolve().parents[1]
    executable_suffix = ".exe" if args.platform == "windows" else ""
    binaries = [f"clearocr{executable_suffix}", f"clearocr-mcp{executable_suffix}"]
    source_paths = [args.binary_dir / binary for binary in binaries]
    missing = [path.name for path in source_paths if not path.is_file()]
    if missing:
        parser.error(f"missing release binary or binaries: {', '.join(missing)}")

    args.output_dir.mkdir(parents=True, exist_ok=True)
    stem = f"clearocr-{args.version}-{args.platform}-{args.architecture}"
    archive = args.output_dir / (f"{stem}.zip" if args.platform == "windows" else f"{stem}.tar.gz")

    with tempfile.TemporaryDirectory(prefix="clearocr-release-") as staging_name:
        staging = Path(staging_name) / stem
        staging.mkdir()
        for source in source_paths:
            shutil.copy2(source, staging / source.name)
        shutil.copy2(root / "LICENSE", staging / "LICENSE")
        shutil.copy2(root / "README.md", staging / "README.md")
        shutil.copy2(root / "docs/RELEASE_ARTIFACTS.md", staging / "RELEASE_CAPABILITIES.md")
        manifest = {
            "name": "ClearOCR",
            "version": args.version,
            "target": args.target,
            "platform": args.platform,
            "architecture": args.architecture,
            "source_commit": args.commit,
            "executables": binaries,
            "models_included": False,
            "pdfium_included": False,
            "desktop_gui_included": False,
        }
        (staging / "release-manifest.json").write_text(
            json.dumps(manifest, indent=2) + "\n", encoding="utf-8"
        )

        if args.platform == "windows":
            with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as bundle:
                for path in sorted(staging.iterdir()):
                    bundle.write(path, f"{stem}/{path.name}")
        else:
            with tarfile.open(archive, "w:gz", format=tarfile.PAX_FORMAT) as bundle:
                for path in sorted(staging.iterdir()):
                    bundle.add(path, arcname=f"{stem}/{path.name}")

    print(archive)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
