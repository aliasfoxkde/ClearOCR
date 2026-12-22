# Architecture

## Principle

The primary OCR path is deterministic and non-neural. A neural model is a selective fallback, not a mandatory dependency or default inference step.

Pure algorithmic OCR has a real boundary: reliable arbitrary-font recognition across languages, handwriting, distortion, and degraded scans requires learned recognition or a substantial glyph corpus. The first implementation therefore has a narrow, explicit domain: clean printed Latin text in supported fonts and simple layouts.

## Implemented application foundation

The current workspace separates domain, application orchestration, engines, and adapters:

- clearocr-classical: grayscale binarization, connected components, rough line grouping, fixed 5x7 templates, and per-glyph abstention.
- clearocr-core: bounded image decoding and shared OCR domain contracts.
- clearocr-app: shared byte-to-result application service and pure job lifecycle reducer.
- clearocr-model: capability metadata only; no ONNX execution is present.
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
7. Fallback: OCRia-nano for uncertain regions where supported; otherwise abstain.
8. Assemble: reading order, text, boxes, confidence signals, warnings, and engine provenance.

## Confidence and routing

Confidence is a routing signal, not a calibrated probability by default. Evaluate false fast-path acceptance separately from false fallback. Route at region level so a difficult word does not force the entire page through the model.

Keep provenance per region: classical, ocria-nano, or merged.

## Runtime strategy

OCRia-nano is a multi-component ONNX pipeline. Reuse and benchmark existing ONNX/reference assets before considering conversion or a custom runtime. Model licensing and exact component inventory must be verified before distribution.

## Core API boundary

The core owns image decoding, input bounds, recognition options, and results. The application layer owns shared orchestration and job state. CLI, HTTP, MCP, and browser code are adapters. Model runtimes remain optional behind a narrow interface.
