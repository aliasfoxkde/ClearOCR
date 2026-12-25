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
| PDF inspection in browser | Experimental | Pinned, self-hosted PDF.js can open bounded local PDFs, navigate pages, render a bounded preview and explicitly extract embedded text. A selected page can enter the existing OCR queue as a bounded raster; review geometry is raster-pixel based and is not mapped back to PDF points. Native PDFium is not production-packaged. See APP-020 evidence and remaining gates. |
| PDF-to-OCR workflow | Planned | Browser can rasterize a selected page or ordered range of up to 20 pages sequentially into the existing bounded OCR queue. Exact source boxes/transforms, PDFium native integration, embedded-text/mixed-page policy and representative acceptance remain incomplete. |
| HEIC/HEIF | Unsupported | Platform decoder/licensing review required. |
| SVG | Unsupported | Excluded initially; sanitized rasterization only if revisited. |

Resource safeguards (byte, dimension, pixel, decompression-bomb) are
implemented and tested; they are a starting point, not a final resource
policy. Desktop and mobile-class memory measurement is pending.

## Recognition engines

| Engine | v1 status | Evidence / scope |
|---|---|---|
| Deterministic classical OCR (Otsu + connected components + 5×7 templates) | Experimental | Narrow clean/high-contrast uppercase Latin and digits baseline. Planned fast-path improvements are not implemented. No broad accuracy claim. |
| Pure-Rust LSTM OCR (`tesseract-core`, `tesseroxide`) | Planned evaluation | External crates under feasibility review; not integrated. Exact language/model, WASM, licence and resource support must be tested. |
| Rust ONNX OCR (`ocrs`) | Planned evaluation | External Rust/RTen OCR candidate; model-backed and early preview; not integrated or approved. |
| Neural OCR (PP-OCRv6 Small) | Experimental prototype | Native ONNX detector/recognizer code exists in clearocr-model; it is not connected to clearocr-app. Manifest/hash primitives exist, but model download transport and real-world quality/licence/runtime gates remain open. Not approved for release. |
| OCRia-nano and licensed derivatives | Unsupported | Excluded without separate written licensing; its model licence restricts competing OCR/document-parsing service use. |

## Scripts and languages

| Capability | v1 status | Evidence / scope |
|---|---|---|
| Uppercase Latin (A–Z) | Experimental | Fixed 5×7 template set. |
| Digits (0–9) | Experimental | Fixed 5×7 template set. |
| Lowercase Latin | Unsupported | No template distinction; not claimed. |
| Broad punctuation | Unsupported | Not handled reliably. |
| Handwriting / cursive | Unsupported | Out of scope. |
| Multilingual / non-Latin | Unsupported | Out of scope. |
| Tables / layout understanding | Unsupported | Out of scope. |

## Output and review

| Capability | v1 status | Evidence / scope |
|---|---|---|
| Browser raster OCR through WASM worker | Experimental | Selected raster images run through the shared Rust application service in a browser worker. Synthetic fixture coverage verifies local WASM loading, result provenance, progress and cancellation. The deterministic 5×7 recognizer is limited to clean high-contrast uppercase Latin letters and digits; no representative real-world accuracy claim. |
| Text output with per-glyph diagnostics | Available | CLI/HTTP/MCP/WASM return text, threshold, acceptance flag, and per-glyph boxes/scores. |
| Explicit uncertainty / abstention | Available | Uncertain glyphs are rejected or flagged; replacement characters emitted. |
| Editable text / region overlay | Experimental | Browser raster results show line bounding regions over the selected source, support source/text selection and text correction, and expose original OCR text. Full page transforms and split/merge/reorder/undo workflows remain incomplete (APP-010). |
| Copy all and TXT/versioned review JSON export | Experimental | Web exports the current reviewed raster result and keeps raw OCR/current text, line state, geometry and provenance. Region/page selection, Markdown projection and cross-adapter parity remain open (APP-011). |
| Searchable PDF export | Planned | New PDF with reviewed text overlay; requires PDF geometry mapping and review editor. Not advertised until implemented and cross-reader tested. |
| CSV / DOCX export | Planned | CSV depends on validated table structure; DOCX depends on demonstrated layout fidelity. Not v1 baseline. |

