# Architecture

## Principle

The primary OCR path is deterministic and non-neural. A neural model is a selective fallback, not a mandatory dependency or default inference step.

Pure algorithmic OCR has a real boundary: reliable arbitrary-font recognition across languages, handwriting, distortion, and degraded scans requires learned recognition or a substantial glyph corpus. The first implementation therefore has a narrow, explicit domain: clean printed Latin text in supported fonts and simple layouts.

## Implemented application foundation

The current workspace separates domain, application orchestration, engines, and adapters:

- clearocr-classical: grayscale/Otsu preprocessing, connected-component segmentation, line grouping and spacing, fixed 5×7 templates (A-Z, a-z, 0-9), and per-glyph abstention. It remains an experimental narrow recognizer.
- clearocr-core: bounded image decoding and versioned shared OCR document/page contracts, including typed PDF source geometry, provenance and routing metadata.
- clearocr-app: shared byte-to-result service, provider registry and selective region router. The PP-OCRv6 Small provider is optional behind the `inference` feature and requires explicitly acquired model files.
- clearocr-model: PP-OCRv6 ONNX inference, pinned model manifest, SHA-256 verification and explicit bounded acquisition transport. Neural quality, runtime and licensing remain release gates.
- clearocr-pdf: native PDFium adapter prototype; a version-matched runtime and clean-platform packaging remain open.
- clearocr-cli, clearocr-server, clearocr-mcp, and clearocr-wasm: adapters that call clearocr-app rather than reimplementing the pipeline. The browser app runs the shared WASM path locally.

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

## Implemented path and release gates

1. Raster intake validates supported types, dimensions and resource bounds before decoding.
2. Deterministic preprocessing, diagnostics, segmentation and template recognition produce typed results with explicit abstention semantics.
3. Optional PP-OCRv6 Small inference is registered only when the `inference` feature is enabled and verified model assets are present.
4. The selective router records attempts and route reasons. The Tier-C pilot now has family-isolated development/validation/held-out partitions, but only one source family in each split; calibration and general quality claims remain open pending a larger multi-family corpus.
5. Browser PDF.js supports bounded page rendering, embedded-text extraction with provenance, selected-page OCR and reviewed searchable-PDF export. Native PDFium runtime packaging and PDF-point acceptance remain open.
6. Browser storage is opt-in for the Studio library; OCR documents and source content are not uploaded. P12/P13 capabilities remain proposed until P11 release acceptance.

## Confidence and routing

Confidence is a routing signal, not a calibrated probability by default. Preserve engine-specific raw scores and meanings. Calibrate on held-out data, measure false fast-path acceptance against accepted coverage, and route at region level where geometry permits. Engine agreement is not independent proof. The route must support fallback, abstention and human review.

The current stages are separately attributed PDF text extraction, bounded diagnostics, deterministic fast path, optional confidence-based fallback, and user review. PP-OCRv6 is the selected optional model provider; pure-Rust LSTM candidates were evaluated as a feasibility track and are not active dependencies. Do not run every engine on every page. Keep region provenance and ordered engine attempts. Production thresholds require frozen validation and held-out evidence.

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
