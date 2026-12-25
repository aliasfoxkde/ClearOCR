# Architecture

## Principle

The primary OCR path is deterministic and non-neural. A neural model is a selective fallback, not a mandatory dependency or default inference step.

Pure algorithmic OCR has a real boundary: reliable arbitrary-font recognition across languages, handwriting, distortion, and degraded scans requires learned recognition or a substantial glyph corpus. The first implementation therefore has a narrow, explicit domain: clean printed Latin text in supported fonts and simple layouts.

## Implemented application foundation

The current workspace separates domain, application orchestration, engines, and adapters:

- clearocr-classical: grayscale binarization, connected components, rough line grouping, fixed 5x7 templates (A-Z, a-z, 0-9), and per-glyph abstention.
- clearocr-core: bounded image decoding and shared OCR domain contracts.
- clearocr-app: shared byte-to-result application service and pure job lifecycle reducer.
- clearocr-model: PP-OCRv6 detector/recognizer ONNX inference prototype, postprocessing, pinned manifest and SHA-256 verification. The prototype is not wired into clearocr-app; the acquisition HTTP transport is not implemented.
- clearocr-cli, clearocr-server, clearocr-mcp, and clearocr-wasm: adapters that call clearocr-app rather than reimplementing the pipeline.

The classical recognizer is an experimental baseline. Its isolated-component assumptions make it unsuitable for detached marks, touching characters, most punctuation, lowercase, arbitrary fonts, and general documents.

## Application state and reducer

The application layer owns job lifecycle metadata only. Raster buffers, tensors, model sessions, and other large resources remain in effect-owned contexts rather than reducer state.

The initial reducer models queued, decoding, recognizing, completed, failed, and cancelled states. It is a pure transition function with explicit invalid-transition errors. The current synchronous service does not yet need an asynchronous effect runner; cancellation tokens and effect scheduling should be introduced with actual asynchronous pipeline stages, not as unused framework scaffolding.

Keep this deliberately small:
- no global mutable store;
- no event-sourcing database;
- no actor framework;
- no reducer in pixel or glyph loops;
- no large image buffers in state snapshots.

## Intended full pipeline

1. Decode and validate: supported raster formats, metadata, bounded dimensions, and memory.
2. Image diagnostics: blur, contrast, skew, foreground density, and estimated text scale.
3. Preprocess: grayscale, local/adaptive threshold, morphology, deskew, and scale normalization.
4. Segment: connected components; geometric filtering; line/word grouping; glyph split/merge.
5. Classical recognition: deterministic templates and interpretable feature scoring.
6. Confidence gate: score margin, geometry, segmentation quality, line consistency, optional lexicon checks, and image quality.
7. Optional neural path: integrate PP-OCRv6 Small through the engine registry only after licence/runtime and real-world corpus gates; otherwise abstain.
8. Assemble: reading order, text, boxes, confidence signals, warnings, and engine provenance.

## Confidence and routing

Confidence is a routing signal, not a calibrated probability by default. Preserve engine-specific raw scores and meanings. Calibrate on held-out data, measure false fast-path acceptance against accepted coverage, and route at region level where geometry permits. Engine agreement is not independent proof. The route must support fallback, abstention and human review.

The target stages are: trusted PDF text extraction (separately attributed), bounded diagnostics, deterministic fast path, confidence gate, selected pure-Rust LSTM fallback, optional PP-OCRv6 provider for unresolved/out-of-envelope cases, and review. Do not run every engine on every page. Keep region provenance and ordered engine attempts.

Detailed algorithm and contract requirements are in [OCR pipeline and routing](planning/OCR_PIPELINE_AND_ROUTING.md); candidate status is in [OCR engine research](knowledge/OCR_ENGINE_CANDIDATES.md).

## Runtime strategy

PP-OCRv6 Small is the leading existing model-based candidate. The current Rust prototype implements detection/recognition and postprocessing, but application integration and real-world quality validation remain outstanding. Its model manifest and hash-verification primitives exist; the download transport is deliberately not implemented. Preserve exact model revisions, dictionary, preprocessing, checksums and licence notices. Model acquisition remains explicit.

Pure-Rust LSTM candidates `tesseract-core` and `tesseroxide`, plus `ocrs`, are feasibility candidates, not dependencies selected for release. Verify actual supported models/languages, WASM target, memory and build dependencies before selection. Do not treat a pure-Rust implementation as model-free.

## PDF and multi-page documents

PDF is a first-class v1 input target, not an image decoder format. Browser/PWA uses a self-hosted PDF.js worker; native Windows/Linux uses an optional clearocr-pdf adapter over PDFium. Both produce a format-neutral page input for clearocr-app. PDF-specific handles and parser objects remain outside core result types.

The OCR contract uses page-raster pixel coordinates for region geometry. Schema v2 adds typed raster/PDF source metadata, MediaBox/CropBox, rotation, render DPI and a reversible mapping between raster pixels and PDF points. `read_document_json` migrates v1 raster results with an explicit identity transform and preserves their existing pixel-box meaning. Embedded text extraction is a separate line origin and cannot carry OCR glyph scores.

The original PDF is immutable. Process pages incrementally with page-level progress, cancellation and partial recovery. Bound bytes, page count, dimensions, pixel area, in-flight memory and render time. Do not execute PDF actions, fetch remote resources or extract attachments. Searchable PDF export creates a new file only after review/editing and coordinate transforms are stable.

See [PDF architecture](planning/PDF_SUPPORT_ARCHITECTURE.md), [PDF research](knowledge/PDF_SUPPORT_RESEARCH.md) and [ADR-0006](decisions/ADR-0006-pdf-support-architecture.md).

## Core API boundary

The core owns image decoding, input bounds, recognition options, and results. The application layer owns shared orchestration and job state. CLI, HTTP, MCP, and browser code are adapters. Model runtimes remain optional behind a narrow interface.
