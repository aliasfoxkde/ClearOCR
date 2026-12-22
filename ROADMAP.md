# Roadmap

Milestones are evidence-gated. Do not expand platform support or promote a quantized model before accuracy and performance are measured.

## M0 — Scope and baselines
- [ ] Choose the application license.
- [ ] Define initial languages, image formats, page limits, and target domain.
- [ ] Create a redistributable corpus with ground-truth text and region boxes.
- [ ] Benchmark OCRia-nano and Tesseract as external reference baselines.
- [ ] Pin model version, hashes, runtime versions, and license snapshot.

**Exit:** repeatable baseline report and documented scope.

## M1 — Deterministic fast path
- [ ] Safe image decoding, orientation normalization, and pixel limits.
- [ ] Grayscale, contrast normalization, adaptive thresholding, denoising, and deskew.
- [ ] Connected-component extraction and geometric filtering.
- [ ] Line, word, and glyph segmentation with split/merge diagnostics.
- [ ] Deterministic template/feature-based glyph recognizer.
- [ ] Ambiguity scoring and conservative rejection.
- [ ] Golden tests and per-stage benchmarks.

**Exit:** demonstrably fast OCR for the constrained clean-print corpus, with a measured false-accept rate.

## M2 — Selective OCRia-nano fallback
- [ ] Integrate the published OCRia-nano ONNX pipeline behind a backend interface.
- [ ] Verify preprocessing, tensor shapes, outputs, and reference parity.
- [ ] Evaluate crop-level fallback versus full-page fallback.
- [ ] Add region-level routing and result merge/provenance.
- [ ] Add opt-in model download, hash verification, and cache management.

**Exit:** improved hard-case accuracy without model execution on accepted fast-path regions.

## M3 — Quantization
- [ ] Establish reference outputs and metrics for each component.
- [ ] Test supplied INT8 Latin and UINT8 x86 recognizer variants.
- [ ] Quantize other eligible components independently to INT8.
- [ ] Evaluate mixed precision.
- [ ] Test INT4 only where operators and runtimes support it.
- [ ] Publish quality/latency/size/RAM matrix by target architecture.

**Exit:** validated quantized variants; no default selected on file size alone.

## M4 — Shared Rust core and interfaces
- [ ] Stable request/result/error types.
- [ ] CLI with text, JSON, batch, and trace output.
- [ ] HTTP API, loopback by default, with strict limits.
- [ ] MCP server with a focused OCR tool.
- [ ] Verify all adapters use the same core behavior.

## M5 — Browser and native delivery
- [ ] Browser UI and WASM deterministic path.
- [ ] On-demand neural fallback with visible download size/progress.
- [ ] Linux, Windows, and macOS release builds.
- [ ] Android/iOS feasibility and packaging spikes.
- [ ] CI smoke tests, checksums, SBOM, and release notes.

## M6 — Hardening and v0.1
- [ ] Fuzz decoders and malformed inputs.
- [ ] Memory, pixel, page, request, and timeout limits.
- [ ] Offline operation after model download.
- [ ] Dependency/model notices and provenance.
- [ ] Regression suite and release checklist.
