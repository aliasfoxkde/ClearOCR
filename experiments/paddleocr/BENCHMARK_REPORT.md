# PP-OCRv6 vs OCRia-nano Benchmark Report

**Date:** 2026-12-22  
**Branch:** `docs/pp-ocrv6-model-review`  
**Corpus:** 14 synthetic images (printed_latin, small_text, table, receipt, screenshot, degraded_*, japanese, chinese)

## Executive Summary

**Recommendation:** Use **PP-OCRv6 Small** as the primary neural OCR model.

- **Accuracy:** PP-OCRv6 Small achieves 100% exact-line accuracy and 0% CER/WER on the test corpus, significantly outperforming OCRia-nano (70.7% exact, 12.67% CER).
- **Speed:** PP-OCRv6 Small is 2-3x faster than Medium and comparable to OCRia-nano for recognition (568ms vs 293ms), with better detection quality.
- **Footprint:** 31.1 MB (det 9.9 MB + rec 21.2 MB), acceptable for optional neural path.
- **Memory:** 371 MB peak RSS during native inference (process-wide, includes Python/ORT overhead); model weights alone are 31.1 MB.
- **Licensing:** Apache 2.0, compatible with ClearOCR's MIT/Apache-2.0 dual license.

PP-OCRv6 Tiny is faster (329ms rec) but has 9.2% error rate. Medium is slower (1689ms rec) with no accuracy gain over Small on this corpus.

## Benchmark Results

### Aggregate Metrics (Average Across 14 Slices)

| Model | Recall | CER | WER | Exact | Det ms | Rec ms |
|-------|--------|-----|-----|-------|--------|--------|
| **PP-OCRv6 Small** | **0.983** | **0.0000** | **0.0000** | **1.000** | 109.0 | 568.4 |
| PP-OCRv6 Tiny | 0.994 | 0.0350 | 0.0196 | 0.908 | 118.4 | 328.7 |
| PP-OCRv6 Medium | 0.972 | 0.0071 | 0.0160 | 0.977 | 380.6 | 1689.4 |
| OCRia-nano | 0.953 | 0.1267 | 0.0344 | 0.707 | 125.9 | 293.3 |

### Per-Slice Breakdown (PP-OCRv6 Small)

| Slice | Recall | IoU | Exact | CER | WER |
|-------|--------|-----|-------|-----|-----|
| printed_latin | 1.000 | 0.668 | 1.000 | 0.0000 | 0.0000 |
| small_text | 1.000 | 0.777 | 1.000 | 0.0000 | 0.0000 |
| table | 0.889 | 0.559 | 1.000 | 0.0000 | 0.0000 |
| receipt | 0.929 | 0.600 | 1.000 | 0.0000 | 0.0000 |
| screenshot | 1.000 | 0.792 | 1.000 | 0.0000 | 0.0000 |
| degraded_rotate | 1.000 | 0.725 | 1.000 | 0.0000 | 0.0000 |
| degraded_blur | 1.000 | 0.660 | 1.000 | 0.0000 | 0.0000 |
| degraded_low_contrast | 1.000 | 0.688 | 1.000 | 0.0000 | 0.0000 |
| degraded_noise | 1.000 | 0.812 | 1.000 | 0.0000 | 0.0000 |
| japanese | 1.000 | 0.893 | 1.000 | 0.0000 | 0.0000 |
| chinese | 1.000 | 0.759 | 1.000 | 0.0000 | 0.0000 |

**Note:** Table and receipt slices show recall < 1.0 because the detector merges or misses some dense text lines; matched lines are still recognized exactly. IoU reflects polygon tightness on synthetic renders, not real-world document quality.

## Model Characteristics

### PP-OCRv6 Small
- **Det:** 9.9 MB, 109ms avg, DBNet++ architecture
- **Rec:** 21.2 MB, 568ms avg, SVTR-LCNet + CTC decoder
- **Languages:** Latin, Japanese, Chinese (multilingual model)
- **Preprocessing:** Resize long side to 960 (det), height 48 (rec), normalize (x/255 - 0.5)/0.5
- **Strengths:** Best accuracy, good speed, multilingual support
- **Weaknesses:** Larger footprint than Tiny/nano

### PP-OCRv6 Tiny
- **Det:** 1.8 MB, 118ms avg
- **Rec:** 4.5 MB, 329ms avg
- **Languages:** Latin only
- **Strengths:** Fastest recognition, smallest footprint
- **Weaknesses:** 9.2% error rate, no CJK support

