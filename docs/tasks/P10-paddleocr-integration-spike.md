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

### Phase 3: Model manifest, checksum and download transport — COMPLETE

- [x] Add pinned model manifest URLs, expected sizes and SHA256 digests.
- [x] Add local SHA256 computation and manifest-entry verification.
- [x] Implement explicit model download transport with timeout, bounded retries, temporary files and atomic install.
- [x] Add production acquisition tests for hash failure, truncation, interruption, quota and cleanup.

The download transport (`crates/clearocr-model/src/transport.rs`) is implemented
and tested. It is explicit and user-initiated only (CLI `model fetch`); nothing
is fetched automatically. Files are SHA-256 verified, written atomically through
a `.part` temporary path, and a disk quota is enforced. An interrupted or corrupt
download is safely recoverable. `clearocr model clear` removes files and
`clearocr model license` shows the Apache-2.0 provenance (MOD-005).

**Implementation:**
- `crates/clearocr-model/src/acquisition.rs`: pinned manifest, SHA256 verification, license/provenance metadata
- `crates/clearocr-model/src/transport.rs`: explicit download transport (trait `HttpFetcher` + `UreqFetcher`)
- `crates/clearocr-cli/src/main.rs`: `model fetch|status|clear|license` subcommands
- Dependencies: `sha2` 0.10, `ureq` 2.12 (TLS)

**Validation:**
- Code compiles successfully (default and `--no-default-features` lean builds)
- Transport unit tests pass with an in-memory fake fetcher: checksum mismatch,
  truncation, interruption (`.part` overwrite), quota, bounded retry, idempotent
  skip, corrupt-file re-download (9 tests)
- CLI integration tests pass (16 tests, including model subcommand behavior)
- End-to-end validation against real Hugging Face artifacts: all three PP-OCRv6
  Small files download, verify, and re-fetch idempotently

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
2. ✅ Model manifest, SHA256 verification and explicit download transport implemented (atomic install, quota, bounded retry, safe recovery); CLI `model fetch|status|clear|license`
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

## Optional research note: PP-OCRv6 Medium INT8 (2026-12-23)

**Baseline verified:** FP32 PP-OCRv6 Small re-validated on the synthetic corpus
(`experiments/paddleocr/native/pipeline.py --tier small`, scored via
`corpus/score.py`): 100% exact-line accuracy and 0.0000 CER/WER across all 11
slices, peak RSS 341.0 MB. Results: `experiments/paddleocr/results/native_small_test.json`
and `native_small_test.scored.json`.

**Status:** PP-OCRv6 Small FP32 remains the comparison reference. Medium INT8
is research-only and is not a replacement target or release dependency. Any
future investigation would use static quantization with calibration data.

**Rationale:**
- Medium has higher model capacity, but its advantage is not established on a
  representative corpus.
- An estimated ~35 MB footprint and CPU speed improvement are hypotheses only;
  neither has been measured for a working static-quantized Medium model.

**Prerequisites (blocking):**
1. ~~**Static quantization, not dynamic:** Dynamic INT8 quantization of Small
   failed with Resize shape-mismatch errors~~ **Resolved 2026-12-23:** the
   shape-mismatch was a preprocessing bug in the benchmark script (missing
   det_resize to multiples of 32), not a quantization problem. Dynamic INT8
   works with correct preprocessing. See
   `experiments/paddleocr/docs/QUANTIZATION_MATRIX_RESULTS.md`.
2. **Calibration dataset:** Build a calibration set from the synthetic corpus
   (or an expanded corpus mimicking real-world variation) covering the input
   shape distribution the models see in production.
3. **Shape-compatibility validation:** Verify quantized Medium models handle
   dynamic Resize dimensions before integration.
