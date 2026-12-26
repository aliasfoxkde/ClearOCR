#!/usr/bin/env python3
"""Visual regression for searchable-PDF exports.

Renders each source/export pair produced by export-searchable.mjs in two
independent PDF readers (PyMuPDF and Poppler/pdftoppm) at 150 DPI and asserts
the invisible text layer does not alter the rendered artwork.

Tolerance rationale: the export copies page content streams verbatim and adds
only render-mode-3 (invisible) text operators. A correct reader must produce
identical pixels, so the expected difference is exactly zero. The tolerances
below (mean absolute difference <= 0.5/255, differing pixels <= 0.05% at an
8/255 threshold) exist only to absorb renderer non-determinism; any real
regression (visible layer text, altered artwork) exceeds them by orders of
magnitude.

Run via run.sh (node export-searchable.mjs && python3 visual_regression.py).
"""

import json
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
import fitz  # PyMuPDF

HERE = Path(__file__).resolve().parent
OUTPUT = HERE / "output"
MANIFEST = OUTPUT / "manifest.json"
REPORT = OUTPUT / "report.json"

DPI = 150
MEAN_DIFF_MAX = 0.5  # 0-255 scale
DIFF_PIXEL_PCT_MAX = 0.05  # percent of pixels differing by > 8/255
DIFF_THRESHOLD = 8  # 0-255 scale


def render_pymupdf(pdf_path: Path) -> list[np.ndarray]:
    doc = fitz.open(pdf_path)
    try:
        pages = []
        for page in doc:
            pix = page.get_pixmap(dpi=DPI, alpha=False)
            pages.append(np.frombuffer(pix.samples, dtype=np.uint8).reshape(pix.height, pix.width, pix.n))
        return pages
    finally:
        doc.close()


def render_poppler(pdf_path: Path) -> list[np.ndarray]:
    with tempfile.TemporaryDirectory() as tmp:
        prefix = Path(tmp) / "page"
        subprocess.run(
            ["pdftoppm", "-png", "-r", str(DPI), str(pdf_path), str(prefix)],
            check=True,
            capture_output=True,
        )
        files = sorted(prefix.parent.glob(prefix.name + "-*.png"))
        if not files:
            raise RuntimeError(f"pdftoppm produced no pages for {pdf_path}")
        pages = []
        for file in files:
            import io

            from PIL import Image

            with Image.open(file) as img:
                pages.append(np.asarray(img.convert("RGB")))
        return pages


def compare(source_pages: list[np.ndarray], export_pages: list[np.ndarray], reader: str) -> dict:
    if len(source_pages) != len(export_pages):
        return {
            "reader": reader,
            "passed": False,
            "error": f"page count mismatch: source {len(source_pages)} vs export {len(export_pages)}",
        }
    per_page = []
    for index, (source, export) in enumerate(zip(source_pages, export_pages)):
        if source.shape != export.shape:
            per_page.append(
                {
                    "page": index,
                    "passed": False,
                    "error": f"dimension mismatch: {source.shape} vs {export.shape}",
                }
            )
            continue
        diff = np.abs(source.astype(np.int16) - export.astype(np.int16))
        mean_diff = float(diff.mean())
        differing = int((diff > DIFF_THRESHOLD).sum())
        total = diff.size
        differing_pct = 100.0 * differing / total
        passed = mean_diff <= MEAN_DIFF_MAX and differing_pct <= DIFF_PIXEL_PCT_MAX
        per_page.append(
            {
                "page": index,
                "passed": passed,
                "meanDiff": round(mean_diff, 4),
                "differingPixels": differing,
                "differingPixelPct": round(differing_pct, 4),
            }
        )
    return {"reader": reader, "passed": all(page["passed"] for page in per_page), "pages": per_page}


def main() -> int:
    if not MANIFEST.exists():
        print(f"missing {MANIFEST}; run export-searchable.mjs first", file=sys.stderr)
        return 1
    manifest = json.loads(MANIFEST.read_text())
    results = []
    all_passed = True
    for fixture in manifest["fixtures"]:
        source_path = Path(fixture["source"])
        export_path = Path(fixture["exported"])
        entry = {"fixture": fixture["fixture"], "readers": []}
        for reader, render in (("pymupdf", render_pymupdf), ("poppler", render_poppler)):
            try:
                source_pages = render(source_path)
                export_pages = render(export_path)
                comparison = compare(source_pages, export_pages, reader)
            except Exception as error:  # noqa: BLE001 - report reader failures in the report
                comparison = {"reader": reader, "passed": False, "error": str(error)}
            entry["readers"].append(comparison)
            all_passed = all_passed and comparison["passed"]
        results.append(entry)
        for comparison in entry["readers"]:
            if comparison["passed"]:
                worst = max(
                    (page.get("meanDiff", 0.0) for page in comparison.get("pages", [])),
                    default=0.0,
                )
                print(f"{fixture['fixture']} [{comparison['reader']}]: PASS (worst mean diff {worst})")
            else:
                print(f"{fixture['fixture']} [{comparison['reader']}]: FAIL {comparison}", file=sys.stderr)

    report = {
        "dpi": DPI,
        "tolerance": {
            "meanDiffMax": MEAN_DIFF_MAX,
            "differingPixelPctMax": DIFF_PIXEL_PCT_MAX,
            "diffThreshold": DIFF_THRESHOLD,
        },
        "commit": manifest.get("commit"),
        "fixtures": results,
        "passed": all_passed,
    }
    REPORT.write_text(json.dumps(report, indent=2) + "\n")
    print(f"report written to {REPORT}")
    return 0 if all_passed else 1


if __name__ == "__main__":
    sys.exit(main())