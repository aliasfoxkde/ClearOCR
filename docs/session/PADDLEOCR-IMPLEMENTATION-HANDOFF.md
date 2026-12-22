# PaddleOCR Research Handoff

**Branch:** research/paddleocr-ecosystem-enhancements  
**Primary research:** [PADDLEOCR_ECOSYSTEM.md](../knowledge/PADDLEOCR_ECOSYSTEM.md)  
**Atomic plan:** [P10-paddleocr-integration-spike.md](../tasks/P10-paddleocr-integration-spike.md)

## Copy/paste agent instructions

Audit ClearOCR and use P10 to determine whether to integrate PaddleOCR. Start with PAD-001, PAD-002 and PAD-009: pin upstream/package/model versions, validate exact licenses and artifacts, and build a licensed representative OCR corpus. Then prototype PP-OCRv6 Small using native CPU ONNX Runtime and the official PaddleOCR.js SDK in isolated native/browser branches. Benchmark Tiny and Medium as bounds. Validate detector + recognizer together, language coverage, preprocessing/decoding, polygons, memory, cold/warm latency, WebGPU/WASM fallback, worker lifecycle, model caching and offline behavior. Only integrate after parity, quality, licensing and resource gates pass.

Preserve ClearOCR's Rust shared-service architecture, deterministic-first path, optional neural fallback, explicit checksum-verified model acquisition and local-only default. The current clearocr-model crate is only a status stub; there is no ONNX inference to swap yet. Do not vendor the full Python PaddleOCR stack, port LCNetV4/LightSVTR to Rust, add model binaries, or treat PaddleOCR.js as full PP-StructureV3/VL support.

Read the full research document and P10 task spec before implementation. Work atomically, use dedicated worktrees, produce reproducible benchmarks and an ADR, then reconcile TASKS.md/ROADMAP.md. If the candidates fail the target constraints, document the blocker and retain the existing path.

## References

- Paper: https://arxiv.org/abs/2606.13108
- Upstream: https://github.com/PaddlePaddle/PaddleOCR
- Browser SDK: https://paddleocr.dev/javascript
- Demo: https://paddleocr.dev/online
- Independent CPU benchmark: https://paddleocr.dev/benchmarks
- License audit: https://paddleocr.dev/license
- Official browser deployment: https://www.paddleocr.ai/latest/en/version3.x/inference_deployment/cross_platform/browser.html
