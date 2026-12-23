# PaddleOCR Research Handoff

**Branch:** research/paddleocr-ecosystem-enhancements  
**Research:** [PaddleOCR ecosystem review](../knowledge/PADDLEOCR_ECOSYSTEM.md)  
**HF artifacts:** [PP-OCRv6 Hugging Face inventory](../knowledge/HUGGINGFACE_PP_OCRV6.md)  
**Tasks:** [P10 integration feasibility](../tasks/P10-paddleocr-integration-spike.md)

## Copy/paste agent instructions

Audit ClearOCR and complete P10 before proposing a production integration.

1. Read the ecosystem review and Hugging Face artifact inventory. Audit the current repository first: clearocr-model is only a status stub; no ONNX inference is implemented.
2. Pin and license-audit the Hugging Face detector/recognizer artifacts. Start with:
   - Small detector: https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx
   - Small recognizer: https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx
   Then inventory Tiny and Medium. Record immutable repo revisions, file hashes/byte sizes, model cards, exact licenses, inference.yml configs and language dictionaries.
3. Build a licensed, representative OCR corpus and reproducible scorer before making accuracy claims.
4. Prototype the complete Small pair natively with ONNX Runtime, including preprocessing, detector postprocessing, polygon/crop handling, CTC decoding and result assembly. Use PaddleOCR Python ONNX Runtime as a parity reference, not as proof of standalone graph completeness.
5. Prototype the official PaddleOCR.js SDK separately. Test both the built-in PP-OCRv6 Small preset and custom uncompressed ustar detector/recognizer archives built from Hugging Face inference.onnx + inference.yml. Verify YAML model_name and whether inference.json is needed.
6. Compare Tiny and Medium. Measure complete detector+recognizer pipeline, per-stage latency, CER/WER, detection recall/IoU, memory, cold-start, browser bundle, model download, WASM/WebGPU behavior and worker responsiveness.
7. Reconcile language support from exact recognizer dictionaries and direct tests; published pages contain inconsistent generic 48/50 language descriptions.
8. Review exact dependency and artifact licenses; generate an SBOM before any redistribution.
9. Produce an ADR recommending adopt/defer/reject, then implement only what meets measured quality, platform, licensing and resource gates.

Preserve ClearOCR's Rust shared-service architecture, deterministic-first path, optional neural inference, explicit checksum-verified acquisition and local-only default. Do not vendor the full Python PaddleOCR stack, port LCNetV4/LightSVTR into Rust without a proven need, commit model binaries, or equate ONNX files with a complete OCR pipeline. Keep PP-StructureV3/VL as separate higher-resource document-understanding work.

If an integration fails the acceptance gates, record the blocker and retain the existing approach. Work atomically in dedicated branches/worktrees and keep benchmarks reproducible.

## References

- PP-OCRv6 paper: https://arxiv.org/abs/2606.13108
- PaddleOCR upstream: https://github.com/PaddlePaddle/PaddleOCR
- Hugging Face team article: https://huggingface.co/blog/PaddlePaddle/pp-ocrv6
- Hugging Face model collection: https://huggingface.co/collections/PaddlePaddle/pp-ocrv6
- Browser SDK: https://paddleocr.dev/javascript
- Online demo: https://paddleocr.dev/online
- Independent CPU benchmark: https://paddleocr.dev/benchmarks
- License audit: https://paddleocr.dev/license
- Official browser deployment: https://www.paddleocr.ai/latest/en/version3.x/inference_deployment/cross_platform/browser.html