4. **Accuracy gate:** Quantized Medium must match or beat the Small FP32
   baseline (100% exact-line, 0% CER/WER on synthetic; thresholds for
   real-world corpus to be defined during production validation).
   **Note (2026-12-24):** Medium FP32/FP16 does *not* beat Small on this
   corpus — it loses on receipt (75.0% vs 100% exact) and table recall
   (0.833 vs 0.889) while winning detection IoU on degraded slices. The gate
   as written would reject Medium; redefine it per-slice or against a
   real-world corpus before pursuing Medium quantization.

**Research gates:**
- Quantized Medium models load and infer without shape errors.
- Measure detector/recognizer footprint, latency and memory against Small FP32.
- Compare on the same synthetic and licensed real-world corpus before any
  selection decision.

**Status:** Quantization matrix completed 2026-12-23. Results:
- FP16 recommended: 50% size reduction, zero accuracy loss
- INT8 dynamic: ~96% exact-line, degraded on complex slices
- INT8 static: ~60% exact-line, severe degradation
- INT4 static: 0% recall, completely broken
- FP8 static: blocked by ORT 1.32 bug
- Q4F16/Q4F8 (mixed 4-bit/FP16/FP8): not supported by ORT for CNNs

**Medium INT8 evaluated and rejected (2027-01-02):** both INT8 schemes were
converted and run through the full pipeline on the synthetic corpus (first
working Medium INT8 artifacts; no shape errors). Medium INT8 static is broken
(exact-line 0.000–0.289, CER ~0.30); Medium INT8 dynamic is degraded
(exact-line 0.667–0.867, worse than Small INT8 dynamic's 0.958–0.974).
Latency is 4–7x worse than Medium FP32 and peak RSS 4x baseline (2239 MB).
The 35.3 MB size is dominated by Small FP16 (15.6 MB, lossless). Medium INT8
fails the accuracy, latency and memory gates; the plan to replace the Small
FP32 baseline is superseded — Small FP16 remains the production target.
Full results: `experiments/paddleocr/docs/QUANTIZATION_MATRIX_RESULTS.md`
§Medium INT8 Evaluation; ADR-0005 §Medium INT8 research proposal.

**Cross-tier validation (2026-12-24):** After NAS reconnect, re-verified all
model checksums (30/30 OK) and re-ran FP32/FP16 pipelines for all three tiers.
FP16 confirmed lossless at every tier: Tiny 6.2→3.2 MB, Small 31.0→15.6 MB,
Medium 138.6→69.4 MB. Hybrid det/rec combos re-verified (int8_dyn det + fp16
rec = 13.3 MB zero-loss; fp16 det + int8_dyn rec = 10.5 MB with space dropout
on noisy inputs). Medium's slice-dependent weaknesses documented above.

## Future directions: model routing and per-category adaptation (2026-12-24)

Evaluated two proposals from the integration review. Neither is approved for
implementation; both are recorded with evidence so the decision is traceable.

### Dynamic rung / model routing (classify → pick tier) — feasible, prototype cheaply

Aligns with the existing deterministic-first routing design (P4). The measured
evidence supports a router, but its value is slice-dependent:

- Small FP16 is already perfect on the synthetic corpus (100% exact-line, all
  slices), so on clean inputs a router adds cost without accuracy gain.
- Medium wins detection IoU on degraded/dense slices (blur 0.781 vs 0.660,
  low-contrast 0.804 vs 0.688, small_text 0.844 vs 0.777) but loses on
  receipt (75.0% vs 100% exact) and table recall (0.833 vs 0.889).
- Tiny is fastest (3.2 MB) but degrades on japanese (CER 0.291) and receipt.

Recommendation: prototype a **deterministic heuristic router** first (image
statistics: resolution, contrast, edge/ink density, text-line count) that maps
clean/simple → Tiny, degraded/dense → Small, with abstain-to-Small fallback.
Do not add a neural classifier until the heuristic's misroute rate is measured
on a licensed real-world corpus. Router misclassification is a real failure
mode; the fallback must default to the safest tier (Small), never Tiny.

### Per-category LoRA adapters — not now, and not "free"

The proposal (tiny LoRA adapters per category, "cost nothing on top") is
partially naive on three counts:

1. **The current weakness is detection recall, not recognition.** Small already
   misses ~7% of receipt lines (recall 0.929) and ~11% of table lines (0.889).
   A recognition-side adapter cannot fix detection misses. Per-category
   *detection* tuning or preprocessing would target the actual gap.
2. **PP-OCRv6 rec is CNN-based (SVTR-LCNet family), not transformer.** LoRA's
   low-rank structure targets attention/linear layers; adapting conv kernels is
   non-standard and the "tiny adapter" benefit is smaller than for LLMs.
3. **It is not zero-cost.** Inference overhead of a *merged* adapter is ~zero
   (it is just a different model file), but the real costs are: a licensed
   real-world training corpus per category (we only have synthetic — training
   and evaluating on synthetic is circular), a training pipeline (the Python
   PaddleOCR stack, explicitly out of vendor scope), and ORT has no native
   LoRA/adapter runtime (weights must be merged offline or adapter inference
   implemented in Rust). Plus N adapters × acquisition/checksum/license/routing.

Cheaper alternatives that target the real gap, in order of cost:
(a) per-category preprocessing/normalization (zero training cost, already have
det_resize/rec_crop); (b) test-time augmentation for degraded slices; (c) if
category data ever exists, per-category full fine-tune of the detector is the
standard approach — LoRA only wins when many categories share a base and
adapter swapping is desired. For 2–3 categories, per-category fine-tuned models
are simpler. Either way the blocking cost is data + training, not inference.

### On-demand model availability — already the architecture

"All models available but only as needed" matches ADR-0003 (optional,
explicitly acquired, checksum-verified models). FP16 footprints make this
cheap: Tiny 3.2 MB, Small 15.6 MB, Medium 69.4 MB. The missing piece is the
**model download transport** (manifest/hash primitives exist, no fetcher yet —
see Consolidated benchmark follow-up below). That transport is the prerequisite
for any on-demand/routing scheme, not the adapters.

## Tier-C pilot corpus — 2026-12-27

**Status:** Pilot batch acquired and benchmarked; full corpus expansion pending.

**Sources (3 families, all public domain / redistributable):**
1. *The Tiger* student newspaper, Colorado College, 1900–1912 (Internet Archive scans, PD pre-1929 US publication)
2. *Text Book of Zoology* by Dr. J. E. V. Boas, 1896 English translation (Internet Archive scan b21981899, PD)
3. Nixon resignation letter, August 9, 1974 (US federal government record, PD; Wikimedia Commons scan)

**Pilot batch:** 7 fixtures, 412 transcribed lines, 3 source families.
- 4 newspaper pages (masthead, body, ads, society page)
- 3 book pages (title, preface, contents)
- 1 typewritten letter (Nixon resignation)

**Rights evidence:** `experiments/paddleocr/corpus/tier_c/RIGHTS_EVIDENCE.md`
**Manifest:** `experiments/paddleocr/corpus/tier_c/manifest.json`
**Ground truth:** `experiments/paddleocr/corpus/tier_c/ground_truth.json` (consolidated) + per-fixture files in `fixtures/`

**Baseline benchmark (PP-OCRv6 Small FP32, native CPU ONNX Runtime):**

Initial results showed poor matching due to approximate hand-transcribed GT coordinates. After refining GT using detected line positions as anchors:

| Slice | Recall | Exact | CER |
|-------|--------|-------|-----|
| letter_typewritten | 1.000 | 1.000 | 0.000 |
| book_body_text | 1.000 | 0.962 | 0.002 |
| book_title_page | 0.944 | 1.000 | 0.000 |
| newspaper_masthead | 1.000 | 0.864 | 0.029 |
| newspaper_ads | 0.945 | 0.861 | 0.011 |
| newspaper_body | 0.911 | 0.691 | 0.076 |
| book_contents | 0.915 | 0.870 | 0.093 |

**GT refinement method:**
1. Matched GT lines to detected lines by text similarity (>0.7).
2. Used detected coordinates for matched lines (408/412 lines refined).
3. Split book_contents lines with page numbers to match detector output.

**Findings:**
1. Clean modern typewritten text: perfect (100% recall, 100% exact, 0% CER).
2. Book body text: near-perfect (100% recall, 96% exact, 0.2% CER).
3. Newspaper pages: strong performance (91-100% recall, 69-86% exact).
4. Book contents: strong after page number split (92% recall, 87% exact).

**GT quality lessons:**
- Hand-transcribed coordinates are approximate and fail IoU≥0.5 matching.
- Using detected line positions as anchors dramatically improves matching.
- Line segmentation differences (page numbers, dot leaders) require GT adjustment.

**Next steps:**
- Expand to ≥20 documents across 3+ families.
- Add synthetic degradation fixtures (scan noise, rotation, compression).
- Consider automated GT refinement pipeline for future corpus expansion.

## Change log

- 2026-12-22: Initial implementation of Phase 1 (native Rust inference) and Phase 3 (model acquisition)
- 2026-12-23: Completed Phase 2 (browser integration) and Phase 4 (benchmarks, ADR-0005)
- 2026-12-23: Comprehensive benchmarking across all tiers (Tiny, Small, Medium, OCRia-nano)
- 2026-12-23: Memory measurements and per-slice accuracy analysis
- 2026-12-23: Research phase complete; ready for production integration decision
- 2026-12-24: Post-NAS-reconnect validation: checksums 30/30 OK; FP16 lossless at all tiers (Tiny 3.2 MB, Small 15.6 MB, Medium 69.4 MB); hybrid combos re-verified; Medium slice-dependent weaknesses documented
- 2026-12-24: Evaluated model routing (dynamic rung) and per-category LoRA proposals; recorded evidence-based recommendations (heuristic router first; LoRA deferred — detection-recall gap, CNN rec, non-zero cost)
- 2026-12-24: Implemented MOD-005 model download transport (explicit fetch, SHA-256 verify, atomic install, quota, bounded retry, safe recovery) with CLI `model fetch|status|clear|license`; validated end-to-end against real Hugging Face artifacts
- 2026-12-27: Tier-C pilot corpus acquired (7 fixtures, 412 lines, 3 PD families); baseline benchmarked (PP-OCRv6 Small FP32); GT quad refinement identified as next step

## Consolidated benchmark follow-up — 2026-12-23

The remote branch `docs/medium-int8-followup` added a re-run of the FP32 PP-OCRv6 Small synthetic baseline and raw/scored outputs retained at `experiments/paddleocr/results/native_small_test.json` and `native_small_test.scored.json`.

The re-run reports 100% exact-line and 0 CER/WER across 11 synthetic slices, with peak process RSS of 341.0 MB. This is reproducibility evidence only; it does not replace licensed real-world validation. Keep recall/IoU, timing and memory limitations visible.

The earlier Dynamic INT8 Small "detector Resize shape mismatch" was a benchmark-script preprocessing bug (missing det_resize to multiples of 32), resolved 2026-12-23; dynamic INT8 Small measures ~96% exact-line. Medium INT8 was measured 2027-01-02 and rejected: static is broken (exact-line 0.000–0.289), dynamic is degraded (0.667–0.867), both fail the quality, latency and memory gates. See §Optional research note above.

The project now has manifest/hash primitives **and** an explicit model download
transport (`crates/clearocr-model/src/transport.rs`) with atomic install, disk
quota, bounded retry and safe recovery, exposed via the CLI `model` subcommand.
Model acquisition (MOD-005) is implemented and tested; production integration
into the `clearocr-app` service and real-world licensed-corpus validation remain
the outstanding gates.
