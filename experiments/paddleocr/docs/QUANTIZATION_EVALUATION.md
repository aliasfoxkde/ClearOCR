# INT8 Quantization Evaluation — PP-OCRv6 Small

**Date:** 2026-12-23  
**Status:** Evaluated with limitations

## Summary

Dynamic INT8 quantization of PP-OCRv6 Small models achieves **73.7% footprint reduction** (31.0 MB → 8.2 MB), but the quantized detection model has shape compatibility issues that prevent immediate production use.

## Results

### Footprint Reduction

| Model | Original | Quantized | Reduction |
|-------|----------|-----------|-----------|
| Detection | 9.9 MB | 2.6 MB | 73.2% |
| Recognition | 21.2 MB | 5.5 MB | 73.9% |
| **Total** | **31.0 MB** | **8.2 MB** | **73.7%** |

### Compatibility Issues

The quantized detection model fails with shape mismatch errors:

```
Shape mismatch attempting to re-use buffer. 
{1,96,44,107} != {1,96,44,108}
```

**Root cause:** Dynamic quantization does not properly handle the Resize operation's dynamic shape dimensions in the detection model. The quantized model expects fixed shapes but receives dynamic shapes during inference.

**Affected operations:** Resize nodes with dynamic input dimensions

## Limitations

1. **Dynamic quantization limitations:** Simple dynamic quantization (weight-only INT8) does not preserve dynamic shape compatibility for all operations
2. **Static quantization required:** Production use would require static quantization with calibration data to properly handle dynamic shapes
3. **Accuracy not validated:** Due to compatibility issues, accuracy impact could not be measured with the current approach

## Recommendations

### For Production Integration

1. **Use static quantization:** Implement static quantization with representative calibration data from the target corpus
2. **Validate shape handling:** Ensure quantized models preserve dynamic shape compatibility for Resize and similar operations
3. **Measure accuracy impact:** Run full OCR pipeline benchmarks on quantized models to validate accuracy preservation
4. **Test on target hardware:** Verify quantized models work correctly on deployment targets (CPU, mobile, browser)

### Alternative Approaches

1. **FP16 quantization:** Half-precision floating point may provide ~50% reduction with better compatibility
2. **Model pruning:** Structured pruning may reduce size while preserving accuracy
3. **Knowledge distillation:** Train smaller models to match PP-OCRv6 Small accuracy

## Conclusion

Dynamic INT8 quantization shows promise for footprint reduction (73.7%) but requires additional engineering work for production use. The quantized models are not immediately deployable due to shape compatibility issues.

**Status:** Research phase complete. Quantization evaluation documented for future optimization work. Production integration should proceed with original FP32 models until quantization is properly validated.

## References

- Quantization script: `experiments/paddleocr/quantize_int8.py`
- Benchmark script: `experiments/paddleocr/benchmark_quantized.py`
- Results: `experiments/paddleocr/results/quantization_int8.json`
- ONNX Runtime quantization docs: https://onnxruntime.ai/docs/performance/model-optimizations/quantization.html