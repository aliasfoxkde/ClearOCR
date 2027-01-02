# FusionCore OCR Audit — External Reference

**Status:** external research reference; not an approved change to the deterministic path
**Reviewed:** 2027-01-01
**Scope:** techniques from a multi-engine Rust OCR codebase (`/nas/Temp/repos/fusioncore-ocr-src/`) that could inform ClearOCR's deterministic fast path, routing, and evaluation methodology

## Summary

FusionCore is a multi-engine Rust OCR system (9 crates: `fusion-ocr-core`, `-preprocess`, `-router`, `-backends`, `-document`, `-storage`, `-vlm`, `-ffi`, `-cli`). It orchestrates several recognition backends (PP-OCRv6, Tesseract, Windows OCR, UVDoc, TroCR, DBNet, CTC) behind a shared router with confidence arbitration, adaptive preprocessing, and a pixel-level line-style classifier. It is **not** deterministic-first and **not** a ClearOCR candidate for integration; its value here is as a source of concrete, testable techniques for the deterministic path and the routing/abstention layer.

Headline relevance: FusionCore independently converges on the same routing philosophy ClearOCR adopted (ADR-0005, selective router) — a bounded classical/fast path with explicit uncertainty signals and a neural fallback — and it implements several preprocessing and arbitration techniques ClearOCR has not yet built.

## Pipeline analysis (verified file/symbol references)

### 1. Adaptive binarization (`fusion-ocr-preprocess/src/binarize.rs`)

- `otsu_threshold(gray)` (line 21): global Otsu minimizing intra-class variance — the same technique ClearOCR uses.
- `sauvola_binarize(gray, window, k)` (line 74): fast integral-image Sauvola adaptive thresholding, Tesseract-inspired. Test `sauvola_handles_lighting_gradient` (line 171) demonstrates it survives a lighting gradient that breaks global Otsu.
- `to_dark_on_light(img)` (line 128): polarity normalization.

**Relevance:** ClearOCR's deterministic path uses only global Otsu (`otsu_threshold` in `clearocr-classical`). Uneven/photographed lighting is a known failure class. Sauvola is a deterministic, dependency-free fix (<10 ms, pure Rust).

### 2. Deskew (`fusion-ocr-preprocess/src/deskew.rs`)

- `estimate_text_angle(bin_gray, max_abs_deg)` (line 7): coarse-to-fine search maximizing horizontal projection-profile variance.
- `rotate_gray` (93), `rotate_image` (135), `rotate_expand` (204), `rotate_quarter` (249).

**Relevance:** ClearOCR has zero rotation tolerance; skewed input degrades component grouping. A projection-variance deskew is deterministic and testable.

### 3. Segmentation (`fusion-ocr-preprocess/src/segment.rs`)

- `xy_cut_blocks(bin_gray, min_gap_px, max_depth)` (line 35): recursive XY-cut, vertical-gutter-first, for multi-column layouts.
- `segment_lines_projection(bin_gray, min_line_height)` (line 139): projection line segmentation over XY-cut blocks.

**Relevance:** ClearOCR uses connected components + overlap-based line grouping; it does not handle multi-column layouts. XY-cut is a deterministic layout technique, but it changes reading order and needs corpus evidence.

### 4. Pixel-level style classifier (`fusion-ocr-router/src/classifier.rs`)

- `LineStyleClassifier` (line 16), `StylePrediction` (line 5) with `stroke_variance` (8) and `baseline_jitter` (9).
- `classify(line_bin)` (line 24): zero-model, per-line measurement of per-column ink run count, baseline positions, and total ink.

**Relevance:** This is exactly ClearOCR's "dynamic rung" routing concept — a cheap pixel-level signal that routes between the deterministic template path and the neural path, with no extra model. High value, low cost.

### 5. Confidence arbitration and abstention (`fusion-ocr-router/src/arbitrate.rs`)

- `explained_confidence(out, width, height)` (line 28): confidence discounted by how much of the crop the reading explains.
- `is_suspicious(out, width, height)` (line 34): flags low-confidence or under-explained readings.
- `script_fit(out, script, width, height)` (line 43): key insight (line 41) — "a recognizer run on the wrong script still returns its own letters with fair confidence," so cross-engine agreement is required, not just confidence.
- `merge_readings(...)` (line 80): merges word-by-word when two engines agree; outright winner otherwise, with a confidence-lead requirement for disagreement (hallucination guard).

**Relevance:** ClearOCR's confidence gating can adopt the "explained confidence" and "script fit" ideas as stronger routing/abstention triggers. The wrong-script insight is directly applicable to ClearOCR's Latin-only deterministic path meeting non-Latin input.

### 6. Confidence-gated spell correction (`fusion-ocr-router/src/postprocess.rs`)

- FNV-1a 1-delete SymSpell index (`u64 -> Vec<u32>`); 55k+ words in ~6 MB RAM (lines 5–14).
- `ConfidenceSpellCorrector` with `with_builtin_vocab` (66), `add_words` (120), `add_frequency_list` (130).

