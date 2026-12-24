# PP-OCRv6 Integration Handoff

**Status:** P10 feasibility work is merged to main. A native Rust ONNX detection/recognition prototype, postprocessing, pinned PP-OCRv6 Small model manifest and SHA-256 verification primitives exist. This is not yet production application integration.

## Current facts

- `crates/clearocr-model/src/inference.rs` contains the detector/recognizer pipeline.
- `crates/clearocr-model/src/postprocess.rs` contains detection postprocessing, perspective crop and CTC decoding helpers.
- `crates/clearocr-model/src/acquisition.rs` contains pinned manifest entries and local-file checksum verification. The download transport is deliberately not implemented.
- `clearocr-app::OcrService` still invokes the classical recognizer directly. No shared provider registry selects the neural prototype yet.
- The browser PaddleOCR.js work is an evaluation prototype, not the production app integration.
- The 14-image synthetic benchmark is feasibility evidence only. It does not justify a broad accuracy or language claim.
- PP-OCRv6 Small is the leading integration candidate, subject to exact artifact/license/runtime review and representative real-world corpus gates. OCRia-nano remains excluded until its exact component licensing is resolved.

## Next steps

1. Follow the current [release/PDF implementation handoff](RELEASE-PREPARATION-HANDOFF.md) and [release plan](../planning/RELEASE_PREPARATION_PLAN.md); do not revive the deleted research branch.
2. Complete the shared engine registry before connecting the prototype to adapters.
3. Verify all pinned model files, dictionaries, preprocessing, output shapes, ONNX Runtime version and notice closure.
4. Implement explicit, user-initiated model acquisition: bounded streaming, cancel, temp file, SHA-256 verification, atomic install and clear removal behavior. No auto-download.
5. Build a licensed representative real-world corpus before selecting thresholds or publishing accuracy/language claims.
6. Measure CER/WER, exact-line accuracy, detection recall/IoU, false acceptance, abstention, cold/warm latency, peak memory and native/browser parity.

## Research references

- [PaddleOCR ecosystem research](../knowledge/PADDLEOCR_ECOSYSTEM.md)
- [PP-OCRv6 artifact inventory](../knowledge/HUGGINGFACE_PP_OCRV6.md)
- [P10 feasibility tasks](../tasks/P10-paddleocr-integration-spike.md)
- [Third-party/model licensing](../THIRD_PARTY_AND_MODEL_LICENSES.md)
