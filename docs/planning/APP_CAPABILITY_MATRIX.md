# ClearOCR v1 capability matrix

**Status:** v1 capability contract (APP-001); PDF-first release scope expanded in ADR-0006.
**Authority:** [Product specification](APP_PRODUCT_SPEC.md), [Release criteria](RELEASE_CRITERIA.md), [P11 task specification](../tasks/P11-ocr-application.md).

Every capability below is labelled with its evidence status. A claim is only
made when it maps to implementation evidence or an explicit planned label.
Plans are not implementation evidence.

## Evidence labels

| Label | Meaning |
|---|---|
| **Available** | Implemented, tested, and safe to use within the stated scope. |
| **Experimental** | Implemented and runnable, but not validated against a representative corpus; scope is constrained and uncertainty is surfaced. |
| **Planned** | Designed and specified; not implemented. No user-facing claim until implemented and tested. |
| **Unsupported** | Explicitly out of scope for v1. Not advertised. |

Scores are template similarity, not calibrated probabilities, unless a
calibration step is implemented and measured. An acceptance flag is not a
guarantee of correctness.

## Inputs

| Input | v1 status | Evidence / scope |
|---|---|---|
| PNG | Available | Decoded and bounded by dimension/pixel limits; regression-tested. |
| JPEG | Available | Decoded and bounded; regression-tested. |
| BMP | Available | Decoded and bounded; regression-tested. |
| TIFF | Available | Decoded and bounded; multi-frame behavior not yet defined. |
| WebP | Available | Decoded and bounded; regression-tested. |
| PDF inspection in browser | Experimental | Pinned, self-hosted PDF.js can open bounded local PDFs, navigate pages, render a bounded preview and explicitly extract embedded text with reading-order reconstruction and a not-OCR provenance label. Native PDFium is not production-ready. See APP-020/APP-022 evidence and their remaining gates. |
| PDF-to-OCR workflow | Experimental | Browser PDF pages render to bounded rasters and route through the shared OCR service by page, with embedded-text provenance and per-page routing. Searchable-PDF export uses reviewed text and mapped source geometry. Native PDFium packaging and cross-platform acceptance remain open. See APP-020–023 evidence. |
| HEIC/HEIF | Unsupported | Platform decoder/licensing review required. |
| SVG | Unsupported | Excluded initially; sanitized rasterization only if revisited. |

Resource safeguards (byte, dimension, pixel, decompression-bomb) are
implemented and tested; they are a starting point, not a final resource
policy. Desktop and mobile-class memory measurement is pending.

## Recognition engines

| Engine | v1 status | Evidence / scope |
|---|---|---|
| Deterministic classical OCR (Otsu + connected components + 5×7 templates) | Experimental | Narrow clean/high-contrast Latin (upper/lower) and digits baseline. Planned fast-path improvements are not implemented. No broad accuracy claim. |
| Pure-Rust LSTM OCR (`tesseract-core`, `tesseroxide`) | Planned evaluation | External crates under feasibility review; not integrated. Exact language/model, WASM, licence and resource support must be tested. |
| Rust ONNX OCR (`ocrs`) | Planned evaluation | External Rust/RTen OCR candidate; model-backed and early preview; not integrated or approved. |
| Neural OCR (PP-OCRv6 Small) | Experimental | Integrated with the shared engine registry behind the optional `inference` feature and exposed through CLI/HTTP/MCP. Model acquisition is explicit and checksum-verified. Accuracy remains limited to the recorded corpus evidence; no broad quality claim is approved. |
| OCRia-nano and licensed derivatives | Unsupported | Excluded without separate written licensing; its model licence restricts competing OCR/document-parsing service use. |

## Scripts and languages

| Capability | v1 status | Evidence / scope |
|---|---|---|
| Uppercase Latin (A–Z) | Experimental | Fixed 5×7 template set. |
| Digits (0–9) | Experimental | Fixed 5×7 template set. |
| Lowercase Latin | Experimental | Fixed 5×7 template set; 26 distinct lowercase templates round-trip tested. Real-world font variation and confusable glyphs (l/I/1, O/0) unvalidated. |
| Broad punctuation | Unsupported | Not handled reliably. |
| Handwriting / cursive | Unsupported | Out of scope. |
| Multilingual / non-Latin | Unsupported | Out of scope. |
| Tables / layout understanding | Unsupported | Out of scope. |

## Output and review

