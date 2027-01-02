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
- ⏳ WebGPU support validation in production browsers

### In progress (branch `feat/p11-completion`, 2026-12-25)
- 🔧 Neural path wired into `clearocr-app` behind the `inference` feature: `PpOcrV6Engine` (`crates/clearocr-app/src/neural.rs`) registers as `ppocrv6-small-neural` in the shared `EngineRegistry`. Line-centric neural output is converted to the glyph-centric contract with documented synthesized-glyph semantics (line score/bounds per glyph, `neural-synthesized-glyphs` warning). Gated on explicit model assets plus ONNX Runtime library; nothing is downloaded automatically. 10 unit tests cover the conversion; gated integration tests require `CLEAROCR_TEST_MODELS` + `ONNXRUNTIME_LIB`.
- 🔧 APP-027 benchmark harness: fixture-format corpus manifest (`corpus/build_manifest.py`), deterministic benchmark runner (`run_benchmark.py`) emitting corpus/model/runtime hashes and provenance, harness tests in CI.

### Completed (2026-12-23)
- ✅ Model quantization evaluation (INT8 dynamic quantization)

## Quantization Evaluation (2026-12-23, updated)

Full quantization matrix tested through the complete OCR pipeline (det + rec + CTC)
on the synthetic corpus. See `experiments/paddleocr/docs/QUANTIZATION_MATRIX_RESULTS.md`.

**Results summary:**

| Scheme | Size | Reduction | Exact-line | CER | WER | Verdict |
|--------|------|-----------|------------|-----|-----|---------|
| FP32 | 31.0 MB | — | 1.000 | 0.0000 | 0.0000 | Baseline |
| **FP16** | **15.6 MB** | **50%** | **1.000** | **0.0000** | **0.0000** | **✅ Recommended** |
| INT8 dynamic | 8.2 MB | 74% | ~0.96 | ~0.008 | ~0.06 | ⚠️ Degraded |
| INT8 static | 8.3 MB | 73% | ~0.60 | ~0.023 | ~0.10 | ❌ Poor |
| INT4 static | 4.8 MB | 85% | 0.000 | — | — | ❌ Broken |
| FP8 static | — | — | — | — | — | ❌ ORT bug |

**Key findings:**
- **FP16 is the clear winner:** 50% size reduction with zero accuracy loss
- INT8 dynamic preserves ~96% exact-line but degrades on complex slices (receipt, table, noise)
- INT8 static causes severe accuracy loss (~60% exact) and 4x memory overhead
- INT4 static completely breaks detection (0% recall)
- FP8 static blocked by ORT 1.32 Distribution calibration bug
- Mixed-precision schemes (Q4F16, Q4F8) not supported by ORT for CNN models
- All quantized schemes are slower than FP32 on CPU (QDQ overhead, missing fused kernels)

**Correction:** Earlier evaluation reported dynamic INT8 "shape compatibility issues."
Root cause was a preprocessing bug in the benchmark script (missing det_resize to
multiples of 32), not a quantization problem. Dynamic INT8 works correctly with
proper preprocessing.

**Hybrid combinations (2026-12-24):** Mixed det/rec schemes tested
(`experiments/paddleocr/hybrid_matrix.py`):

| Combo | Size | Exact | CER | WER |
|-------|------|-------|-----|-----|
| fp16 + fp16 | 15.6 MB | 1.000 | 0.0000 | 0.0000 |
| int8_dyn det + fp16 rec | 13.3 MB | 1.000 | 0.0000 | 0.0000 |
| fp16 det + int8_dyn rec | 10.5 MB | 0.964 | 0.0070 | 0.0551 |

- Detection tolerates INT8 dynamic with zero accuracy loss; recognition does
  not — its degradation is specifically **space-character dropout** on noisy
  inputs (characters intact, word boundaries lost).
- `int8_dyn det + fp16 rec` (13.3 MB) is a zero-loss size option at ~1.8x
  det latency cost.
- `fp16 det + int8_dyn rec` (10.5 MB, -33%) is the smallest viable option if
  space dropout is acceptable.

**Cross-tier FP16 (2026-12-24, validated post-NAS-reconnect):** FP16 is
lossless at every tier — Tiny 6.2→3.2 MB, Small 31.0→15.6 MB, Medium
138.6→69.4 MB, with identical FP32/FP16 scores per tier. Medium is *not* a
free accuracy upgrade over Small on this corpus: it loses on receipt (75.0%
vs 100% exact) and table recall (0.833 vs 0.889) while winning detection IoU
on degraded/dense slices. The Medium INT8 follow-up plan should be revisited
against this slice-dependent evidence.

**Decision:** Use FP16 for production integration. FP32 remains the fallback.
Hybrid options documented for future size-constrained targets.

**References:**
- Full results: `experiments/paddleocr/docs/QUANTIZATION_MATRIX_RESULTS.md`
- Matrix script: `experiments/paddleocr/quant_matrix.py`
- Earlier evaluation (superseded): `experiments/paddleocr/docs/QUANTIZATION_EVALUATION.md`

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

## Medium INT8 research proposal (2026-12-23) — evaluated and rejected 2027-01-02

