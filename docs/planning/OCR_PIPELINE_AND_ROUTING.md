# OCR Pipeline and Confidence-Gated Routing

**Status:** Target architecture for implementation. No routing policy or engine selection is production-ready until corpus gates pass.

## Goal

Make the common, clean case fast without pretending the current template recognizer is general OCR. Escalate only uncertain regions, retain source geometry and provenance, and abstain rather than emit confident-looking guesses.

The same orchestration belongs in `clearocr-app`. CLI, HTTP, MCP, WASM, web and desktop remain adapters.

## Pipeline

1. **Source selection**
   - For PDF pages, first offer trusted embedded-text extraction as a distinct source.
   - If a page is image-only, has missing/invalid text mappings, or the user explicitly requests OCR, use the OCR pipeline.
   - Never attach OCR confidence to embedded PDF text. Preserve source and text provenance.

2. **Bounded preflight and diagnostics**
   - Validate bytes, dimensions, decoded pixels, PDF page geometry, memory and time before expensive work.
   - Measure usable signals such as resolution/text scale, skew, contrast, foreground density, blur and background variation.
   - Diagnostics guide preprocessing and routing. They are not document classifications or accuracy guarantees.

3. **Deterministic fast path**
   - Use inexpensive grayscale/normalization and select a small number of preprocessing candidates from the diagnostics.
   - Evaluate global thresholding (including Otsu) and local/adaptive thresholding only where image conditions warrant it.
   - Apply morphology/noise removal/deskew only when diagnostics indicate a likely benefit and a bounded transform preserves source coordinates.
   - Improve line and word grouping using connected-component geometry, horizontal/vertical projection profiles, baselines, spacing and line-height statistics.
   - Add bounded split/merge hypotheses for touching or fragmented glyphs; keep alternatives where evidence is ambiguous.
   - Improve glyph normalization and interpretable features (aspect ratio, holes, projections, contours/stroke structure, component count and normalized bitmap features). Use a small, versioned feature/template library rather than unbounded hand-coded exceptions.
   - Apply format/domain checks only when the caller supplies a profile or the text clearly matches a constrained field. Never rewrite arbitrary names, IDs, serials or numbers to fit a dictionary.
   - The existing 5×7 recognizer remains a specialist sub-path until broader corpus evidence expands its scope.

4. **Confidence gate**
   - Score the region result, not just individual glyph similarity.
   - Use available signals: best-vs-next candidate margin, segmentation stability, region/image quality, baseline/line geometry consistency, lexical or field-pattern checks (when explicitly enabled), model score and engine disagreement.
   - Preserve raw engine scores and their semantics. Tesseract, PP-OCR and template scores are not directly comparable.
   - Engine agreement can be correlated and is not independent proof of correctness.
   - A score becomes a probability only after calibration against held-out labelled data and publication of the calibration version/domain.

5. **Selective fallback**
   - Route unresolved regions to the selected general CPU LSTM engine (evaluate `tesseract-core` and `tesseroxide`; compare `ocrs` as a learned Rust alternative).
   - Route regions outside its supported language/script/layout or quality envelope to the configured PP-OCRv6 provider when installed and validated.
   - Preserve the option to skip model fallback and abstain. Never download a model silently.
   - Prefer region/crop fallback when reliable geometry exists. If an engine requires a page-level pass, limit reprocessing to the relevant page and keep output separate until reconciliation.
   - Do not run every engine over every page by default.

6. **Reconcile and review**
   - Retain competing hypotheses and route provenance.
   - Emit accepted, uncertain, rejected and edited states; review is explicit and edits survive reruns.
   - Return page/region-level failures without discarding successful pages.

## Confidence and routing contract

Extend the versioned result contract without changing schema-v1 meanings. Bundle changes with the PDF source/geometry migration where possible to avoid repeated schema churn.

Each recognized region should be able to carry:
- raw candidate text and user-edited text separately;
- engine ID/version, model ID/revision/hash and runtime/config identity;
- raw score plus score type/semantics (not an anonymous `confidence` float);
- confidence features used by the router and a calibration ID/version when calibrated;
- segmentation/preprocessing path and source-to-region geometry transform;
- ordered engine attempts, selected result, route reason and fallback/abstention reason;
- acceptance state and review/edit provenance.

Keep tensors, sessions, image buffers, runtime handles and large model data outside domain/result objects.

## Calibration and acceptance policy

- Split the corpus into development, validation and held-out test sets by source/document family; do not allow near-duplicate synthetic pages to leak across splits.
- Tune preprocessing, router features and thresholds on validation only.
- Report the risk/coverage curve: how much text the fast path accepts at each measured false-acceptance rate.
- Report false fast-path acceptance independently from fallback rate and abstention rate.
- Set release thresholds before final test evaluation. Do not invent a universal confidence cutoff or reuse a synthetic-only percentage as a production target.
- Slice results by language/script, font/size, document type, DPI/text scale, skew, blur, contrast, noise, compression and layout.
- Recalibrate after material engine/model/preprocessing/version changes.

## Required benchmarks

Compare deterministic-only, each candidate fallback alone, deterministic + selected fallback, and full routing with model fallback enabled/disabled.

Metrics: CER, WER, exact-line accuracy, detection recall/IoU, false fast-path acceptance, accepted coverage, fallback and abstention rates, cold-start/steady-state latency, peak memory, WASM artifact/memory and page throughput.

All engines must consume the same immutable fixtures and return source-coordinate geometry. Preserve raw outputs, scoring scripts, corpus manifest/hashes, toolchain/runtime versions and command lines.

## Safety and privacy

- Default to local processing; do not add a cloud fallback.
- Model acquisition is explicit, bounded, hash-verified and cancellable.
- No user document or recognized content is logged or uploaded.
- All preprocessing transforms map back to original raster/PDF coordinates.
- Resource limits apply across decode, preprocess, segmentation, model inference and export.
