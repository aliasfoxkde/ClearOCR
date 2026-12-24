# OCR Corpus and Benchmark Plan

**Status:** Required implementation/evaluation plan for APP-027.  
**Purpose:** Provide repeatable evidence for the deterministic fast path, general OCR candidates and confidence router without using private or unlicensed documents.

## Objectives

- Give every candidate engine identical immutable inputs and ground truth.
- Separate implementation correctness, OCR quality, segmentation/detection quality and routing quality.
- Prevent near-duplicate or transformed copies of one source document from leaking across development, validation and held-out test sets.
- Make every published quality/performance result reproducible from a corpus manifest, source revision, runtime/model hashes and benchmark command.
- Keep data rights and privacy auditable; never commit private customer documents or copyrighted files without explicit permission.

## Corpus tiers

### Tier A — Existing synthetic baseline

Retain the existing generated corpus and both PP-OCRv6 Small FP32 raw/scored runs. It is useful for smoke tests, regression detection and reproducibility, but it is small and synthetic. It is not a proxy for general production accuracy.

### Tier B — Expanded controlled synthetic corpus

Generate ground-truth documents and rasterize them under controlled variables:

- Font families, weights, sizes, spacing, kerning, punctuation and mixed-case Latin.
- Supported scripts/languages only when the selected model/data artifacts and ground truth cover them.
- Resolution, rendered DPI, scaling, anti-aliasing and small text.
- Rotation, skew, perspective, crop, blur, noise, compression and uneven illumination.
- Background texture, shadows, low contrast, faint text and colored backgrounds.
- Receipts, invoices, letters, forms, multi-column layouts, sparse pages and dense line regions.
- PDF pages with embedded text, image-only scans and mixed pages, with source-coordinate ground truth.

Record the font/artwork license and generator version. Transformations must preserve corresponding ground-truth geometry.

### Tier C — Licensed real-world corpus

Use public-domain, CC-BY/CC-BY-SA where terms permit the intended use, partner/customer documents with explicit written evaluation rights, or other clearly licensed data. Review redistribution and derivative-output terms separately from evaluation permission. Keep private or restricted corpora outside the public repository; commit only manifests and reproducible aggregate reports where permitted.

Do not silently scrape public documents and assume they are reusable. Keep attribution and licence evidence with each source record.

## Corpus manifest and fixture format

Each corpus item must record at least:

- Stable item ID and source-document family ID.
- SHA-256 of source file and derived raster(s).
- Source origin/URL or generation recipe and source revision.
- Licence, attribution, permission scope and redistribution status.
- File type, page index, dimensions, DPI/render scale and language/script labels.
- Document class and controlled degradation/augmentation parameters.
- Ground-truth text, line ordering and geometry in source coordinates.
- Generator/preprocessor version and any normalization performed for scoring.

Ground truth must preserve Unicode exactly. Any normalization used for scoring (whitespace, Unicode normalization, punctuation) must be separately named and reported; raw exact-text metrics must remain available. Do not store only a normalized target.

For PDFs, keep page order, CropBox/MediaBox, rotation, raster dimensions and reversible pixel↔PDF-point mapping. Embedded-text extraction has a distinct expected source and is evaluated separately from OCR.

## Split policy

Split by source-document family, not by image file. All rotations, crops, resolutions, rendered copies and augmentations derived from one source stay in one split.

- **Development:** debugging and broad error analysis.
- **Validation:** threshold selection, confidence calibration and preprocessing/router tuning.
- **Held-out test:** frozen until the implementation and thresholds are locked; evaluate once per release candidate.

Keep a frozen manifest and hashes for each split. Synthetic generation seeds and recipes must be reproducible. When the corpus materially changes, create a new version and do not compare aggregate scores across versions without a documented mapping.

## Evaluation protocol

Run the exact same fixtures through:

1. Deterministic-only engine.
2. Each fallback engine independently.
3. Deterministic + selected fallback.
4. Full router with model fallback enabled and disabled.
5. PDF embedded-text extraction separately, plus mixed-page routing.

Capture raw, unmodified engine outputs before any normalization or post-correction. Keep scoring outputs and engine diagnostics, not just aggregate metrics.

### Recognition and detection

- CER and WER, both raw and explicitly normalized.
- Exact-line and exact-document accuracy.
- Detection/region recall, precision and polygon IoU.
- Reading-order and line/word segmentation metrics.
- Per-page and per-region abstention.

### Router quality

- False fast-path acceptance: accepted fast-path regions that exceed the declared error tolerance.
- Accepted coverage: fraction of eligible regions accepted without fallback.
- Fallback rate and abstention rate, reported separately.
- Risk/coverage curve at operating thresholds.
- Calibration error/reliability curves only where calibration is actually implemented.
- Engine disagreement and reconciliation outcomes.

### Performance and resource use

- Model/runtime cold initialization and first-page latency.
- Warm per-page and per-region latency, throughput and tail percentiles.
- Peak resident memory and browser/WASM memory.
- Model files, runtime files, JS/WASM bundle and total download/cache footprint.
- CPU architecture, OS, browser, thread count, compiler, runtime and execution provider.

Run native and browser separately. Never compare measurements from different hardware or corpora as if they were equivalent.

## Score and confidence semantics

Raw engine scores are engine-specific. Preserve score name/type, direction, range, model/runtime revision and original value. Do not average unrelated scores or call them probabilities.

Confidence calibration must use only the validation split. Store calibration method, parameters/version, supported domain and corpus-manifest hash. Evaluate the frozen held-out split after thresholds are fixed. Recalibrate after model, preprocessing, runtime or corpus changes that materially affect score distributions.

The PP-OCRv6 Small raw benchmark artifact includes a repeated detection score field; audit its meaning before routing. It is not a substitute for recognition confidence.

## Benchmark result record

Every report must include:
- commit SHA and working-tree state;
- corpus version, split manifest hashes and source rights summary;
- exact command/configuration;
- engine crate/version, feature flags and code revision;
- model/dictionary hashes and licence references;
- runtime/provider/version and hardware/OS details;
- per-slice metrics, aggregate metrics and failures;
- cold/warm timing, memory and artifact sizes;
- scoring script/version and raw-result locations.

## Release gates

- No candidate is selected from synthetic accuracy alone.
- The held-out corpus remains untouched during tuning.
- Deterministic-only false acceptance and coverage are reported independently.
- Model fallback is compared on the same inputs and target machines.
- Data rights, font licences and model/dictionary licences are documented before any fixture or artifact is committed or redistributed.
- No general accuracy, language, speed or confidence claim is published without evidence for the exact released build and declared domain.
