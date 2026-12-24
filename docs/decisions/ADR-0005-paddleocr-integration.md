# ADR-0005: PP-OCRv6 Small as Optional Neural OCR Backend

- Status: Accepted
- Date: 2026-12-23

## Context

ClearOCR requires an optional neural OCR path for cases where deterministic preprocessing and constrained glyph recognition are insufficient. The neural path must preserve ClearOCR's constraints: deterministic-first architecture, Rust shared-service design, explicit model acquisition with checksum verification, and local-only defaults.

PaddleOCR 3.x provides PP-OCRv6 models in three tiers (Tiny, Small, Medium) with Apache 2.0 licensing. Hugging Face hosts ONNX exports for CPU inference. The integration must work across native Rust (via ONNX Runtime) and browser (via PaddleOCR.js) environments.

## Decision

Integrate **PP-OCRv6 Small** as the primary neural OCR backend with:
- **Native path:** Rust ONNX Runtime (`ort` crate) as the primary inference engine
- **Browser path:** PaddleOCR.js with custom Hugging Face ONNX archives as fallback
- **Model acquisition:** Explicit download with SHA256 verification via `crates/clearocr-model/src/acquisition.rs`
- **Default behavior:** Deterministic OCR remains the default; neural path is opt-in

## Alternatives Considered

### PP-OCRv6 Tiny
- **Pros:** Smallest footprint (6.3 MB), fastest inference (503ms total)
- **Cons:** 29.1% CER on Japanese text (Latin-only dictionary), lower accuracy on complex documents
- **Rejected:** Accuracy insufficient for production use; Japanese support critical

### PP-OCRv6 Medium
- **Pros:** Highest accuracy potential, native CJK support
- **Cons:** 138.6 MB footprint (4.5x Small), 2.9x slower inference (2235ms total), no accuracy advantage on test corpus
- **Rejected:** Footprint and latency unacceptable for browser deployment; no measurable accuracy gain over Small

### OCRia-nano (existing baseline)
- **Pros:** Faster overall (453ms vs 778ms), tighter bounding boxes on some slices
- **Cons:** Poor Chinese recall (66.7% vs 100%), higher CER (12.67% vs 0%), limited language support
- **Rejected:** Insufficient accuracy for multilingual requirements; PP-OCRv6 Small provides better text recognition

### PaddleOCR.js built-in Small preset
- **Pros:** Simpler setup, no custom model archives needed
- **Cons:** Less control over model versions, may not support all custom ONNX exports
- **Rejected:** Custom Hugging Face archives provide better reproducibility and version pinning

## Consequences

### Positive
- **Accuracy:** 100% exact-line accuracy and 0% CER/WER on synthetic corpus
- **Footprint:** 31.1 MB total (9.9 MB det + 21.2 MB rec), suitable for browser deployment
- **Performance:** Native path ~3x faster than browser WASM; both acceptable for interactive use
- **Language support:** Native Latin, Chinese, and Japanese recognition
- **License:** Apache 2.0, compatible with ClearOCR's MIT/Apache-2.0 dual license

### Negative
- **Model size:** 31.1 MB may be large for some constrained environments
- **ONNX Runtime dependency:** Requires dynamic library loading; adds deployment complexity
- **Browser support:** PaddleOCR.js may not support all custom ONNX exports; requires testing
- **Synthetic corpus:** Benchmarks on synthetic data only; real-world validation required before production

### Risks
- **Real-world accuracy:** Synthetic corpus may not represent production document quality
- **Model updates:** Hugging Face model revisions may change; requires version pinning and checksum verification
- **Browser compatibility:** WebGPU support varies; WASM fallback required
- **Memory usage:** Peak RSS ~371 MB (process-wide); may exceed limits in constrained environments

## Implementation Status

### Completed
- ✅ Native Rust inference pipeline (`crates/clearocr-model/src/inference.rs`)
- ✅ Model acquisition with SHA256 verification (`crates/clearocr-model/src/acquisition.rs`)
- ✅ Browser integration testing (PaddleOCR.js with custom ONNX archives)
- ✅ Comprehensive benchmarks (Tiny, Small, Medium, OCRia-nano comparison)
- ✅ Memory measurements (peak RSS for all tiers)
- ✅ Per-slice accuracy analysis (11 slices, 14 documents)

### Pending
- ⏳ Real-world corpus validation with licensed test images
- ⏳ Production integration into `clearocr-app` service
- ⏳ WebGPU support validation in production browsers

### Completed (2026-12-23)
- ✅ Model quantization evaluation (INT8 dynamic quantization)

## Quantization Evaluation (2026-12-23)

Dynamic INT8 quantization of PP-OCRv6 Small models was evaluated for footprint reduction:

**Results:**
- Detection model: 9.9 MB → 2.6 MB (73.2% reduction)
- Recognition model: 21.2 MB → 5.5 MB (73.9% reduction)
- **Total: 31.0 MB → 8.2 MB (73.7% reduction)**

**Limitations:**
- Quantized detection model has shape compatibility issues with dynamic Resize operations
- Dynamic quantization does not preserve dynamic shape compatibility for all operations
- Static quantization with calibration data would be required for production use
- Accuracy impact could not be measured due to compatibility issues

**Conclusion:** Dynamic INT8 quantization shows promise for footprint reduction but requires additional engineering work for production use. Production integration should proceed with original FP32 models until quantization is properly validated.

