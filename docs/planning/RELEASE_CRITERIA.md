# MVP and Release Criteria

## MVP acceptance

- Supported OCR engine domains are explicit and represented in a licensed golden corpus.
- PDF input is first-class: text PDFs, image-only scans and mixed multipage PDFs pass the browser/native acceptance matrix.
- OCR returns text plus structured diagnostics and can abstain; engine/model provenance and calibration semantics are preserved.
- PDF pages preserve order, MediaBox/CropBox, rotation, raster geometry and reversible page-pixel-to-PDF-point mapping.
- Embedded PDF text extraction is distinguishable from OCR and never receives fabricated OCR confidence.
- CER/WER, exact-line accuracy, detection recall/IoU, false fast-path acceptance, accepted coverage, fallback/abstention rate, cold/warm latency, memory, throughput and artifact sizes are measured on a licensed representative corpus.
- The deterministic fast path is evaluated separately from each fallback; thresholds are selected on validation data and evaluated once on a held-out test set.
- The selected general OCR provider has verified Linux/Windows builds and a working browser/WASM path if advertised for web. Model/language support matches tested artifacts, not upstream marketing lists.
- Confidence metadata preserves raw score semantics and is calibrated before any probability claim; disagreement and low-confidence outputs can abstain or request review.
- Optional model path can be disabled completely.
- CLI works from a clean install with raster and PDF inputs; PDFium runtime availability is checked and clearly reported.
- Browser/PWA imports PDFs locally through a self-hosted PDF.js worker; native Windows/Linux adapters use the same page/result contract.
- Browser flow executes locally and documents browser/runtime requirements.
- No hidden network requests, telemetry, or model downloads.
- Malformed/oversized images and PDFs fail within documented byte/page/geometry/pixel/time/memory limits. PDF page rendering is incremental and cancellable.
- MIT application license and complete third-party/model/PDF.js/PDFium dependency notices ship with artifacts.
- Searchable PDF export, when enabled, uses reviewed text, is geometrically aligned in independent readers, does not overwrite the source, and discloses digital-signature invalidation.
- README, install instructions, support matrix, public landing page, docs hub, web app and known limitations match tested behavior.
- Production browser app is functional under the GitHub Pages `/ClearOCR/app/` subpath; the Run OCR action is real and end-to-end tested, not a preview no-op.
- Web lint/typecheck/unit/build/browser CI passes in addition to Rust/WASM jobs.
- Tracked `wiki/` matches the separately published GitHub Wiki after the release merge.

## Release blockers

P0 security issue; unreviewed model/dataset license; data exfiltration; silent fallback to cloud; reproducible data corruption; false claims in user-facing accuracy/performance; crash or unbounded memory on malformed input; release artifacts not traceable to source.

## PDF-specific release blockers

Malformed PDF crashes or unbounded resource use; silent URL/resource fetch; PDF action/JavaScript execution; wrong page order; geometry drift beyond the validated tolerance; OCR text duplication with embedded text; incorrect claim that an exported PDF preserves source signatures; missing PDFium/PDF.js notices or unpinned runtime artifacts.

## Post-MVP

Additional scripts/languages, arbitrary font generalization, handwriting, table/layout extraction, native mobile wrappers, PDF/A or PDF/UA conformance, GPU execution providers, advanced model quantization. These require separate evidence and scope decisions.
