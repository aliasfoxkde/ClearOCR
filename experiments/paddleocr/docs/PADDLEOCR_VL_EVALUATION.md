# PaddleOCR-VL Evaluation

**Date:** 2026-12-22  
**Status:** Research evaluation; not integrated  
**Scope:** Vision-language model for document parsing and element recognition

## Overview

PaddleOCR-VL is a compact vision-language model (VLM) designed specifically for document parsing. The latest version (PaddleOCR-VL-1.8, released December 2026) uses a two-stage architecture:

1. **PP-DocLayoutV4:** Detects document regions and determines reading order
2. **PaddleOCR-VL-0.9B:** A 0.9 billion parameter VLM that recognizes each region

The model is optimized for document understanding tasks including text recognition, table extraction, formula recognition, and general document element recognition.

## Architecture

### Two-Stage Design
- **Stage 1 (Layout):** PP-DocLayoutV4 detects regions (text, tables, formulas, figures, etc.) and establishes reading order
- **Stage 2 (Recognition):** PaddleOCR-VL-0.9B processes each region with vision-language understanding

### Model Size
- **0.9B parameters:** Compact for a VLM, but still substantial for CPU inference
- **Quantized versions:** Available for reduced memory footprint
- **Comparison:** Much larger than PP-OCRv6 Small (~10M params for det + ~20M params for rec)

## Capabilities

### Document Element Recognition
- Text recognition with context awareness
- Table structure and content extraction
- Formula recognition (LaTeX output)
- Figure and chart understanding
- Seal and stamp recognition

### Multi-Modal Understanding
- Combines visual and language understanding
- Context-aware recognition (uses surrounding text)
- Better handling of complex layouts
- Improved accuracy on challenging documents

### Language Support
- Broad multilingual coverage (expanded in v1.8)
- Handles mixed-language documents
- Better long-tail language support than OCR-only models

## Performance Characteristics

### Accuracy
- **SOTA on document parsing benchmarks:** Outperforms many open-source and closed-source solutions on OmniDocBench
- **Context-aware:** Uses document context to improve recognition
- **Robust:** Handles degraded, photographed, and deformed documents

### Latency
- **Slower than OCR-only:** VLM inference is inherently slower than specialized OCR models
- **Region-based:** Processes document regions separately, which can be parallelized
- **Hardware dependent:** Benefits significantly from GPU acceleration

### Memory
- **0.9B parameters:** Requires ~2-4 GB RAM for inference (depending on quantization)
- **Much larger than OCR models:** PP-OCRv6 Small uses ~30 MB total
- **Not suitable for browser:** Too large for WebAssembly or WebGPU constraints

## Integration Considerations

### Strengths
1. **State-of-the-art accuracy:** Best-in-class document parsing performance
2. **Context-aware:** Uses document structure to improve recognition
3. **Active development:** Regular updates (v1.5, v1.6, v1.8 in past year)
4. **Multimodal:** Handles diverse document types and layouts

### Weaknesses for ClearOCR
1. **Resource intensive:** 0.9B parameters is too large for CPU-first, browser-capable application
2. **Latency:** VLM inference is slower than specialized OCR models
3. **Scope mismatch:** Designed for full document parsing, not focused OCR
4. **No browser support:** Cannot run in WebAssembly or WebGPU constraints
5. **Complexity:** Requires VLM runtime and significant compute resources

### License
- Apache License 2.0 (same as PaddleOCR)
- Models available on Hugging Face

## Comparison with PP-OCRv6

| Aspect | PP-OCRv6 Small | PaddleOCR-VL-1.8 |
|--------|----------------|------------------|
| Parameters | ~30M total | ~900M |
| Memory | ~30 MB | ~2-4 GB |
| Latency (CPU) | ~100-500ms per doc | ~1-5s per doc |
| Browser support | Yes (WASM) | No |
| Accuracy (OCR) | High | Higher (context-aware) |
| Document parsing | No | Yes |
| Use case | Focused OCR | Full document understanding |

## Integration Options

### Option 1: Native integration via ONNX Runtime
- **Pros:** Full control, native performance
- **Cons:** Requires ONNX export (may not be available), significant memory requirements, not suitable for browser

### Option 2: Python subprocess
- **Pros:** Uses official implementation, maintains accuracy
- **Cons:** Requires Python runtime, violates "no vendored Python stack" constraint

### Option 3: External service (MCP or API)
- **Pros:** Optional enhancement, keeps core lightweight
- **Cons:** Adds deployment complexity, requires network or local service

### Option 4: Defer to future work
- **Pros:** Keeps ClearOCR focused on core OCR mission
- **Cons:** Limits document understanding capabilities

## Recommendation

**Defer PaddleOCR-VL integration.** Rationale:

1. **Resource constraints:** ClearOCR targets CPU-first, browser-capable applications. PaddleOCR-VL's 0.9B parameters and 2-4 GB memory requirements are incompatible with these constraints.

2. **Scope alignment:** ClearOCR's mission is deterministic-first OCR, not full document parsing. PaddleOCR-VL addresses a broader problem (document understanding) that extends beyond OCR.

3. **Latency:** VLM inference is inherently slower than specialized OCR models. For interactive applications, this latency may be unacceptable.

4. **Alternative path:** PP-OCRv6 Small provides excellent OCR accuracy with a much smaller footprint. For document parsing needs, consider:
   - PP-StructureV3 via external service (if document parsing becomes a priority)
   - Specialized table/formula recognition models (if specific elements are needed)
   - User-provided document structure (if users can supply layout information)

5. **Future option:** If PaddleOCR-VL becomes essential:
   - Expose via an optional MCP tool or external service
   - Build a separate "ClearOCR Document" product with higher resource requirements
   - Wait for smaller, more efficient VLM variants

## Benchmarks

PaddleOCR-VL benchmarks are not included in this evaluation because:
- ClearOCR does not currently require full document parsing capabilities
- Resource requirements are incompatible with ClearOCR's constraints
- Focus is on OCR accuracy and performance, not document structure

If PaddleOCR-VL integration is pursued in the future, benchmarks should measure:
- Document parsing accuracy (element-level F1, structure accuracy)
- End-to-end latency for typical documents
- Memory usage and peak consumption
- Accuracy by document type (text-heavy, table-heavy, formula-heavy)
- Comparison with PP-StructureV3 and other document parsing solutions

## References

- [PaddleOCR-VL-1.8 Introduction](http://www.paddleocr.ai/latest/en/version3.x/algorithm/PaddleOCR-VL/PaddleOCR-VL-1.8.html)
- [PaddleOCR-VL-1.8 Hugging Face](https://huggingface.co/PaddlePaddle/PaddleOCR-VL-1.8)
- [PaddleOCR-VL Technical Report](https://arxiv.org/html/2612.04209)
- [PaddleOCR-VL Usage Tutorial](https://www.paddleocr.ai/latest/en/version3.x/pipeline_usage/PaddleOCR-VL.html)
- [PaddleOCR-VL-1.8 Release Blog](https://huggingface.co/blog/PaddlePaddle/paddleocr-vl-18-higher-accuracy-faster-inference-b)