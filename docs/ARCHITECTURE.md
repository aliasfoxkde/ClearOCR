# Architecture

## Principle

The primary OCR path is deterministic and non-neural. The neural model is a selective fallback, not a mandatory dependency or default inference step.

Pure algorithmic OCR has a real boundary: reliable arbitrary-font recognition across languages, handwriting, distortion, and degraded scans requires learned recognition or a substantial glyph corpus. The first implementation therefore has a narrow, explicit domain: clean printed Latin text in supported fonts and simple layouts.

## Implemented baseline

The current workspace separates:
- clearocr-classical: grayscale binarization, connected components, rough line grouping, fixed 5x7 templates, and per-glyph abstention.
- clearocr-core: bounded image decoding and shared OCR API.
- clearocr-cli, clearocr-server, clearocr-mcp, and clearocr-wasm: thin front ends over the same core.
- clearocr-model: capability metadata only; no ONNX execution is present.

The classical recognizer is an experimental baseline. Its isolated-component assumptions make it unsuitable for detached marks, touching characters, most punctuation, lowercase, arbitrary fonts, and general documents.

## Intended full pipeline

1. Decode and validate: supported raster formats, metadata, bounded dimensions, and memory.
2. Image diagnostics: blur, contrast, skew, foreground density, and estimated text scale.
3. Preprocess: grayscale, local/adaptive threshold, morphology, deskew, and scale normalization.
4. Segment: connected components; geometric filtering; line/word grouping; glyph split/merge.
5. Classical recognition: deterministic templates and interpretable feature scoring.
6. Confidence gate: score margin, geometry, segmentation quality, line consistency, optional lexicon checks, and image quality.
7. Fallback: OCRia-nano for uncertain regions where supported; otherwise full-page inference and region-aware merge.
8. Assemble: reading order, text, boxes, confidence signals, warnings, and engine provenance.

## Confidence and routing

Confidence is a routing signal, not a calibrated probability by default. Evaluate false fast-path acceptance separately from false fallback. Route at region level so a difficult word does not force the entire page through the model.

Keep provenance per region: classical, ocria-nano, or merged.

## Runtime strategy

OCRia-nano is a multi-component ONNX pipeline. Reuse and benchmark existing ONNX/reference assets before considering conversion or a custom runtime. Model licensing and exact component inventory must be verified before distribution.

## Core API boundary

The core owns image decoding, input bounds, recognition options, and results. CLI, HTTP, MCP, and browser code are adapters. Model runtimes remain optional behind a narrow interface.
