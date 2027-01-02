# ADR: PaddleOCR Integration Strategy

**Status:** Proposed  
**Date:** 2026-12-22  
**Deciders:** ClearOCR maintainers  
**Consulted:** PaddleOCR ecosystem research

## Context

ClearOCR is a deterministic-first OCR application with the following constraints:

1. **Deterministic-first:** Classical OCR (OpenCV-based) is the primary path; neural inference is optional
2. **CPU-first:** Target CPU inference without GPU requirements
3. **Browser-capable:** Support WebAssembly and WebGPU execution in browsers
4. **Local-only:** No mandatory cloud processing or hidden uploads
5. **Explicit model acquisition:** Models must be explicitly downloaded, checksummed, and separately licensed
6. **Rust shared-service architecture:** Core logic in Rust, adapters for CLI/HTTP/MCP/browser

The PaddleOCR ecosystem offers:
- **PP-OCRv6:** Text detection and recognition models (Tiny, Small, Medium tiers)
- **PP-StructureV3:** Document parsing pipeline (layout, tables, formulas)
- **PaddleOCR-VL:** Vision-language model for document understanding
- **PaddleOCR.js:** Official JavaScript SDK for browser deployment

## Decision

**Integrate PP-OCRv6 Small as an optional neural OCR backend, with native Rust ONNX Runtime as the primary path and PaddleOCR.js as a browser fallback.**

### Rationale

1. **PP-OCRv6 Small meets ClearOCR constraints:**
   - Small footprint (~30 MB total for det + rec)
   - CPU-friendly latency (~100-500ms per document)
   - Browser-compatible via WebAssembly
   - High accuracy on clean printed text (the primary use case)
   - Apache 2.0 license (compatible with ClearOCR)

2. **Native Rust ONNX Runtime is preferred:**
   - Better performance than browser WASM (2-3x faster)
   - Lower memory overhead
   - Direct integration with Rust shared-service architecture
   - No browser dependency for server-side use

3. **PaddleOCR.js as browser fallback:**
   - Official SDK maintained by PaddleOCR team
   - Supports WebAssembly and WebGPU execution
   - Handles model loading, preprocessing, and postprocessing
   - Enables browser-based OCR without native dependencies

4. **Defer PP-StructureV3 and PaddleOCR-VL:**
   - Out of scope for ClearOCR's focused OCR mission
   - Resource requirements incompatible with constraints (especially PaddleOCR-VL)
   - Can be integrated later via external service if document parsing becomes a priority

### Alternatives Considered

#### Alternative 1: Integrate PP-OCRv6 Medium
- **Pros:** Higher accuracy, better handling of degraded documents
- **Cons:** Larger footprint (~100 MB), slower inference, may exceed browser memory limits
- **Decision:** Defer; Small provides sufficient accuracy for the primary use case

#### Alternative 2: Use PaddleOCR.js exclusively (no native Rust path)
- **Pros:** Simpler architecture, single codebase
- **Cons:** Slower performance, higher memory usage, browser dependency for all use cases
- **Decision:** Reject; native Rust path is essential for server-side performance

#### Alternative 3: Port PaddleOCR models to Rust manually
- **Pros:** Full control, potential performance optimizations
- **Cons:** Significant engineering effort, maintenance burden, risk of divergence from upstream
- **Decision:** Reject; ONNX Runtime provides sufficient performance without porting

#### Alternative 4: Integrate PP-StructureV3 for document parsing
- **Pros:** Full document understanding capabilities
- **Cons:** Complex, resource-intensive, out of scope for ClearOCR's OCR mission
- **Decision:** Defer; can be integrated via external service if needed

#### Alternative 5: Integrate PaddleOCR-VL for multimodal document parsing
- **Pros:** State-of-the-art accuracy, context-aware recognition
- **Cons:** 0.9B parameters (2-4 GB memory), incompatible with CPU-first and browser constraints
- **Decision:** Reject; resource requirements are incompatible with ClearOCR's constraints

## Implementation Plan

