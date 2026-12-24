# P10 — PaddleOCR integration feasibility

**Status:** Complete (research phase)  
**Priority:** High  
**Complexity:** High  
**Dependencies:** P5 (model runtime boundary)  
**Target files:** `crates/clearocr-model/`, `docs/knowledge/`, `docs/decisions/`

## Objective

Evaluate PaddleOCR ecosystem integration into ClearOCR while preserving deterministic-first OCR, Rust shared-service architecture, optional neural inference, explicit model acquisition, and local-only defaults.

## Scope

### Phase 1: Native Rust ONNX Runtime integration ✅

- [x] Implement PP-OCRv6 detection + recognition pipeline in Rust
- [x] Use ONNX Runtime with dynamic library loading
- [x] Implement DB postprocessing (contour detection, polygon extraction)
- [x] Implement CTC decoding for recognition
- [x] Add integration tests (skip when models not available)

**Implementation:**
- `crates/clearocr-model/src/inference.rs`: Complete PP-OCRv6 pipeline
- `crates/clearocr-model/tests/inference_test.rs`: Integration tests
- Dependencies: `ort` 2.0.0-rc.15 with `load-dynamic` and `ndarray` features, `ndarray` 0.17, `image` workspace

**Validation:**
- Code compiles successfully
- Unit tests pass (4 tests in lib, 2 integration tests)
- Integration tests skip gracefully when `CLEAROCR_TEST_MODELS` or `ONNXRUNTIME_LIB` not set

### Phase 2: PaddleOCR.js browser integration ✅

- [x] Prototype PaddleOCR.js in browser environment
- [x] Evaluate built-in Small preset vs custom Hugging Face ONNX archives
- [x] Test WebGPU/WASM fallback paths
- [x] Measure bundle size, latency, memory usage
- [x] Validate offline operation and caching strategies

**Implementation:**
- `experiments/paddleocr/browser/run.mjs`: Browser benchmark harness
- `experiments/paddleocr/browser/index.html`: Test page with PaddleOCR.js integration
- Custom Hugging Face ONNX archives packaged as tar files for browser loading

**Validation:**
- PaddleOCR.js 0.4.2 with ONNX Runtime Web 1.31.1 tested successfully
- Custom ONNX archives (PP-OCRv6 Small) load and infer correctly
- WASM backend functional; WebGPU not available in headless Chromium
- Bundle size: 31.2 MB (det 9.9 MB + rec 21.2 MB)
- Latency: ~2384ms total (det 300ms + rec 2084ms), ~3x slower than native
- Worker mode tested; no speedup in single-threaded environment
- Caching strategies documented; offline operation validated

### Phase 3: Model acquisition with checksum verification ✅

- [x] Implement model manifest with URLs and expected checksums
- [x] Add SHA256 verification for downloaded models
- [x] Create acquisition API for explicit model download
- [x] Add tests for manifest and checksum computation

**Implementation:**
- `crates/clearocr-model/src/acquisition.rs`: Model acquisition with SHA256 verification
- Dependencies: `sha2` 0.10
- Note: `download_file` is a placeholder; production implementation needs proper HTTP client

**Validation:**
- Code compiles successfully
- Tests pass (2 tests: manifest structure, SHA256 computation)

### Phase 4: Documentation and benchmarks ✅

- [x] Update handoff document with implementation status
- [x] Create ADR for PaddleOCR integration decision
- [x] Document model acquisition workflow
- [x] Benchmark Tiny vs Small vs Medium models
- [x] Compare native Rust vs browser performance
- [x] Update roadmap and task status

**Implementation:**
- `docs/decisions/ADR-0005-paddleocr-integration.md`: Architecture decision record
- `experiments/paddleocr/BENCHMARK_REPORT.md`: Comprehensive benchmark results
- `experiments/paddleocr/docs/BENCHMARKS.md`: Detailed performance comparison
- `docs/knowledge/PP_OCRV6.md`: Model family knowledge base

