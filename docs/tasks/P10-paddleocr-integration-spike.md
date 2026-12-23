# P10 — PaddleOCR integration feasibility

**Status:** In progress  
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

### Phase 2: PaddleOCR.js browser integration

- [ ] Prototype PaddleOCR.js in browser environment
- [ ] Evaluate built-in Small preset vs custom Hugging Face ONNX archives
- [ ] Test WebGPU/WASM fallback paths
- [ ] Measure bundle size, latency, memory usage
- [ ] Validate offline operation and caching strategies

**Status:** Not started. Requires browser environment setup and model archives.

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

### Phase 4: Documentation and benchmarks

- [x] Update handoff document with implementation status
- [ ] Create ADR for PaddleOCR integration decision
- [ ] Document model acquisition workflow
- [ ] Benchmark Tiny vs Small vs Medium models
- [ ] Compare native Rust vs browser performance
- [ ] Update roadmap and task status

**Status:** Partially complete. Handoff updated; ADR and benchmarks pending.

## Acceptance criteria

1. ✅ Native Rust inference pipeline compiles and passes tests
2. ✅ Model acquisition API with checksum verification implemented
3. ⏳ Browser integration evaluated (Phase 2 pending)
4. ⏳ Performance benchmarks completed (Phase 4 pending)
5. ⏳ Architecture decision record created (Phase 4 pending)

## Risks

- **Model size:** PP-OCRv6 Small models are ~12MB total; may be too large for some use cases
- **ONNX Runtime dependency:** Requires dynamic library loading; adds deployment complexity
- **Browser support:** PaddleOCR.js may not support all custom ONNX exports
- **License compliance:** Models are Apache 2.0; must verify redistribution rights

## Next steps

1. Complete Phase 2: Browser integration evaluation
2. Complete Phase 4: Benchmarks and ADR
3. Validate on real-world corpora with licensed test images
4. Decide on production integration vs research-only status

## Change log

- 2026-12-22: Initial implementation of Phase 1 (native Rust inference) and Phase 3 (model acquisition)