**Relevance:** A deterministic post-processing step that catches template mismatches without a neural model. Requires a licensed lexicon; ClearOCR's deterministic path would need a Latin-only, license-clean word list.

### 7. Detection (`fusion-ocr-backends/src/dbnet.rs`)

- `unclip_quad(quad, unclip_ratio)` (line 9): DBNet-style outward expansion along the quad's own axes.
- `fit_oriented_quad(points)` (line 33): tight oriented 4-point quad via PCA covariance eigenvectors.
- `extract_quads_from_prob_map(...)` (line 113).

**Relevance:** Low. ClearOCR uses PP-OCRv6's built-in detector for the neural path; the deterministic path uses connected components. PCA quad fitting is only relevant if ClearOCR later needs oriented-text detection.

### 8. Reading order (`fusion-ocr-router/src/fusion.rs`)

- `nms_lines(lines, iou_threshold)` (line 5), `sort_and_merge_lines(...)` (line 21), `sort_xy_columns(...)` (line 26): column-first reading order (left column fully before right).

**Sort-safety audit (ClearOCR):** ClearOCR's reading-order sorts use only `sort_by(f32::total_cmp)` (a total order) and `sort_by_key` (transitive single keys). There is **no** non-transitive comparator, so the panic risk FusionCore's design avoids does not apply to ClearOCR. No action needed.

### 9. Metrics (`fusion-ocr-core/src/metrics.rs`)

- `levenshtein_distance` (2), `character_error_rate` (27), `word_error_rate` (36), `table_cell_f1` (68), `math_normalized_match` (58).

**Relevance:** ClearOCR already has an equivalent scorer (`experiments/paddleocr/corpus/score.py`). FusionCore's `table_cell_f1` and math-normalized match are relevant only if ClearOCR adds table/formula evaluation.

## Prioritized adoption list for ClearOCR

Gated by APP-024 (fast-path upgrades require corpus-matched evidence). Ordered by value/cost:

1. **Sauvola binarization** — fixes the uneven-lighting failure class. Deterministic, <10 ms, dependency-free. Highest value. **Implemented 2027-01-01** as an opt-in `--binarization sauvola` CLI flag (`BinarizationMode` in `clearocr-classical`; Otsu remains the default). Tier-C evidence (`experiments/paddleocr/corpus/tier_c/classical_{otsu,sauvola}_<split>.json`, harness `measure_classical.py`): line recall improves on the held-out split (0.120 → 0.220) and on the low-contrast Nixon fixture (1/10 → 7/10 matched lines), but regresses slightly on development (0.097 → 0.095) and validation (0.056 → 0.048) recall. Exact-line accuracy is 0% under both modes because the 5x7 template alphabet cannot read real fonts; recall is the meaningful signal. Decision: keep Otsu as the default, retain Sauvola as an opt-in for uneven-lighting/low-contrast inputs; revisit if a real-font corpus or template upgrade changes the picture.
2. **Coarse-to-fine deskew** — ClearOCR has zero rotation tolerance. Deterministic, testable.
3. **Line-level doubtful signal** (`is_suspicious` / `explained_confidence`) — stronger routing/abstention trigger than per-glyph acceptance alone.
4. **Pixel-level style classifier** (`LineStyleClassifier`) — the "dynamic rung" routing concept; cheap, no extra model.
5. **XY-cut segmentation** — multi-column layout handling. Needs corpus evidence; changes reading order.
6. **Confidence-gated spell correction** — catches template mismatches without a neural model. Needs a licensed Latin lexicon.
7. **Held-out evaluation discipline** — record the seed, never tune thresholds on held-out data; add per-line `--dump` for CER/WER analysis.

## What ClearOCR should NOT adopt

- **Committed model binaries.** FusionCore commits ONNX artifacts (`fusion-ocr/tools/ppocrv6_det.onnx`, `ppocrv6_rec.onnx`). ClearOCR's rule is explicit checksum-verified acquisition, never committed binaries (AGENTS.md).
- **Multi-engine complexity.** FusionCore orchestrates Tesseract, Windows OCR, UVDoc, TroCR, DBNet, CTC, and a VLM. ClearOCR is deterministic-first with a single optional neural fallback (ADR-0005); adding engines violates the scope boundary.
- **VLM server integration** (`fusion-ocr-vlm`). Out of scope; conflicts with local-only, no-mandatory-cloud constraints.
- **Treating confidence as probability.** FusionCore's arbitration still uses raw confidence; ClearOCR must keep the rule that scores are template similarity, not calibrated probabilities, unless a calibration step is measured.

## Change log

- 2027-01-01: Initial audit of `fusioncore-ocr-src` for deterministic-path and routing techniques; verified file/symbol references; recorded sort-safety audit result.
- 2027-01-01: Sauvola binarization implemented as opt-in (`--binarization sauvola`); Tier-C Otsu-vs-Sauvola measurement recorded above.