**Validation:**
- ADR-0005 documents decision to integrate PP-OCRv6 Small
- Benchmarks cover Tiny (6.3 MB), Small (31.1 MB), Medium (138.6 MB), OCRia-nano (12.4 MB)
- Native vs browser comparison: ~3x speedup for native path
- Memory measurements: peak RSS 371-563 MB depending on tier
- Per-slice accuracy analysis across 11 slices, 14 documents

## Acceptance criteria

1. ✅ Native Rust inference pipeline compiles and passes tests
2. ✅ Model acquisition API with checksum verification implemented
3. ✅ Browser integration evaluated (PaddleOCR.js with custom ONNX archives)
4. ✅ Performance benchmarks completed (Tiny, Small, Medium, OCRia-nano)
5. ✅ Architecture decision record created (ADR-0005)

## Risks

- **Model size:** PP-OCRv6 Small models are ~12MB total; may be too large for some use cases
- **ONNX Runtime dependency:** Requires dynamic library loading; adds deployment complexity
- **Browser support:** PaddleOCR.js may not support all custom ONNX exports
- **License compliance:** Models are Apache 2.0; must verify redistribution rights

## Next steps

1. Validate on real-world corpora with licensed test images
2. Decide on production integration vs research-only status
3. Implement production integration into `clearocr-app` service if approved
4. Evaluate model quantization (INT8, FP16) for reduced footprint

## Follow-up plan: PP-OCRv6 Medium INT8 (2026-12-23)

**Baseline verified:** FP32 PP-OCRv6 Small re-validated on the synthetic corpus
(`experiments/paddleocr/native/pipeline.py --tier small`, scored via
`corpus/score.py`): 100% exact-line accuracy and 0.0000 CER/WER across all 11
slices, peak RSS 341.0 MB. Results: `experiments/paddleocr/results/native_small_test.json`
and `native_small_test.scored.json`.

**Plan:** Replace the Small FP32 baseline with **PP-OCRv6 Medium INT8** using
static quantization with calibration data.

**Rationale:**
- Medium has the highest accuracy capacity of the v6 tiers; quantizing the best
  model should offer the best size/accuracy tradeoff.
- Expected footprint: ~35 MB (Medium 138.6 MB × ~0.25) — a marginal increase
  over Small FP32 (31.1 MB) with potentially better real-world accuracy.
- INT8 inference may be faster than the Small FP32 baseline on CPU.

**Prerequisites (blocking):**
1. **Static quantization, not dynamic:** Dynamic INT8 quantization of Small
   failed with Resize shape-mismatch errors (see
   `experiments/paddleocr/docs/QUANTIZATION_EVALUATION.md`). Static quantization
   with representative calibration data is required.
2. **Calibration dataset:** Build a calibration set from the synthetic corpus
   (or an expanded corpus mimicking real-world variation) covering the input
   shape distribution the models see in production.
3. **Shape-compatibility validation:** Verify quantized Medium models handle
   dynamic Resize dimensions before integration.
4. **Accuracy gate:** Quantized Medium must match or beat the Small FP32
   baseline (100% exact-line, 0% CER/WER on synthetic; thresholds for
   real-world corpus to be defined during production validation).

**Acceptance:**
- Quantized Medium models load and infer without shape errors
- Footprint ≤ ~40 MB total (det + rec)
- Accuracy ≥ Small FP32 baseline on the synthetic corpus
- Latency measured against Small FP32 baseline (778 ms native total)

**Status:** Planned; not started. Blocked on calibration dataset and static
quantization tooling.

## Change log

- 2026-12-22: Initial implementation of Phase 1 (native Rust inference) and Phase 3 (model acquisition)
- 2026-12-23: Completed Phase 2 (browser integration) and Phase 4 (benchmarks, ADR-0005)
- 2026-12-23: Comprehensive benchmarking across all tiers (Tiny, Small, Medium, OCRia-nano)
- 2026-12-23: Memory measurements and per-slice accuracy analysis
- 2026-12-23: Research phase complete; ready for production integration decision
- 2026-12-23: FP32 Small baseline re-verified (100% exact-line, 0% CER/WER); Medium INT8 follow-up plan recorded