# Implementation Plan

Tasks should be atomic, independently testable, and benchmarked where relevant.

## A — Foundation and contracts
1. Create the Rust workspace and CI formatting/lint/test jobs.
2. Define request, result, region, bounding-box, provenance, confidence, and error types.
3. Define supported formats and strict resource limits.
4. Establish a golden fixture format and corpus provenance manifest.
5. Add benchmark harness: CER, WER, exact-line accuracy, box IoU, latency, peak memory, model bytes.

## B — Deterministic image pipeline
1. Safe image loading and EXIF orientation.
2. Grayscale and contrast normalization.
3. Adaptive threshold variants.
4. Deskew estimation and correction.
5. Connected-component labeling.
6. Component filtering and noise rejection.
7. Line grouping and word grouping.
8. Glyph segmentation with split/merge diagnostics.
9. Template/feature recognizer for constrained Latin print.
10. Ambiguity rejection and deterministic regression tests.
11. Benchmark each stage and total fast-path latency.

## C — Confidence routing
1. Define independent confidence signals.
2. Calibrate thresholds on held-out corpus data.
3. Add region-level fallback.
4. Support `classical_only`, `fallback_if_uncertain`, and `model_only`.
5. Emit trace reasons for fallback.
6. Test false acceptance and fallback rates independently.

## D — OCRia-nano integration
1. Pin version, hashes, model card, and license.
2. Inspect LiteParse implementation before duplicating model orchestration.
3. Implement backend adapter for published ONNX components.
4. Verify preprocessing parity and tensor shapes.
5. Add native CPU inference tests.
6. Spike browser/WASM using documented tract path.
7. Compare crop and full-page inference.
8. Implement opt-in download/cache/hash verification.
9. Keep model weights out of Git and default release binaries.

## E — Quantization
1. Capture unquantized/reference outputs per component.
2. Test existing INT8 and UINT8 recognizer variants.
3. Quantize remaining eligible components individually to INT8.
4. Validate operator support and representative calibration data.
5. Evaluate INT4 only on supported operators.
6. Compare mixed precision and uniform precision.
7. Publish variants only when deployment metrics improve within the accuracy budget.

## F — Interfaces
1. CLI: file input, batch, text/JSON output, language and fallback options, optional trace.
2. HTTP: multipart upload, loopback default, request/page limits, health/version.
3. MCP: focused `ocr_image` tool with structured response.
4. Add cancellation and timeouts.
5. Test adapter parity against the core.

## G — Browser and release
1. Basic upload/preview/result UI.
2. Run classical path in WASM.
3. Load model backend on demand; expose size/progress/cache controls.
4. Validate browser memory and supported operators.
5. Add Linux/Windows/macOS builds after core stability.
6. Validate Android/iOS independently rather than assuming portability.