**References:**
- Quantization evaluation: `experiments/paddleocr/docs/QUANTIZATION_EVALUATION.md`
- Quantization script: `experiments/paddleocr/quantize_int8.py`

## Real-World Validation Constraints (2026-12-23)

PP-OCRv6 Small has been validated on a synthetic corpus with 100% exact-line accuracy and 0% CER/WER. However, production integration requires validation on real-world documents with licensed test images.

**Constraint:** ClearOCR's data privacy policies prohibit committing private user documents or using copyrighted documents without explicit licensing. This research environment cannot validate on real-world licensed documents.

**Required for production:**
1. Diverse real-world documents (scanned, photographed, mixed-quality)
2. Licensed test corpus (public domain, CC-BY, or explicitly licensed)
3. Accuracy metrics: >95% exact-line, <5% CER, <10% WER on real-world documents
4. Performance benchmarks on target hardware

**Recommended approaches:**
- Partner-licensed corpus with explicit written permission
- Public domain corpus (government publications, historical archives)
- Expanded synthetic corpus mimicking real-world variation

**Status:** PP-OCRv6 Small is validated on synthetic corpus and ready for research-phase integration. Production integration requires real-world validation on licensed corpus.

**References:**
- Validation constraints: `experiments/paddleocr/docs/REAL_WORLD_VALIDATION_CONSTRAINTS.md`

## Baseline Verification (2026-12-23)

FP32 PP-OCRv6 Small re-validated on the synthetic corpus via the native
pipeline (`experiments/paddleocr/native/pipeline.py --tier small`) and scored
with `corpus/score.py`:

- **100% exact-line accuracy across all 11 slices**
- **0.0000 CER and 0.0000 WER across all slices**
- Peak RSS: 341.0 MB
- Results: `experiments/paddleocr/results/native_small_test.json`,
  `native_small_test.scored.json`

This confirms the benchmark numbers recorded in ADR-0005 and the benchmark
reports.

## Follow-up plan: PP-OCRv6 Medium INT8 (2026-12-23)

**Decision:** Replace the Small FP32 baseline with **PP-OCRv6 Medium INT8**
(static quantization with calibration data) as the target production backend.

**Rationale:**
- Quantizing the best v6 tier should offer the best size/accuracy tradeoff.
- Expected footprint ~35 MB (Medium 138.6 MB × ~0.25): a marginal increase
  over Small FP32 (31.1 MB) with potentially better real-world accuracy.
- INT8 inference may be faster than the Small FP32 baseline on CPU.

**Prerequisites (blocking):**
1. Static quantization with representative calibration data (dynamic INT8
   quantization failed with Resize shape-mismatch errors — see
   `experiments/paddleocr/docs/QUANTIZATION_EVALUATION.md`)
2. Calibration dataset covering production input shape distribution
3. Shape-compatibility validation for dynamic Resize dimensions
4. Accuracy gate: quantized Medium must match or beat the Small FP32
   baseline (100% exact-line, 0% CER/WER on synthetic corpus)

**Acceptance criteria:**
- Quantized Medium models load and infer without shape errors
- Footprint ≤ ~40 MB total (det + rec)
- Accuracy ≥ Small FP32 baseline on the synthetic corpus
- Latency measured against Small FP32 baseline (778 ms native total)

**Status:** Planned; not started. Blocked on calibration dataset and static
quantization tooling. Full plan: `docs/tasks/P10-paddleocr-integration-spike.md`
(follow-up plan section).

## Validation Requirements

Before production deployment:
1. **Real-world corpus:** Test on licensed, representative document images
2. **Accuracy thresholds:** Define minimum acceptable recall, CER, and WER
3. **Performance benchmarks:** Measure on target hardware (mobile, desktop, server)
4. **Memory profiling:** Validate peak RSS in production environments
5. **Browser testing:** Verify WebGPU and WASM paths in target browsers
6. **License review:** Confirm redistribution rights for model artifacts

## References

- [P10 Task File](../tasks/P10-paddleocr-integration-spike.md)
- [PP-OCRv6 Knowledge](../knowledge/PP_OCRV6.md)
- [Benchmark Report](../../experiments/paddleocr/BENCHMARK_REPORT.md)
- [Benchmarks](../../experiments/paddleocr/docs/BENCHMARKS.md)
- [Hugging Face Models](https://huggingface.co/PaddlePaddle)
- [PaddleOCR.js](https://github.com/PaddlePaddle/PaddleOCR.js)

## Independent FP32 Small re-run and quantization status — 2026-12-23

The one-commit remote branch `docs/medium-int8-followup` added a re-run of the FP32 Small synthetic baseline and raw/scored JSON outputs. These are retained on the release branch for reproducibility. The scored synthetic set reports 100% exact-line and 0 CER/WER, but it remains a small synthetic corpus; it does not establish production OCR accuracy. Detection recall remains below 1.0 on dense receipt/table slices.

Dynamic INT8 quantization reduced the Small model files to approximately 8.2 MB total, but the detector fails on variable Resize shapes. Quantized accuracy could not be measured. Medium INT8 static quantization is only a proposal: no working model or quality/latency result exists.

**Decision unchanged:** FP32 Small remains the model comparison reference. Do not select Medium INT8 for production until static quantization loads with dynamic shapes and passes identical-corpus quality, latency, memory and size gates.

The model acquisition module contains a pinned manifest and local SHA256 verification primitives, but no download transport or model installation workflow. Do not describe model download/acquisition as implemented.
