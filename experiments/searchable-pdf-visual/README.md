# Searchable-PDF visual regression harness

Property under test: exporting a searchable PDF (invisible text layer over the
original artwork) must not alter the rendered document in any correct PDF
reader, and every synthesized review line must land at the exact PDF point its
raster bounds map to.

## What it does

1. `export-searchable.mjs` (Node, type-stripped TS import of the real module):
   - Loads each fixture with PDF.js and reproduces the browser pipeline's OCR
     raster geometry (`LocalPdfDocument.renderPage` scale selection: max 4x,
     2 MPixel budget, 0.98 shrink loop).
   - Synthesizes realistic review lines (horizontal text bands inside margins)
     per page, exactly like `pdf-intake.ts` builds them from OCR output.
   - Detects `hadEmbeddedText` with PDF.js `getTextContent`, mirroring the app.
   - Builds the export with the real `buildSearchablePdf` module.
   - Alignment read-back: decodes the exported content streams (pdf-lib,
     FlateDecode) and verifies every line's expected baseline — computed with
     an independent inverse viewport transform — appears as a `Tm` operator
     within 0.5 pt.
2. `visual_regression.py` (Python):
   - Renders each source/export pair at 150 DPI in two independent readers
     (PyMuPDF and Poppler/pdftoppm).
   - Per-page pixel diff: mean absolute difference and percentage of pixels
     differing by more than 8/255.
   - Asserts mean diff <= 0.5/255 and differing pixels <= 0.05%.

## Why the tolerances are what they are

The export copies page content streams verbatim and appends only render-mode-3
(invisible) text operators. A correct reader must produce identical pixels, so
the expected difference is exactly zero. The tolerances exist only to absorb
renderer non-determinism; a real regression (visible layer text, altered
artwork) exceeds them by orders of magnitude.

## Sensitivity (negative control)

Flipping the layer's render mode from 3 to 0 in the exported stream makes the
text visible; the harness then measures mean diff 10.6/255 and 6.3% differing
pixels — far beyond tolerance. The harness detects real regressions.

## Fixtures

- `empty-text-layer.pdf` — vector artwork, no embedded text: every page
  receives an invisible layer (alignment + visual regression).
- `mixed-text-and-image.pdf` — page 1 carries embedded text (copied as-is,
  never re-layered), page 2 is image-only (receives a layer).

Review lines are synthesized because the property under test is artwork
preservation and layer alignment, not recognition quality; real-OCR line
placement is covered by the Playwright e2e suite (`web/app/tests/`).

## Running

```sh
sh experiments/searchable-pdf-visual/run.sh
```

Requires: Node >= 23.6 (type stripping), `pdfjs-dist` + `pdf-lib` from the
repo's `web/app` node_modules, Python 3 with `numpy`, `Pillow`, `PyMuPDF`,
and `pdftoppm` (poppler-utils).

Outputs land in `output/`: `manifest.json` (geometry + alignment),
`report.json` (pixel diffs), and the exported PDFs.

## Recorded results

- 2026-12-26, commit `ee72c0f` (research/paddleocr-ecosystem-enhancements):
  both fixtures pass in both readers with worst mean diff 0.0; alignment
  read-back max error 0 pt, 0 missing lines. Negative control detects a
  visible-layer regression (mean diff 10.6/255, 6.3% differing pixels).