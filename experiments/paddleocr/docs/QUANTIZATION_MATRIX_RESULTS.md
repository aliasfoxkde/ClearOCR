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

## Cross-Tier FP16: Tiny / Small / Medium (2026-12-24, post-NAS-reconnect validation)

All tiers converted to FP16 and run through the full pipeline on the current
corpus. FP32 baselines re-measured on the same corpus for apples-to-apples
comparison. Model checksums verified against `manifest/hf-artifacts.json`
(30/30 files OK) before running.

### Measured sizes

| Tier | FP32 (det + rec) | FP16 (det + rec) | Reduction |
|------|------------------|------------------|-----------|
| Tiny | 6.2 MB (1.8 + 4.5) | **3.2 MB** (0.9 + 2.3) | 48% |
| Small | 31.0 MB (9.9 + 21.2) | **15.6 MB** (5.0 + 10.6) | 50% |
| Medium | 138.6 MB (62.0 + 76.6) | **69.4 MB** (31.1 + 38.3) | 50% |

### Accuracy: FP16 is lossless at every tier

FP32 and FP16 produce **identical** scores per tier on this corpus
(exact-line, CER, WER all equal). The tier-specific weaknesses below are
model-inherent, not quantization artifacts:

| Tier | Aggregate behavior | Notable slice results |
|------|--------------------|-----------------------|
| Tiny | Degraded on japanese + receipt | japanese: 33.3% exact, CER 0.291; receipt: 69.2% exact, CER 0.093, WER 0.200 |
| Small | Perfect everywhere | 100% exact-line, 0% CER/WER on all 11 slices |
| Medium | Better detection on degraded slices; worse on receipt/table | receipt: 75.0% exact, CER 0.078, recall 0.857; table recall 0.833 |

### Medium is not a free accuracy upgrade over Small

On this corpus Medium FP32/FP16 **loses** to Small on two slices:

- receipt: Medium 75.0% exact / CER 0.078 / recall 0.857 vs Small 100% / 0.000 / 0.929
- table recall: Medium 0.833 vs Small 0.889

Medium **wins** detection quality (IoU) on degraded and dense slices:

- degraded_blur IoU: 0.781 vs 0.660
- degraded_low_contrast IoU: 0.804 vs 0.688
- degraded_noise IoU: 0.822 vs 0.812
- degraded_rotate IoU: 0.794 vs 0.725
- small_text IoU: 0.844 vs 0.777

So Medium trades receipt/table line handling for better localization under
degradation. The earlier "Medium INT8 for better real-world accuracy" plan
should be revisited against this evidence: Medium's advantage is slice-dependent.

### Latency caveat

Latency varies run-to-run with machine load (±30-50% observed across reruns;
the host was under concurrent load during validation). Size and accuracy are
the stable metrics. Indicative FP16 per-image averages from the validation
runs: Tiny 143/359 ms, Small 103/504 ms, Medium 490/2201 ms (det/rec).
FP16 conversion showed ~2x latency overhead on Medium vs its FP32 run in the
same session, but this is within the observed run-to-run variance and was not
isolated with controlled repeated timing.

### Reproduction

```bash
.venv/bin/python quant_matrix.py --tier tiny   --schemes fp32,fp16
.venv/bin/python quant_matrix.py --tier small  --schemes fp32,fp16
.venv/bin/python quant_matrix.py --tier medium --schemes fp32,fp16
.venv/bin/python corpus/score.py --pred results/quant_<tier>_<scheme>.json --corpus corpus
```

## Medium INT8 Evaluation (2027-01-02)