## Platforms and adapters

| Adapter / platform | v1 status | Evidence / scope |
|---|---|---|
| CLI | Available | JSON output and exit codes; integration-tested. |
| Local HTTP API (loopback) | Available | `/health`, `/v1/ocr`, OpenAPI/Swagger UI; contract-tested. |
| MCP stdio adapter | Available | Handshake, tool call, malformed-protocol and oversized-frame tests. |
| WASM binding | Available | The browser app loads the shared Rust service through a local worker; contract serialization is tested in native and browser E2E paths. |
| Web application | Experimental | `/app/` has bounded local raster intake and runs the experimental deterministic baseline through WASM in a worker. Bounded grayscale, brightness, contrast, fixed threshold and right-angle rotation preserve source bytes and record transform provenance; rotation maps OCR regions back to original raster pixels through schema-v2 source transforms. Worker restart after a crash is tested. It displays source-linked line boxes, allows session text edits, preserves raw OCR and reports uncalibrated scores. It exports TXT and versioned review JSON. A selected PDF page or ordered range of up to 20 pages can be queued as bounded rasters and sent sequentially to the same worker; output geometry remains raster-pixel based. The static shell, WASM and self-hosted PDF.js assets cache for offline reload after an online visit. Exact PDF-point mapping, embedded-text policy, crop/deskew/scale, full review operations, mobile PWA/update acceptance and OCR job/result history are incomplete. |
| Web/PWA production OCR workflow | Planned | Production engine decision, representative corpus gates, PDF-to-OCR, review/export and PWA lifecycle remain incomplete. |
| Windows x64 | Available | CI-validated. |
| Linux x64 | Available | CI-validated. |
| macOS | Unsupported | Deferred by standing decision; removed from CI matrix. |
| Mobile (iOS/Android) | Planned | Touch-first review and PWA validation pending (APP-015). |
| Desktop host (Tauri) | Planned | Decision/prototype pending (APP-016). |

## Privacy and data location

| Capability | v1 status | Evidence / scope |
|---|---|---|
| Local processing by default | Available | No account, cloud OCR, telemetry, or hidden uploads in the core path. |
| No document network egress | Available | Network access is explicit and outside core OCR execution. |
| Session-memory-only default | Available | History is opt-in; deletion removes derived objects. |
| Opt-in local history | Planned | P11 local data controls (APP-012). |
| Model manager / cache | Planned | P11 model lifecycle (APP-014); no hidden download. |

## Non-goals for v1

- General-purpose or arbitrary-font OCR.
- Handwriting, cursive, lowercase distinctions, or multilingual text.
- Table structure, layout regions, or semantic document extraction.
- Cloud OCR, accounts, telemetry, or silent model downloads.
- Calibrated probability claims without a measured calibration step.
- macOS support.

## v1 vs post-v1

**v1 (MVP target):** bounded raster and multi-page PDF ingestion, explicit embedded-text extraction vs OCR, a production-validated OCR engine, page-level review, CLI/HTTP/MCP/WASM adapters on Windows/Linux, local processing, and honest capability disclosure. PDF remains Planned until browser and native acceptance tests pass.

**Post-v1:** advanced layout/table understanding, handwriting, broader languages/scripts beyond model/corpus evidence, PDF/A or PDF/UA conformance claims, form editing/signatures/attachments, image understanding (P9), cloud processing and macOS. Searchable PDF is a planned v1 release-train feature after review/geometry gates.

## Audit note

Public copy (README, `site/`, `wiki/`) was audited against this matrix on
2026-12-23. All user-facing claims are labelled experimental or planned where
appropriate; no ungrounded accuracy, speed, language, or release-readiness
claim was found. The classical recognizer is consistently described as an experimental
5×7 template baseline; the PP-OCRv6 native prototype is distinguished from application integration and production approval.