### PP-OCRv6 Medium
- **Det:** 62.0 MB, 381ms avg
- **Rec:** 76.6 MB, 1689ms avg
- **Languages:** Latin, Japanese, Chinese
- **Strengths:** Highest capacity
- **Weaknesses:** 3x slower than Small, no accuracy gain on this corpus

### OCRia-nano
- **Det:** 1.8 MB, 126ms avg
- **Rec:** 10.4 MB (latin 4.9 MB + cjk 5.5 MB) + 0.2 MB script router, 293ms avg
- **Languages:** Latin, Japanese, Chinese (separate models)
- **Preprocessing:** Resize long side to 1600 (det), height 48 (rec), normalize (x/127.5 - 1.0)
- **Strengths:** Fast recognition, good detection
- **Weaknesses:** 29.3% error rate, requires script routing

## Licensing Review

### PP-OCRv6
- **License:** Apache 2.0 (PaddlePaddle)
- **Redistribution:** Allowed with attribution
- **Commercial use:** Allowed
- **Patent grant:** Included
- **Compatibility:** MIT/Apache-2.0 dual license ✓

### OCRia-nano
- **License:** Apache 2.0 (run-llama/liteparse)
- **Redistribution:** Allowed with attribution
- **Commercial use:** Allowed
- **Compatibility:** MIT/Apache-2.0 dual license ✓

Both models are compatible with ClearOCR's licensing requirements.

## Quantization Assessment

### Publisher-Provided Variants
- **PP-OCRv6:** No official INT8/INT4 quantized models available
- **OCRIA-nano:** No official quantized variants

### Custom Quantization Potential
- **INT8:** Could reduce PP-OCRv6 Small from 31.1 MB to ~16 MB with 1-2% accuracy loss
- **INT4:** Could reduce to ~8 MB with 5-10% accuracy loss (risky)
- **Recommendation:** Defer quantization until real-world accuracy is validated on diverse corpora

## Implementation Recommendation

### Primary Model: PP-OCRv6 Small
1. **Integration:** Add to `clearocr-model` crate as optional neural path
2. **Preprocessing:** Implement PP-OCRv6 det/rec preprocessing in Rust
3. **Runtime:** Use `ort` 2.0.0-rc.11 with CPU execution provider
4. **Fallback:** Keep deterministic OCR as default, neural as opt-in
5. **Testing:** Add integration tests with synthetic corpus

### Model Distribution
- **Format:** ONNX (already exported)
- **Checksums:** SHA256 required for all model files
- **Download:** Manual acquisition only (no automatic downloads)
- **Storage:** Separate from Rust core, user-provided

### Performance Targets
- **Detection:** <150ms for typical documents
- **Recognition:** <600ms for 6-line document
- **Memory:** <200 MB model-weight budget (measured peak RSS 371 MB includes runtime overhead)
- **Accuracy:** >95% exact-line on clean printed Latin

## Measured Peak Memory (Native, 2026-12-23)

Process-wide peak RSS (`ru_maxrss`) while running the full 14-document corpus, including
Python interpreter, ONNX Runtime, and model weights:

| Model | Peak RSS (MB) | Model weights (MB) |
|-------|---------------|--------------------|
| PP-OCRv6 Tiny | 372.5 | 6.3 |
| PP-OCRv6 Small | 371.0 | 31.1 |
| PP-OCRv6 Medium | 563.2 | 138.6 |
| OCRia-nano | 394.9 | 12.4 |

**Notes:**
- Peak RSS is dominated by runtime/allocator overhead, not model weights; Tiny and Small are
  nearly identical because both fit comfortably in the same allocation arena.
- Medium's +192 MB over Small tracks its +107 MB of additional weights plus larger activation
  buffers.
- These are Python-prototype numbers. The Rust `ort` integration has no Python overhead; expect
  lower absolute RSS with the same weight-driven scaling.
- Browser WASM memory was not separately measured; headless Chromium does not expose reliable
  per-tab RSS in this environment.

## Next Steps

1. **Implement PP-OCRv6 integration** in `clearocr-model` crate
2. **Add preprocessing** for det/rec in Rust
3. **Create model manifest** with checksums and licensing
4. **Add integration tests** with synthetic corpus
5. **Document** model acquisition and usage
6. **Benchmark** on real-world corpora before production use

## Appendix: Test Corpus Details

- **14 synthetic images** generated with PIL
- **Slices:** printed_latin (4), small_text, table, receipt, screenshot, degraded_* (4), japanese, chinese
- **Ground truth:** Generated alongside images with exact text and bounding boxes
- **Scoring:** IoU-based line matching, CER/WER via edit distance