The ADR-0005 follow-up plan ("replace the Small FP32 baseline with PP-OCRv6
Medium INT8 static quantization") was measured on 2027-01-02 with the full
pipeline (det + rec + CTC) on the 14-image synthetic corpus, scored with
`corpus/score.py` (split-aware scorer: development / held-out / validation).
Both INT8 schemes converted and ran without errors — the first working Medium
INT8 artifacts.

### Measured results

| Scheme | Size (MB) | Reduction | Exact-line (dev/holdout/val) | CER (dev/holdout/val) | det ms | rec ms | Peak RSS (MB) | Verdict |
|--------|-----------|-----------|------------------------------|------------------------|--------|--------|---------------|---------|
| Medium FP32 (ref) | 138.6 | — | 1.000 / 0.917 / 1.000 | 0.000 / 0.026 / 0.000 | 241 | 1028 | 581 | Baseline |
| Medium INT8 static | 35.3 | 75% | 0.000 / 0.205 / 0.289 | 0.315 / 0.297 / 0.223 | 1469 | 7471 | 2239 | ❌ Broken |
| Medium INT8 dynamic | 35.3 | 75% | 0.667 / 0.838 / 0.867 | 0.013 / 0.022 / 0.005 | 1466 | 4036 | 2239 | ⚠️ Degraded |
| Small FP32 (ref) | 31.0 | — | 1.000 / 1.000 / 1.000 | 0.000 / 0.000 / 0.000 | 134 | 377 | — | Production reference |
| Small INT8 dynamic (ref) | 8.2 | 74% | 0.958 / 0.974 / 0.963 | 0.001 / 0.004 / 0.008 | 252 | 541 | — | Degraded |

### Findings

1. **Medium INT8 static is broken.** Exact-line collapses to 0.000–0.289 with
   CER ~0.30 — worse than the Small INT8 static result (~60% exact). The
   MinMax-calibrated static scheme destroys the Medium recognizer the same
   way it destroyed the Small one, and the larger model does not recover.
2. **Medium INT8 dynamic is degraded, not viable.** Exact-line 0.667–0.867
   versus 1.000 for Small FP32. Notably it is *worse* than Small INT8
   dynamic (0.958–0.974): the larger recognizer degrades more under dynamic
   INT8, consistent with the space-character dropout failure mode recorded
   for Small.
3. **Latency is 4–7x worse than FP32** (det ~1466 ms vs 241 ms; rec
   4036–7471 ms vs 1028 ms) — the same QDQ-overhead pattern measured on
   Small. No CPU speedup hypothesis for quantized Medium holds.
4. **Memory is 4x baseline** (2239 MB vs 581 MB peak RSS), matching the
   Small INT8 static overhead.
5. **Size (35.3 MB) is not a win:** Small FP16 is 15.6 MB and lossless;
   Small FP32 is 31.0 MB and perfect on this corpus.

### Decision

**Medium INT8 is closed as evaluated-and-rejected.** It fails the ADR-0005
accuracy gate on every split, the latency gate, and the memory gate; its only
passing metric (size) is dominated by Small FP16. The follow-up plan to
replace the Small FP32 baseline with Medium INT8 is superseded: **Small
FP16 (15.6 MB, lossless) remains the production target**, with Small FP32 as
the fallback reference. No further Medium quantization work is planned;
revisit only if a real-world licensed corpus shows a Medium-specific accuracy
advantage that survives quantization.

### Reproduction

```bash
.venv/bin/python quant_matrix.py --tier medium --schemes int8_static,int8_dynamic
.venv/bin/python corpus/score.py --corpus corpus --pred results/quant_medium_int8_static.json \
  --out results/quant_medium_int8_static.scored.json
.venv/bin/python corpus/score.py --corpus corpus --pred results/quant_medium_int8_dynamic.json \
  --out results/quant_medium_int8_dynamic.scored.json
```

Results: `experiments/paddleocr/results/quant_matrix_medium.json`,
`quant_medium_int8_{static,dynamic}.json` (+ `.scored.json`).
Environment: ONNX Runtime 1.32.0 (venv), CPU EP, Python 3.13.

## Hybrid Combinations: Mixed det/rec Schemes (2026-12-24)

Question: can recognition size be reduced below FP16 (10.6 MB)? Tested mixed
det/rec scheme combinations (`hybrid_matrix.py`), scored with `corpus/score.py`.

| Combo | Size | Exact | CER | WER | det_ms | rec_ms | Verdict |
|-------|------|-------|-----|-----|--------|--------|---------|
| fp16 + fp16 | 15.6 MB | 1.000 | 0.0000 | 0.0000 | 156 | 696 | Baseline |
| **int8_dyn det + fp16 rec** | **13.3 MB** | **1.000** | **0.0000** | **0.0000** | 281 | 657 | **✅ Zero-loss option** |
| fp16 det + int8_dyn rec | 10.5 MB | 0.964 | 0.0070 | 0.0551 | 126 | 741 | ⚠️ Space dropout |
| fp16 det + int8_static rec | 10.5 MB | 0.637 | 0.0212 | 0.0983 | 128 | 1188 | ❌ Poor |
| int8_dyn + int8_dyn | 8.2 MB | 0.963 | 0.0069 | 0.0675 | 226 | 720 | ⚠️ Space dropout |

### Key findings

1. **Detection tolerates INT8 dynamic perfectly; recognition does not.**
   `int8_dyn det + fp16 rec` = 13.3 MB (-15%) with **zero accuracy loss**.
   The reverse (`fp16 det + int8_dyn rec`) loses 3.6% exact-line.

2. **The rec INT8 dynamic degradation is specifically space-character dropout.**
   On noisy/complex images the quantized rec model drops spaces between words:
   - GT: `Invoice number 2026-1148 total due 1,204.50 EUR`
   - PRED: `Invoice number 2026-1148 total due1,204.50 EUR`
   All characters are correct (CER 0.0000 on whitespace-stripped text); only
   word boundaries are lost. This inflates WER (5.5% aggregate, 24.5% on
   degraded_noise) while exact-line (whitespace-stripped) stays high.

3. **INT8 static rec is bad regardless of det scheme** (63.7% exact with FP16 det).

4. **Latency:** INT8 dynamic det is ~1.8x slower than FP16 det (281 vs 156 ms
   in-run); INT8 dynamic rec is comparable to FP16 rec (~740 vs ~700 ms).

### Recommendation refinement

- **Zero-loss size reduction:** `int8_dyn det + fp16 rec` (13.3 MB) if the
  ~1.8x det latency cost is acceptable.
- **Smallest viable:** `fp16 det + int8_dyn rec` (10.5 MB, -33%) if space
  dropout on noisy inputs is acceptable for the target use case. Character
  content is preserved; only word segmentation degrades.
- **Default:** `fp16 + fp16` (15.6 MB) remains the recommended baseline.

Reproduce: `.venv/bin/python hybrid_matrix.py --tier small` then
`.venv/bin/python corpus/score.py --pred results/hybrid_<combo>.json --corpus corpus`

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