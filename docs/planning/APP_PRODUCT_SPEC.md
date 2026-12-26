# ClearOCR OCR application — Product specification

**Status:** Product direction and implementation contract. **Phase:** P11.  
**Targets:** Web/PWA, Windows x64 and Linux x64. PDF is a first-class v1 input. macOS deferred.

## Product definition

ClearOCR is a privacy-first OCR application for extracting text from images and documents while keeping source material under the user's control. It is a complete workflow: import, prepare, recognize, inspect, correct, organize and export.

Always distinguish engine capability, result certainty and data location. The default is on-device processing and no document network egress.

## Principles

- Local by default: no account, cloud OCR, telemetry or hidden uploads.
- Honest capability: no ungrounded accuracy percentages or language lists.
- One behavior contract: Rust domain/application service owns OCR semantics; CLI/HTTP/MCP/WASM/desktop are adapters.
- Explicit model lifecycle: optional, separately licensed weights, user-initiated acquisition and integrity verification.
- User owns the result: edits are preserved across reruns.
- Recoverable: cancellation and partial failures do not discard successful pages.
- Progressive: limited deterministic capability remains usable; unavailable features are labelled.

## Users and core jobs

General users extract text from screenshots/scans/photos. Office users process receipts/forms/invoices and multi-page scans. Privacy-conscious users need local handling and clear retention controls. Developers need JSON/CLI/HTTP/MCP and provenance. Mobile users need camera/gallery and touch-first review.

## End-to-end workflow

1. Import via drag/drop, file picker, clipboard, camera/gallery and bounded batch selection of raster images and multi-page PDFs.
2. Inspect name/type/page count/dimensions/size and safe preview; reject invalid inputs clearly.
3. Prepare with rotate/crop/deskew/resize/contrast/grayscale/binarize/denoise. Preserve original; make transforms reversible.
4. Configure engine and supported language/script; expose thresholds without implying calibration.
5. Recognize with per-page progress/stage/time and cancellation where supported. Run off the UI thread.
6. Review synchronized source image, line/polygon overlays, text and warnings.
7. Correct with edit/reorder/split/merge/accept/reject and per-job edit history.
8. Export selected/all pages or regions.
9. Optionally retain in local history; deletion removes image/result blobs and thumbnails.

## MVP features

- Responsive desktop two-pane and mobile single-column/tabbed workspace.
- PNG, JPEG, WebP, BMP and TIFF where decoder parity is verified.
- Multi-page PDF import in browser/PWA and native adapters, with page count/metadata, page selection/ranges, lazy thumbnails and page-level validation.
- Bounded queue, validation, file metadata and local preview.
- Shared Rust/WASM engine contract, progress/errors and explicit uncertainty.
- Editable text, line list, source preview and region overlay.
- Copy all/selection and TXT/JSON export.
- Explicit engine capability and selection.
- No cloud account, remote OCR, telemetry or hidden model download.

## Full application features

- Advanced PDF workflow: page reorder/rotate, page-level OCR, embedded-text extraction as a distinct source, and searchable PDF export after review/editing and coordinate mapping are validated. Multi-page PDF import/page selection is part of the v1 baseline above.
- Camera capture, gallery and clipboard flow.
- Before/after preprocessing with undo/reset.
- Batch queue with bounded concurrency, pause/resume/cancel and page-level errors.
- Region/text-synchronized editing, undo/redo, split/merge and ordering.
- TXT/Markdown/JSON, CSV for validated tables and searchable PDF. DOCX only with proven layout fidelity.
- Opt-in local Studio library for user-authored/imported Markdown, filename-derived editable classification suggestions, bounded user-authored tags, source/date metadata, safe preview, export and revision history. Keep this distinct from OCR job history until the OCR workflow is connected; image/PDF source references remain filename-only until source handling is integrated.
- Optional model manager: exact version, languages, size/hash/license, download progress/cache/remove.
- Deterministic image diagnostics for blur, contrast, skew, resolution and text scale.
- Accessibility, keyboard shortcuts, theme, localization-ready UI and reduced motion.

Post-MVP: table structure, layout regions, handwriting, semantic extraction, document classification, sync/accounts, HEIC/SVG and broader languages after data/runtime/licence evaluation.

