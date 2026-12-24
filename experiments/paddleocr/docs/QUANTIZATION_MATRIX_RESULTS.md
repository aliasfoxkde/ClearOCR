# Quantization Matrix Results — PP-OCRv6 Small

**Date:** 2026-12-23  
**Status:** Complete  
**Environment:** ONNX Runtime 1.32.0, CPU Execution Provider, Python 3.13

## Summary

Tested six quantization schemes through the full OCR pipeline (detection + recognition + CTC decoding) on the synthetic corpus (14 images, 11 slices).

| Scheme | Size (MB) | Reduction | Exact-line | CER | WER | Latency (ms) | Peak RSS (MB) | Verdict |
|--------|-----------|-----------|------------|-----|-----|--------------|---------------|---------|
| **FP32** | 31.0 | — | 1.000 | 0.0000 | 0.0000 | 478 | 325 | Baseline |
| **FP16** | 15.6 | 50% | 1.000 | 0.0000 | 0.0000 | 575 | 386 | **✅ Recommended** |
| INT8 dynamic | 8.2 | 74% | ~0.96 | ~0.008 | ~0.06 | 800 | 386 | ⚠️ Degraded |
| INT8 static | 8.3 | 73% | ~0.60 | ~0.023 | ~0.10 | 1019 | 1233 | ❌ Poor |
| INT4 static | 4.8 | 85% | 0.000 | — | — | 1222 | 1233 | ❌ Broken |
| FP8 static | — | — | — | — | — | — | — | ❌ ORT bug |

## Detailed Results

### FP32 (Baseline)
- **Size:** 31.0 MB (det 9.9 + rec 21.2)
- **Accuracy:** 100% exact-line, 0% CER/WER across all 11 slices
- **Latency:** det 112ms, rec 367ms (avg per image)
- **Memory:** 325 MB peak RSS

### FP16 ✅ Recommended
- **Size:** 15.6 MB (det 5.0 + rec 10.6) — **50% reduction**
- **Accuracy:** 100% exact-line, 0% CER/WER — **identical to FP32**
- **Latency:** det 110ms, rec 465ms — minimal impact (~20% slower rec)
- **Memory:** 386 MB peak RSS
- **Conversion:** `onnxruntime.transformers.float16.convert_float_to_float16(keep_io_types=True)`
- **Verdict:** Best size/accuracy tradeoff. Zero accuracy loss, half the footprint.

### INT8 Dynamic
- **Size:** 8.2 MB (det 2.6 + rec 5.5) — 74% reduction
- **Accuracy:** ~96% exact-line average; some slices degraded:
  - degraded_noise: 83.3% exact, 0.4% CER, 22.5% WER
  - receipt: 92.3% exact, 1.2% CER, 15% WER
  - table: 88.9% exact, 2.4% CER, 10% WER
  - printed_latin: 95.8% exact, 0.1% CER, 2.6% WER
- **Latency:** det 205ms, rec 594ms — ~2x slower than FP32
- **Memory:** 386 MB peak RSS
- **Conversion:** `quantize_dynamic(weight_type=QuantType.QUInt8)`
- **Verdict:** Significant accuracy degradation on complex slices. Not recommended.

### INT8 Static
- **Size:** 8.3 MB (det 2.7 + rec 5.6) — 73% reduction
- **Accuracy:** ~60% exact-line average; severe degradation:
  - degraded_noise: 16.7% exact, 4.4% CER, 26.5% WER
  - japanese: 33.3% exact, 5.5% CER
  - Most slices: 50-67% exact
- **Latency:** det 181ms, rec 838ms — much slower
- **Memory:** 1233 MB peak RSS — 4x baseline
- **Conversion:** `quantize_static(calibrate_method=MinMax, per_channel=False)`
- **Note:** `per_channel=True` causes DequantizeLinear axis attribute errors in ORT 1.32
- **Verdict:** Unacceptable accuracy loss and memory overhead. Not viable.

### INT4 Static
- **Size:** 4.8 MB (det 1.6 + rec 3.1) — 85% reduction
- **Accuracy:** **0% recall** — detection model produces zero text regions
- **Latency:** det 220ms, rec 1002ms — slowest
- **Memory:** 1233 MB peak RSS
- **Conversion:** `quantize_static(weight_type=QuantType.QUInt4, per_channel=True)`
- **Verdict:** Completely breaks detection. 4-bit quantization destroys the DB detection head. Not viable.