| Capability | v1 status | Evidence / scope |
|---|---|---|
| Text output with per-glyph diagnostics | Available | CLI/HTTP/MCP/WASM return text, threshold, acceptance flag, and per-glyph boxes/scores. |
| Explicit uncertainty / abstention | Available | Uncertain glyphs are rejected or flagged; replacement characters emitted. |
| Editable text / region overlay | Planned | P11 review workflow (APP-010). |
| Copy / selection, TXT / Markdown / JSON export | Experimental | Web app review export with all/selection/page scopes; Playwright round-trip, Unicode, long-text, ordering and selection tests (APP-011, 2026-12-25). |
| Searchable PDF export | Planned | New PDF with reviewed text overlay; requires PDF geometry mapping and review editor. Not advertised until implemented and cross-reader tested. |
| CSV / DOCX export | Planned | CSV depends on validated table structure; DOCX depends on demonstrated layout fidelity. Not v1 baseline. |

## Platforms and adapters

| Adapter / platform | v1 status | Evidence / scope |
|---|---|---|
| CLI | Available | JSON output and exit codes; integration-tested. |
| Local HTTP API (loopback) | Available | `/health`, `/v1/ocr`, OpenAPI/Swagger UI; contract-tested. |
| MCP stdio adapter | Available | Handshake, tool call, malformed-protocol and oversized-frame tests. |
| WASM binding | Available | Pure core exercised by native tests; browser worker integration live since PR #42. |
| Web application preview | Experimental | `/app/` is a responsive TypeScript/Vite app with Workspace, Studio, History, Models and Settings. It supports local PDF inspection and per-page OCR routing, an opt-in Markdown Studio library with editable filename classification, tags and revision history, a verified PP-OCRv6 Small model manager, and experimental on-device raster OCR (queue, WASM worker, review overlay, export). |
| Web/PWA OCR workflow | Experimental | Browser OCR handoff and worker execution are connected (PR #42); the PWA lifecycle/offline shell precaches the app and reports offline/update state (APP-013). |
| Windows x64 CLI/MCP | Available | Published in v0.1.0-beta.1; release asset checksum verified. |
| Linux x64/arm64 CLI/MCP | Available | Published in v0.1.0-beta.1; x64 CLI and MCP launch smoke passed. |
| macOS CLI/MCP binaries | Planned | Not included in v0.1.0-beta.1: Intel package build did not complete in the hosted runner window and ARM did not acquire a runner. |
| macOS desktop GUI | Unsupported | No native desktop shell is implemented or release-ready. |
| Mobile (iOS/Android) | Planned | Touch-first review and PWA validation pending (APP-015). |
| Desktop host (Tauri) | Planned | Decision/prototype pending (APP-016). |

## Privacy and data location

| Capability | v1 status | Evidence / scope |
|---|---|---|
| Local processing by default | Available | No account, cloud OCR, telemetry, or hidden uploads in the core path. |
| No document network egress | Available | Network access is explicit and outside core OCR execution. |
| Session-memory-only default | Available | History is opt-in; deletion removes derived objects. |
| Opt-in local Studio history | Experimental | Markdown/text revisions and metadata are stored in IndexedDB after explicit opt-in. OCR job history and durable source-file storage remain unimplemented. |
| Model manager / cache | Planned | P11 model lifecycle (APP-014); no hidden download. |

## Non-goals for v1

- General-purpose or arbitrary-font OCR.
- Handwriting, cursive, or multilingual text.
- Table structure, layout regions, or semantic document extraction.
- Cloud OCR, accounts, telemetry, or silent model downloads.
- Calibrated probability claims without a measured calibration step.
- macOS support.

## v1 vs post-v1

**v1 (MVP target):** bounded raster and multi-page PDF ingestion, explicit embedded-text extraction vs OCR, a production-validated OCR engine, page-level review, CLI/HTTP/MCP/WASM adapters on Windows/Linux, local processing, and honest capability disclosure. Browser PDF ingestion and embedded-text extraction are implemented and tested (APP-020/022); the native PDFium path and production-validated engine acceptance remain open.

**Post-v1:** advanced layout/table understanding, handwriting, broader languages/scripts beyond model/corpus evidence, PDF/A or PDF/UA conformance claims, form editing/signatures/attachments, image understanding (P9), cloud processing and macOS. Searchable PDF is a planned v1 release-train feature after review/geometry gates.

## Audit note

Public copy (README, `site/`, `wiki/`) was audited against this matrix on
2026-12-23. All user-facing claims are labelled experimental or planned where
appropriate; no ungrounded accuracy, speed, language, or release-readiness
claim was found. The classical recognizer is consistently described as an experimental
5×7 template baseline; the PP-OCRv6 native prototype is distinguished from application integration and production approval.
