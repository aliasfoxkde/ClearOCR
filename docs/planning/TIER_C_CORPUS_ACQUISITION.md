# Tier-C Licensed Real-World Corpus — Acquisition Plan

**Status:** Corpus complete: 50 fixtures / 3775 lines across 5 rights-reviewed public-domain families with family-isolated development/validation/held-out splits (26/19/5); the ≥5-family and ≥50-document targets were met 2026-12-29. Threshold calibration measurement landed (PR #61) and was re-measured post-expansion. Tiger ground truth hand-transcribed and visually verified through 2026-12-31. Broad production accuracy claims remain gated on further validation (APP-008).
**Owner:** APP-027 (licensed OCR corpus) / APP-008 (real-world accuracy gate) / APP-026 (router calibration).
**Policy source:** [OCR Corpus and Benchmark Plan](OCR_CORPUS_AND_BENCHMARK_PLAN.md) §"Tier C — Licensed real-world corpus".

## Why this matters

Tier-C is a partial unblock for the post-P11 quality gates. The public-domain corpus provides initial real-document evidence with family-isolated development/validation/held-out splits (26/19/5 fixtures). The APP-026 threshold calibration measurement landed (PR #61) and was re-measured on the expanded corpus as descriptive evidence; broad product claims remain gated on broader production validation.

| Gate | What Tier-C unblocks |
|---|---|
| **APP-008** real-world accuracy | No general accuracy/language claim may be published without real-data evidence (release gate). |
| **APP-026** router calibration | Confidence calibration must use only a real validation split; synthetic calibration is not admissible. |
| **APP-024** fast-path upgrades | "Reproducible held-out benefit" for preprocessing/segmentation requires a corpus matched to real inputs. |

The deterministic recognizer and PP-OCRv6 Small neural path remain **experimental**. No production accuracy claim is admissible from the current pilot alone.

## Corpus requirements (from the policy plan)

Each Tier-C item must record, at minimum:

- Stable item ID and source-document family ID.
- SHA-256 of the source file and every derived raster.
- Source origin/URL or acquisition recipe and source revision.
- Licence, attribution, permission scope and redistribution status.
- File type, page index, dimensions, DPI/render scale, language/script labels.
- Document class and any controlled degradation/augmentation parameters.
- Ground-truth text, line ordering and geometry in source coordinates.
- Generator/preprocessor version and any scoring normalization.

Ground truth must preserve Unicode exactly. Scoring normalization (whitespace, Unicode normalization, punctuation) must be separately named and reported; raw exact-text metrics must remain available.

## Candidate source categories

> **Caution:** every candidate below requires per-source rights verification *before* any fixture is committed or redistributed. This list is a starting point, not a clearance. Do not silently scrape public documents and assume they are reusable.

1. **Public-domain government documents.** US federal government works are public domain by statute; many other jurisdictions have equivalent rules. Verify the specific jurisdiction and document. Prefer documents with clean printed Latin text.
2. **CC-BY / CC-BY-SA / CC0 images containing printed text.** Wikimedia Commons and similar repositories host openly licensed scans of letters, forms, receipts and printed pages. Record the exact licence version and attribution for each item.
3. **Partner/customer documents with explicit written evaluation rights.** Where a partner grants written permission to evaluate on their documents, record the permission scope, redistribution status and derivative-output terms separately from evaluation permission.
4. **Self-generated real-world-style scans.** Photograph or scan printed material that ClearOCR authors own the rights to, under a clear licence. This is the cleanest rights path but may not cover diverse real-world fonts/layouts.

For each candidate, capture: source URL/recipe, licence text or link, attribution string, permission scope, redistribution status, and the date rights were verified.

## Rights clearance checklist (per source)

- [ ] Licence identified and recorded (exact version, e.g. CC-BY-4.0).
- [ ] Redistribution/derivative-output terms reviewed **separately** from evaluation permission.
- [ ] Attribution string recorded in the manifest.
- [ ] Source SHA-256 recorded; source file kept outside the public repo if restricted.
- [ ] Ground truth transcribed/verified and Unicode-exact.
- [ ] Source-document family ID assigned so splits stay family-isolated.
- [ ] Rights verification date and verifier recorded.

## Integration into the existing harness

The Tier-A/Tier-B harness is already split-aware and manifest-driven. Tier-C plugs in without new tooling:

1. **Acquire and hash** each source; store restricted material outside the repo, commit only the manifest and aggregate reports.
2. **Build the manifest** with `experiments/paddleocr/corpus/build_manifest.py` (derives a fixture-format `corpus_manifest.json` with rights/provenance/split per fixture, family-isolated splits, SHA-256 verified).
3. **Validate** with `experiments/paddleocr/corpus/validate_corpus.py`.
4. **Run the pipeline** with `experiments/paddleocr/run_benchmark.py --tier small --corpus <tier-c-dir>` (native PP-OCRv6 Small), and the deterministic engine separately.
5. **Score per split** with `experiments/paddleocr/corpus/score.py --manifest <manifest> --split <dev|val|test>` so the held-out split stays frozen until thresholds are locked.
6. **Measure the router** with `experiments/paddleocr/corpus/measure_router.py` on the validation split only.

Split policy (from the plan): split by **source-document family**, not by image file. All rotations/crops/resolutions/augmentations derived from one source stay in one split. Keep a frozen manifest and hashes per split.

## Acceptance criteria

- A frozen Tier-C manifest with per-item rights evidence, committed to the repo (manifest + aggregate reports only; restricted source material stays outside).
- Held-out split untouched during tuning; evaluated once per release candidate.
- Deterministic-only false acceptance and coverage reported independently.
- Model fallback compared on the same inputs and target machines.
- No general accuracy/language/speed/confidence claim published without evidence for the exact released build and declared domain.

## What remains blocked until Tier-C lands

- Any production accuracy claim for the deterministic or neural path.
- Router confidence calibration (validation split must be real).
- Fast-path preprocessing/segmentation upgrade acceptance ("reproducible held-out benefit").
- v1.0 stable release (accuracy claims are a release gate).

## Immediate next action

**Pilot acquisition and initial development benchmark (2026-12-27/28):** 24 fixtures (968 lines) across three rights-reviewed public-domain families (Tiger newspaper 1900-1919, Boas zoology 1896, Nixon resignation letter 1974). The 408/412 coordinate refinements and detailed per-slice metrics recorded in `RIGHTS_EVIDENCE.md` describe an earlier seven-fixture/412-line development subset. Tiger masthead/headline transcription remains pending, and every current manifest item is development data. These results are exploratory only; the pilot is not a complete or held-out validation set.

**Five-family expansion (2026-12-29):** The corpus expanded to 50 fixtures / 3775 lines across five rights-reviewed public-domain families, meeting both the ≥5 family and ≥50 document targets. Added American constitutions 1924 (14 fixtures, 654 lines, development split) and US census 1940 (2 fixtures, 943 lines, validation split). Family-isolated splits: development 26 fixtures (Tiger 12 + Constitutions 14), validation 19 (Boas 17 + Census 2), held-out 5 (Nixon). PP-OCRv6 Small FP32 benchmark on 50-fixture corpus: held-out (Nixon) recall 1.000, exact 0.980, CER 0.0011; development (Tiger+Constitutions) recall 0.969, exact 0.924, CER 0.0195; validation (Boas+Census) recall 0.964, exact 0.870, CER 0.0220. Router calibration re-measured: default 0.66 threshold gives 49.1% acceptance on held-out with 0.0% risk; 10.9% acceptance on development with 7.5% risk and 0.24% coverage. Verify hashes/benchmark reproduction from a clean checkout. Only then can APP-026 held-out calibration and APP-008/024 release claims be evaluated.