### FP8 Static
- **Status:** Conversion fails
- **Error:** `AttributeError: Attributes 'avg' and/or 'std' missing` during Distribution calibration
- **Root cause:** ORT 1.32 bug in FP8 Distribution calibration for rec models
- **Note:** FP8 det model converts successfully with uniform-shape calibration, but rec fails
- **Workaround attempted:** Uniform-shape calibration (required for Distribution method) — det works, rec still fails
- **Verdict:** Blocked by ORT bug. Not viable in current environment.

## Analysis: User-Requested Schemes

The user asked about "Q4F16" and "Q4F8" (4-bit weights with FP16/FP8 activations). These mixed-precision schemes are **not supported** in ONNX Runtime 1.32 for CNN models:

- **Q4F16 (W4A16):** ORT does not support 4-bit weights with FP16 activations. The closest equivalent is INT4 static (4-bit weights, INT8 activations), which destroys accuracy.
- **Q4F8 (W4A8):** ORT does not support 4-bit weights with FP8 activations. FP8 conversion itself fails due to an ORT bug.
- **ORT quantization model:** ORT uses QDQ (QuantizeLinear/DequantizeLinear) format where weights and activations are quantized to the same or compatible types. Mixed 4-bit/FP16 or 4-bit/FP8 is not available.

These schemes are common in LLM quantization (GPTQ, AWQ, GGUF) but ORT's CNN quantization tooling does not expose them.

## Why Quantized Models Are Slower

Counterintuitively, all quantized schemes are **slower** than FP32 on this CPU:

1. **QDQ overhead:** Static quantization inserts QuantizeLinear/DequantizeLinear nodes around every op, adding compute
2. **No optimized INT8/INT4 kernels:** ORT's CPU EP may lack fused INT8 kernels for Conv/Resize ops in these models
3. **FP16 upcast:** ORT CPU EP upcasts FP16 to FP32 for ops without native FP16 support, adding conversion overhead
4. **Memory pressure:** INT8/INT4 static quantization shows 4x RSS increase, suggesting inefficient memory layout

FP16 is the exception: it's only ~20% slower than FP32 because most ops natively support FP16 or the upcast cost is low.

## Recommendations

### Immediate: Use FP16
- **50% size reduction** (31.0 → 15.6 MB) with **zero accuracy loss**
- Minimal latency impact (~20% slower rec)
- Well-supported by ORT CPU EP
- Conversion is straightforward and reproducible

### Short-term: Investigate INT8 dynamic improvements
- Current INT8 dynamic shows ~96% exact-line — close but not perfect
- Possible improvements:
  - More diverse calibration data (if using static)
  - Op-type filtering: exclude sensitive ops (Resize, DB head) from quantization
  - Quantization-aware fine-tuning (requires PaddleOCR training pipeline)

### Long-term: Monitor ORT updates
- FP8 support is blocked by an ORT 1.32 bug — may be fixed in future releases
- INT4/FP8 mixed-precision schemes may become available
- ORT CPU EP kernel optimization for INT8 may improve latency

### Not recommended
- INT8 static: severe accuracy loss, high memory overhead
- INT4 static: completely breaks detection
- FP8 static: blocked by ORT bug

## Reproduction

```bash
cd experiments/paddleocr

# Run full quantization matrix
.venv/bin/python quant_matrix.py --tier small

# Score individual schemes
.venv/bin/python corpus/score.py --pred results/quant_small_fp16.json --corpus corpus

# Probe individual schemes
.venv/bin/python quant_probe.py
```

## Files

- Matrix script: `experiments/paddleocr/quant_matrix.py`
- Probe script: `experiments/paddleocr/quant_probe.py`
- Results: `experiments/paddleocr/results/quant_matrix_small.json`
- Per-scheme results: `experiments/paddleocr/results/quant_small_{scheme}.json`
- Scored results: `experiments/paddleocr/results/quant_small_{scheme}.scored.json`
- Quantized models: `experiments/paddleocr/results/quant_models/` (not committed)

## References

- ONNX Runtime quantization: https://onnxruntime.ai/docs/performance/model-optimizations/quantization.html
- FP16 conversion: `onnxruntime.transformers.float16.convert_float_to_float16`
- PP-OCRv6 models: https://huggingface.co/PaddlePaddle