## Inputs and safety

| Input | Scope |
|---|---|
| PNG/JPEG/BMP/WebP | MVP |
| TIFF | MVP after browser/native parity; define multi-frame behavior |
| PDF | First-class v1 input; multi-page rendering, embedded-text extraction policy and page-level OCR |
| HEIC/HEIF | Later, platform decoder/licensing review |
| SVG | Excluded initially; consider sanitized rasterization only |

Central safeguards: bound bytes, decoded dimensions/pixels, PDF page count/page boxes/rendered pixels, memory, time and concurrency; reject decompression bombs/malformed headers/xref structures; validate contents, not extension alone; release object URLs/images/tensors/workers/sessions; never render OCR output as HTML. Do not execute PDF actions, fetch remote resources or extract attachments. Password-protected PDFs use an explicit in-memory password prompt; no password bypass.

Existing byte/dimension/pixel tests are a starting point, not final resource policy. Measure desktop and mobile-class memory.

## Engine strategy

The current Otsu + connected-component + fixed 5×7 template recognizer (upper/lowercase Latin, digits) remains experimental and is not general OCR. Improve it as a narrow fast path with bounded diagnostics, adaptive preprocessing, more robust line/word segmentation and interpretable glyph features; do not expand it through unmeasured special cases.

A PP-OCRv6 Small native ONNX prototype exists in clearocr-model but is not connected to clearocr-app. Its manifest/hash verification primitives and the explicit download transport (PR #32) exist, but real-world quality validation remains open. Compare it with pure-Rust LSTM candidates (`tesseract-core`, `tesseroxide`) and the learned Rust `ocrs` engine before selecting the general fallback. Do not add all engines by default. Engine selection must consider language/model coverage, native and WASM build/runtime, model/data licences, quality, cold/warm latency, memory and artifacts.

The engine capability contract must include ID/version, scripts/languages validated, input types, geometry, runtime, model identity/hash, calibration semantics and feature flags. Do not use OCRia-nano or licensed derivatives without separate written licensing. Raw scores are not probabilities unless calibrated; preserve score type, route provenance, abstention reason and user edits.

## Document and PDF behavior

PDF is treated as a multi-page document, not a single image. Page-level source metadata includes page index/number, MediaBox/CropBox, rotation, raster dimensions, render scale and a reversible pixel-to-PDF-point transform. Browser PDF.js and native PDFium adapters feed the same page/job orchestration contract. Do not place PDF.js/PDFium objects in domain state.

A page may use embedded PDF text extraction or raster OCR. These origins must remain distinguishable; embedded text has no OCR score. Mixed documents make this decision per page. Re-OCR is explicit and must not silently duplicate an existing text layer. Page errors do not discard successful pages. The original PDF remains immutable.

Searchable PDF export creates a new output with reviewed text positioned through the recorded transform. It must disclose that modified output does not retain validity of source digital signatures. PDF/A and PDF/UA are not v1 claims.

## Versioned result schema

Required concepts: document/page IDs, source hash/dimensions, engine/model ID and revision, runtime/config hash, transform history, stable region IDs and source-coordinate polygons, reading order, raw/edited text and edit state, tokens, scores/calibration status/threshold, acceptance state, provenance, fallback, warnings, optional timings and schema version.

Original-source pixel coordinates are authoritative. Every crop/rotate/deskew/scale/perspective transform must map back. UI zoom/pan never mutates stored geometry.

## Privacy and storage

Session memory is default. History is opt-in. IndexedDB/Cache Storage may be evicted and are not encrypted vaults. Provide per-job delete/clear/export, including thumbnails, derived rasters/text/exports. Never log document bytes, text, filenames or paths. No analytics by default. No silent remote API/model path.

## Quality gates

Release-ready app completes primary workflow on keyboard/touch, presents truthful capability/uncertainty, preserves originals/edits, stays responsive, prevents unapproved document network egress, passes resource/worker/storage tests, maintains native/browser contract parity, discloses limits and ships only license-cleared dependencies/models. No performance/accuracy/language/offline claim without reproducible evidence.