Medium INT8 was a research direction only; it was never the selected target,
release dependency, or production engine. PP-OCRv6 Small FP32 remains the
comparison reference. The synthetic Small re-run is reproducibility evidence,
not real-world quality validation.

**Measured 2027-01-02** (full pipeline, 14-image synthetic corpus,
split-aware scorer; first working Medium INT8 artifacts — both schemes
converted and ran without errors):

| Scheme | Size | Exact-line (dev/holdout/val) | CER (dev/holdout/val) | det/rec ms | Peak RSS |
|--------|------|------------------------------|------------------------|------------|----------|
| Medium FP32 (ref) | 138.6 MB | 1.000 / 0.917 / 1.000 | 0.000 / 0.026 / 0.000 | 241 / 1028 | 581 MB |
| Medium INT8 static | 35.3 MB | 0.000 / 0.205 / 0.289 | 0.315 / 0.297 / 0.223 | 1469 / 7471 | 2239 MB |
| Medium INT8 dynamic | 35.3 MB | 0.667 / 0.838 / 0.867 | 0.013 / 0.022 / 0.005 | 1466 / 4036 | 2239 MB |
| Small FP32 (ref) | 31.0 MB | 1.000 / 1.000 / 1.000 | 0.000 / 0.000 / 0.000 | 134 / 377 | — |

Medium INT8 static is broken (exact-line collapses, CER ~0.30 — worse than
Small INT8 static). Medium INT8 dynamic is degraded (0.667–0.867 exact) and
*worse* than Small INT8 dynamic (0.958–0.974): the larger recognizer degrades
more under INT8. Latency is 4–7x worse than FP32 and memory 4x baseline. The
only passing metric (35.3 MB size) is dominated by Small FP16 (15.6 MB,
lossless).

**Decision:** Medium INT8 is closed as evaluated-and-rejected. It fails the
accuracy, latency and memory gates; the follow-up plan to replace the Small
FP32 baseline with Medium INT8 is superseded. Small FP16 (15.6 MB, lossless)
remains the production target with Small FP32 as fallback. Revisit only if a
real-world licensed corpus shows a Medium-specific accuracy advantage that
survives quantization. Full results:
`experiments/paddleocr/docs/QUANTIZATION_MATRIX_RESULTS.md` §Medium INT8
Evaluation.

See the current limitations and evidence in the [P10 task](../tasks/P10-paddleocr-integration-spike.md)
and [benchmark report](../../experiments/paddleocr/BENCHMARK_REPORT.md).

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

## Independent FP32 Small re-run and quantization status — 2026-12-23 (updated 2027-01-02)

The one-commit remote branch `docs/medium-int8-followup` added a re-run of the FP32 Small synthetic baseline and raw/scored JSON outputs. These are retained on the release branch for reproducibility. The scored synthetic set reports 100% exact-line and 0 CER/WER, but it remains a small synthetic corpus; it does not establish production OCR accuracy. Detection recall remains below 1.0 on dense receipt/table slices.

Dynamic INT8 quantization reduced the Small model files to approximately 8.2 MB total; the earlier "detector fails on variable Resize shapes" report was a preprocessing bug in the benchmark script (missing det_resize to multiples of 32), resolved 2026-12-23 — dynamic INT8 Small measures ~96% exact-line with degradation on complex slices. Medium INT8 was measured 2027-01-02 (see the research proposal section above): static is broken, dynamic is degraded, both fail every gate.

**Decision unchanged:** FP32 Small remains the model comparison reference; Small FP16 is the production target. Medium INT8 is evaluated-and-rejected — no further quantization work on Medium is planned.

## Model acquisition transport — implemented 2026-12-24

The model acquisition module now contains a pinned manifest, local SHA-256
verification primitives, **and** an explicit download transport
(`crates/clearocr-model/src/transport.rs`). The transport implements MOD-005:

- **Explicit, user-initiated download only.** Nothing is fetched automatically;
  the CLI `model fetch` command is the sole trigger.
- **Pinned revisions.** Each URL pins an immutable Hugging Face commit.
- **SHA-256 verification.** Every artifact is verified against its recorded
  digest before it is accepted.
- **Atomic writes.** Files are written to a `.part` temporary path and renamed
  onto the final path only after verification succeeds.
- **Disk quota.** A configurable total-bytes cap is enforced before fetching.
- **Bounded retries.** Per-file retries with a small delay; an interrupted or
  corrupt download is safely recoverable (the `.part` file is overwritten on the
  next attempt, and a corrupt final file is re-downloaded).
- **Clear/remove and license display.** `clearocr model clear` removes downloaded
  files; `clearocr model license` shows the Apache-2.0 provenance.

The transport is exercised by unit tests with an in-memory fake fetcher
(checksum mismatch, truncation, interruption, quota, retry, idempotent skip) and
validated end-to-end against the real Hugging Face artifacts: all three PP-OCRv6
Small files download, verify, and re-fetch idempotently.

**Remaining production gap:** the transport is implemented and tested, and the
neural path is now wired into the `clearocr-app` shared service behind the
`inference` feature (branch `feat/p11-completion`, see Implementation Status
above); real-world licensed-corpus validation is still required before
production integration (see the validation constraints above).