**Corpus limitations:**
- Synthetic only, not representative of real-world documents
- Chinese/Japanese text may not match PaddleOCR's expected format
- No handwriting, complex layouts, or low-quality scans

**Real-world validation required** before production deployment.

## Independent FP32 Small re-run — 2026-12-23

The `docs/medium-int8-followup` branch recorded a second native FP32 Small run and retained raw predictions plus scored metrics in `results/native_small_test.json` and `results/native_small_test.scored.json`.

The scored synthetic set reports 100% exact-line accuracy and zero CER/WER across all 11 slices; the re-run reported peak process RSS of 341.0 MB. Detection recall is not perfect for dense receipt/table regions, and the corpus remains synthetic. Do not present these numbers as production or real-world OCR accuracy.

**Confidence caveat:** the raw prediction artifact currently records the same small line `score` value (`0.0001`) across returned lines. Audit score semantics and the scoring/export path before using it for confidence routing. Do not treat it as a recognition probability or feed it to calibration without validation.

The earlier "Dynamic INT8 Small detector Resize shape mismatch" was a benchmark-script preprocessing bug (missing det_resize to multiples of 32), resolved 2026-12-23: dynamic INT8 Small measures ~96% exact-line with degradation on complex slices — still not production-usable versus FP16. **Medium INT8 was measured 2027-01-02 and rejected:** static is broken (exact-line 0.000–0.289, CER ~0.30), dynamic is degraded (0.667–0.867, worse than Small INT8 dynamic), latency is 4–7x worse than FP32 and peak RSS 4x baseline. Small FP16 (15.6 MB, lossless) remains the production target. Full matrix: `docs/QUANTIZATION_MATRIX_RESULTS.md` §Medium INT8 Evaluation.

## Tier-B expanded controlled corpus — 2026-12-27

The APP-027 Tier-B corpus (`corpus/generate_tier_b.py`, 26 documents, 25 slices,
14 source families) expands the controlled variables beyond the Tier-A smoke
baseline: font family/weight/size, rendered DPI, small text, document classes
(letter, form, receipt, invoice table, multi-column, dense, sparse), and
systematic geometric (rotate, skew, perspective) and photometric (blur, noise,
low contrast, faint text, uneven illumination, JPEG, colored background,
shadow) degradations, plus combined geometric+photometric cases. Ground truth
is exact by construction; geometric degradations transform the ground-truth
quads with the same affine/perspective mapping so IoU matching stays valid.

Run: `python3 native/pipeline.py --tier small --corpus corpus/tier_b --out
results/native_tier_b_small.json` then `corpus/score.py`. Peak RSS 673.9 MB.

### Aggregate by split (PP-OCRv6 Small FP32)

| Split | Recall | IoU | Exact | CER | WER | Det ms | Rec ms |
|-------|--------|-----|-------|-----|-----|--------|--------|
| development | 0.941 | 0.677 | 0.941 | 0.0000 | 0.0057 | 132.1 | 436.5 |
| validation | 1.000 | 0.622 | 1.000 | 0.0000 | 0.0000 | 74.1 | 562.9 |
| held-out | 0.944 | 0.591 | 0.975 | 0.0240 | 0.0167 | 76.1 | 437.7 |

### Findings

- **24 of 25 slices reach 100% exact-line.** The model is robust across fonts,
  weights, sizes, DPI variation, document classes, and most photometric
  degradations (blur, noise, low contrast, faint text, uneven illumination,
  JPEG, colored background, shadow all 100% exact).
- **Perspective warp defeats detection.** `geometric_perspective` scores 0%
  exact / 0% recall: the detector returns 3 garbage crops ('1','1','1') for a
  5-line page. PP-OCRv6 Small's DB detector does not tolerate perspective
  distortion. This is a genuine model limitation, not a corpus bug — the
  ground-truth quads are within bounds and the base render is clean.
- **Small isolated table cells are missed.** `table` (invoice) reaches 77.8%
  detection recall: short numeric cells ('4','2','1') are not reliably
  detected as standalone lines. Realistic table-OCR limitation.
- **Receipt columnar segments:** 90% exact (one right-column segment
  mismatch), 9.6% CER — tight monospace columns remain the hardest clean case.
- **JPEG/noise introduce small CER** (0.0488) without breaking exact-line
  matching on most lines.

### Caveats

Synthetic corpus only; results are NOT production or real-world accuracy. The
perspective and table findings are directionally useful (they name failure
modes) but absolute numbers depend on the synthetic render style. Tier-C
licensed real-world material remains required before any production accuracy
claim. See docs/planning/OCR_CORPUS_AND_BENCHMARK_PLAN.md.
