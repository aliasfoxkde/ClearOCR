# Tier-C Licensed Real-World Corpus — Acquisition Plan

**Status:** Pilot batch acquired, rights-reviewed, and split (family-isolated development/validation/held-out); threshold calibration measurement landed (PR #61). Tiger corpus expanded to 12 fixtures (p005-p012); expansion to ≥5 families/≥50 documents remains open.
**Owner:** APP-027 (licensed OCR corpus) / APP-008 (real-world accuracy gate) / APP-026 (router calibration).
**Policy source:** [OCR Corpus and Benchmark Plan](OCR_CORPUS_AND_BENCHMARK_PLAN.md) §"Tier C — Licensed real-world corpus".

## Why this matters

Tier-C is a partial unblock for the post-P11 quality gates. The public-domain pilot provides initial real-document evidence and now has family-isolated development/validation/held-out splits (12/5/12 fixtures). The APP-026 threshold calibration measurement landed (PR #61) as descriptive single-family evidence; broad product claims remain blocked until the corpus expands to ≥5 families.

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

**Next: Expand by source family.** The current 29-fixture/1926-line pilot has three source families with family-isolated splits frozen (development 12, validation 5, held-out 12). The Tiger corpus expanded from 7 to 12 fixtures (p005-p012); p008/p010 were hand-transcribed, p009/p011/p012 use OCR-assisted transcription (pending visual verification). The APP-026 threshold calibration measurement landed (PR #61) as descriptive single-family evidence and was re-run on the expanded corpus (2026-12-28): at the default 0.66 threshold, validation accepts 49.1% of lines with 0.0% risk, development accepts 12.4% with 25.0% risk, and held-out accepts 12.8% with 0.0% risk; coverage is geometry-limited on real scans at every threshold, so no threshold meets a low-risk acceptance target on the 5×7 template path (per-split reports: `experiments/paddleocr/corpus/tier_c/router_calibration_{validation,development,heldout}.json`). Expand to at least 50 documents across five or more diverse, rights-cleared families before tuning. Verify hashes/benchmark reproduction from a clean checkout. Only then can APP-026 held-out calibration and APP-008/024 release claims be evaluated.