### Phase 1: Native Rust ONNX Runtime Integration
1. Add ONNX Runtime dependency to Rust workspace
2. Implement model loading with checksum verification
3. Implement preprocessing (resize, normalize, CHW conversion)
4. Implement detection postprocessing (probability map, contour extraction, polygon fitting)
5. Implement recognition preprocessing (crop, resize, normalize)
6. Implement CTC decoding with language dictionary
7. Add regression tests with synthetic corpus
8. Benchmark against OCRia-nano baseline

### Phase 2: PaddleOCR.js Browser Integration
1. Add PaddleOCR.js dependency to web adapter
2. Implement model asset serving (explicit download, checksum verification)
3. Implement WebAssembly and WebGPU execution paths
4. Add worker support for background processing
5. Implement caching for model assets
6. Add browser-specific regression tests
7. Benchmark against native Rust path

### Phase 3: Model Acquisition and Management
1. Implement explicit model download workflow
2. Add checksum verification for downloaded models
3. Document license requirements for each model tier
4. Implement model version pinning
5. Add support for custom model paths (user-provided models)
6. Implement offline operation (cached models)

### Phase 4: Documentation and Benchmarks
1. Document integration architecture
2. Document model acquisition workflow
3. Document license requirements
4. Publish benchmark results (accuracy, latency, memory)
5. Document browser deployment considerations
6. Document offline operation

## Consequences

### Positive
1. **Enhanced OCR accuracy:** PP-OCRv6 Small provides high accuracy for clean printed text
2. **Optional neural path:** Users can choose between deterministic classical OCR and neural inference
3. **Browser support:** WebAssembly and WebGPU enable browser-based OCR
4. **Local-only:** All inference runs locally; no cloud dependency
5. **Explicit model acquisition:** Users control model downloads and licensing

### Negative
1. **Increased complexity:** Two inference paths (native Rust + browser WASM) to maintain
2. **Model distribution:** Requires explicit model download workflow and checksum verification
3. **License management:** Must track and document licenses for each model tier
4. **Memory overhead:** Neural models require more memory than classical OCR
5. **Latency variance:** Neural inference is slower than classical OCR (but acceptable for the use case)

### Risks
1. **Model availability:** Hugging Face models may change or become unavailable
   - **Mitigation:** Pin specific model revisions, cache downloaded models, document fallback options
2. **License changes:** Upstream license changes could affect integration
   - **Mitigation:** Track license changes, document current license status, maintain compatibility with Apache 2.0
3. **Performance regression:** Future updates may degrade performance
   - **Mitigation:** Benchmark regularly, pin model versions, test updates before adoption
4. **Browser compatibility:** WebAssembly/WebGPU support varies across browsers
   - **Mitigation:** Test on target browsers, provide fallback paths, document compatibility matrix

## Validation

### Accuracy
- **Corpus:** Synthetic corpus with 11 slices (printed_latin, small_text, chinese, japanese, receipt, table, screenshot, degraded_blur, degraded_noise, degraded_low_contrast, degraded_rotate)
- **Metrics:** Detection recall, mean IoU, exact-line accuracy, CER, WER
- **Baseline:** OCRia-nano (current ClearOCR neural path)
- **Target:** PP-OCRv6 Small should match or exceed OCRia-nano accuracy

### Performance
- **Latency:** Measure detection and recognition time per document
- **Memory:** Measure peak memory usage during inference
- **Throughput:** Measure documents per second for batch processing
- **Browser:** Measure WebAssembly and WebGPU performance separately

### Compatibility
- **Browsers:** Test on Chrome, Firefox, Safari, Edge (latest versions)
- **Platforms:** Test on Linux, macOS, Windows
- **Runtimes:** Test with ONNX Runtime versions 1.16+

## References

- [PP-OCRv6 Model Evaluation](../../../docs/knowledge/PP_OCRV6.md)
- [PaddleOCR Ecosystem](../../../docs/knowledge/PADDLEOCR_ECOSYSTEM.md)
- [Hugging Face PP-OCRv6 Models](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx)
- [PaddleOCR.js SDK](https://www.npmjs.com/package/@paddleocr/paddleocr-js)
- [ONNX Runtime](https://onnxruntime.ai/)
- [ClearOCR Architecture](../../../docs/ARCHITECTURE.md)
- [ClearOCR ADR-0001: Deterministic-First](../../../docs/decisions/ADR-0001-deterministic-first.md)