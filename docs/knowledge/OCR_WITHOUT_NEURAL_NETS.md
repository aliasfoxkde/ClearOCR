# OCR Without Neural Nets (arXiv 2612.47867) — External Reference

**Status:** external research reference; not an approved change to the deterministic path
**Reviewed:** 2026-12-31
**Scope:** techniques from a published non-neural OCR system that could inform ClearOCR's deterministic fast path and evaluation methodology

## Summary

"OCR Without Neural Nets" (Ye et al., arXiv 2612.47867, published 2026-12-30; reference implementation `YesianRohn/ocr-without-neural-nets`, 797 lines of Python across six files) is a complete classical OCR pipeline: detection, segmentation, feature extraction, a closed-form ridge-regression classifier trained only on synthetic font glyphs, and dynamic-programming decoding. It uses no neural networks, no gradient descent, no dictionaries and no language models at inference.

Headline results (native Python, 9,143 inputs across 35 tasks): it beats Tesseract on 16 of 35 tasks but Tesseract leads overall by 2.87 points (23.50 vs 20.63). The largest win is ICDAR 2013 (33.07 vs 11.90); the largest loss is English page OCR (37.04 vs 65.88). The authors frame the value as an *explicit, traceable model* rather than accuracy parity.

This result independently validates ClearOCR's routing decision: a classical path cannot be a general-purpose recognizer on complex pages, so the deterministic path must stay a bounded fast path with abstention and a neural fallback (ADR-0005, selective router).

## Pipeline analysis

### 1. Detection (`detect.py`, 214 lines)

Two paths selected by page regularity:

- **Regular documents (`_page`):** Otsu binarization, morphological opening, connected-component filtering, then projection-profile row bands. Multiple cumulative ink-coverage gates reject non-document images (dark/bright pixel fraction ≥ 0.44, ink mean in (0.002, 0.34), component coverage ≥ 0.58, line coverage ≥ 0.71, mean line aspect ≥ 18). Word splitting uses a 30th-percentile gap estimate with bounded spacing.
- **Scene text (`_groups`):** local contrast (blur difference) plus morphological-gradient thresholding at two scales, then left-to-right grouping of components by height/baseline similarity using a spatial bin index. A quality gate (`_quality`) rejects textured backgrounds and inverted-text halos via foreground/background contrast separation, margin-halo checks and tall-component coverage.

### 2. Segmentation (`crop.py` 112 lines, `read.py` pieces/graph)

- **Multiple threshold variants** (`variants`): global Otsu (polarity chosen by a quality score), blackhat/tophat local contrast, a narrow band around the Otsu threshold, and the inverted mask; deduplicated by shape and pixel difference.
- **Noise cleaning** (`_clean`): connected-component rules on area, border contact and aspect.
- **Skew correction** (`_straighten`): projection-energy maximization over ±20° in 2° steps; accepted only if energy improves ≥ 4%.
- **Unstick** (`unstick`): two mechanisms for touching characters — (a) split overlapping components by nearest-centroid assignment when horizontal projections overlap and gaps are ≤ 0; (b) shear-warp at slant angles in ±0.34 (0.085 steps), accepted if projection energy improves ≥ 4.8%.
- **Valley segmentation** (`pieces`): cut candidates from `bridges + 0.18·(projection)` local minima below height-relative thresholds, with minimum spacing; very wide spans are cut into an estimated character count by cost-minimizing positions.
- **Candidate-span graph** (`graph`): every plausible span (≤ 6 parts ahead, width ≤ 1.44·h, gap ≤ 0.29·h) becomes a graph edge carrying a penalty (excess gap, bridge overlap), geometry (w/h, h/h, vertical center) and glyph features.

### 3. Feature extraction (`glyph.py`, 27 lines)

Aspect-ratio-aware tiling into a 5×grid tile (grid = 6 for Latin, 8 for dense alphabets), Gaussian blur, Sobel gradients pooled into **8 directions** (±x, ±y, ±diagonal, ±anti-diagonal) at grid resolution, plus foreground density at (grid+4)². Both parts L2-normalized and concatenated with fixed weights (0.88 gradients, 0.475 density). Dimensionality: 388 for Latin (6²·8 + 10²), 656 for Han (8²·8 + 12²). One extractor serves all scripts.

### 4. Classifier (`train.py`, 114 lines)

- **Training data:** 269,624 synthetic glyphs rendered from fonts only (Latin: 78 classes × 44 font/size combos × 20 samples = 68,640; Han: 6,878 classes × 9 fonts × 2 = 123,804; extended Latin: 227 × 17 × 20 = 77,180). Augmentation in code: scale 0.35–2.0, rotation N(0, 3.6°), shear ±0.14, Gaussian blur, threshold, 13% dilation.
- **Model:** ridge regression (regularized least squares, λ = 1.4 on the Gram diagonal) — closed-form linear algebra, no iterative optimization.
- **Large alphabets (> 1000 classes):** the linear solution shortlists 12 candidates, then template matching (cosine similarity against packed uint8 prototypes) plus a geometry penalty (aspect/baseline mismatch from per-class font-metric medians) and a linear-score bonus.
- **Small alphabets (Latin, 78 classes):** RBF kernel features — `exp(10·(match − 1))` against unit-normalized prototypes with ridge-fitted kernel weights; score = max similarity + kernel bonus + linear bonus − geometry penalties.

### 5. Decoding (`read.py` decode)

**Joint segmentation and classification via dynamic programming.** Each graph edge is a candidate character span; `dp[j] = max over edges (i, j) of dp[i] + best_score − transition_cost − penalty`. No post-hoc text substitution, no dictionary. For small alphabets, a post-decode style pass estimates a likely font per position from the other glyphs' features and boosts matching styles (+0.30), plus character-type priors (digit/upper/lower balance). Confidence is the mean quality of chosen edges, penalized by edge-density noise; the README states explicitly that the similarity score "is not calibrated as a probability."

### 6. Assembly and refinement (`ocr.py`, 174 lines)

- **Refine loop:** weak candidates (score < 0.84 Latin / 0.966 Han) are retried by resampling the **original grayscale** (not the binary mask): unsharp mask (1.58·src − 0.58·blur), Otsu, optional narrow threshold, optional unstick. A retry is accepted only if quality improves by a margin AND the text length is preserved (≥ 0.68× original).
- **Word splitting:** gap-percentile estimate with bounded spacing.
- **Script detection:** decode the three largest lines, count CJK characters at confidence > 0.84.
- **Deskew:** projection energy over ±6° in 0.5° steps plus 0.1° refinement; requires ≥ 5.5% improvement.
- **Line acceptance:** score cutoff (0.36/0.57 Latin) plus a requirement that the text contain an alphanumeric character.

## Comparison with ClearOCR's current deterministic path

`crates/clearocr-classical` (1,408 lines) today: fixed 5×7 binary template alphabet (62 characters), Hamming-distance matching, Otsu thresholding, connected components, line grouping, greedy single-valley wide-component splitting (recursive, depth ≤ 3), threshold 0.66, explicit abstention.

| Dimension | ClearOCR classical | OCR Without Neural Nets |
| --- | --- | --- |
| Alphabet | 62 hand-authored 5×7 templates | 78 Latin classes fitted from 44 fonts |
| Features | 35-bit binary pattern | 388-d gradient histogram + density |
| Binarization | single Otsu | 5 variants + quality selection |
| Skew | none | projection-energy deskew (±20°, ±6°) |
| Touching glyphs | greedy valley split, depth ≤ 3 | centroid split + shear unstick + graph alternatives |
| Decoding | per-component independent | DP joint segmentation + classification |
| Confidence | template similarity, uncalibrated | edge quality + noise penalty, explicitly uncalibrated |
| Weak-candidate retry | none | grayscale resample + unsharp + unstick, length-preserving |
| Training data | none (hand-authored) | 269,624 synthetic font glyphs |
| Fitted artifact | none | ridge weights + prototypes (npz) |

## Techniques ClearOCR could adopt

Ranked by value-to-effort for the deterministic fast path. All are algorithmic; none requires copying code (see licensing below).

1. **Multi-variant thresholding with quality selection** (low effort). Replace the single Otsu with global/local/narrow/inverted variants scored by an ink-distribution quality function. Directly improves robustness on uneven lighting and texture — a documented risk in [CLASSICAL_OCR.md](CLASSICAL_OCR.md).
2. **Projection-energy deskew** (low effort). The ±20°/2° coarse-plus-refine scheme is simple, deterministic and addresses the skew risk. Gate on an energy-improvement margin so clean inputs are untouched.
3. **Unstick for touching characters** (medium effort). Centroid-split plus shear-warp separation targets the "touching glyphs" risk that ClearOCR's greedy valley split handles poorly. The energy-improvement gate keeps it from firing on clean text.
4. **Bridge-aware valley segmentation with alternative splits** (medium effort). ClearOCR's `split_wide_component` picks a single minimum-projection column; a bridges+projection valley cost with local minima, spacing constraints and multi-cut for wide spans is strictly better and still deterministic.
5. **Refinement loop for weak candidates** (medium effort). Resampling the original grayscale with unsharp masking when confidence is low, accepting only on quality improvement plus length preservation, fits ClearOCR's abstain-or-route-to-neural design: it recovers fast-path acceptances before they become false positives.
6. **Line/word acceptance scoring with an alphanumeric requirement** (low effort). A cheap false-fast-path guard consistent with the router calibration work (APP-024).
7. **DP joint segmentation + classification** (high effort). The graph-plus-DP decode is the strongest single idea: it considers alternative segmentations jointly with classification scores instead of greedily committing. Well-scoped in Rust (edge list + DP over positions), but a larger change to the recognition core.
8. **Richer glyph features** (medium-high effort). 8-direction gradient histograms plus density would replace the 35-bit binary pattern. Requires re-deriving templates or a fitted classifier; the features themselves are deterministic.
9. **Ridge-regression classifier on synthetic font glyphs** (product decision). Closed-form least squares is deterministic and non-neural, and font-only training data is license-clean and reproducible. But it adds a training pipeline and a fitted-weights artifact, moving the fast path from hand-authored templates to fitted weights. This is compatible with the "deterministic, non-neural" constraint but changes what the fast path *is*; it belongs in an ADR discussion, not a unilateral change.

## Evaluation-methodology lessons

The project's reproducibility record ([results/metadata.json](https://github.com/YesianRohn/ocr-without-neural-nets/blob/main/results/metadata.json)) is worth mirroring in ClearOCR's benchmark protocol ([OCR_EVALUATION.md](OCR_EVALUATION.md)):

- **SHA-256 pinning of inputs, predictions and the public scorer script**, plus a leaderboard snapshot commit. ClearOCR freezes corpus manifests and hashes; extend this to scorer and prediction artifacts.
- **Development runs recorded separately** from reported results (`results/development.csv`), so tuning is auditable.
- **Cross-platform determinism smoke test:** 36 samples on Windows produced identical predictions to Linux. ClearOCR should add an equivalent cross-adapter/cross-platform parity check (the P13-015 byte-locked fixtures are the precedent).
- **Record worker count, platform and dependency versions** in run metadata.
- **Report every task even when the alphabet is incomplete**, and state the overall result honestly (Tesseract led overall). ClearOCR's fast-path reporting should likewise include abstention and fallback slices, not only best-case accuracy.
- **Uncalibrated scores are labeled as such.** Their "similarity is not a probability" matches ClearOCR's constraint that confidence is not probability unless calibrated.

## Not applicable / out of scope

- **Han and extended-CJK banks** (6,878 + 227 classes): ClearOCR's scope is constrained clean printed Latin.
- **Pyodide browser demo:** ClearOCR already has a WASM binding and web worker path.
- **"Challenge Tesseract" framing:** ClearOCR's deterministic path is a bounded fast path with abstention and neural fallback, not a general-purpose OCR competitor. Their own numbers (English page OCR 37.04 vs 65.88) confirm the classical ceiling.
- **Code copying:** the reference repository has **no license file** (GitHub API reports none; all rights reserved by default). Only the published methods and ideas may inform ClearOCR; no code, weights, glyph templates or fixtures may be copied into this repository. Any future implementation must be independently written in Rust and cite the paper.

## Sources

- Paper: https://arxiv.org/abs/2612.47867 (abstract fetched 2026-12-31)
- Reference implementation: https://github.com/YesianRohn/ocr-without-neural-nets (README, `detect.py`, `crop.py`, `glyph.py`, `read.py`, `train.py`, `ocr.py`, `results/metadata.json` read 2026-12-31)
- Evaluation dataset: https://huggingface.co/datasets/Yesianrohn/OpenOCRv2-Eval
- Browser demo: https://huggingface.co/spaces/Yesianrohn/ocr-without-neural-nets
- ClearOCR classical path: `crates/clearocr-classical/src/lib.rs`
- ClearOCR evaluation methodology: [OCR_EVALUATION.md](OCR_EVALUATION.md)
- ClearOCR classical scope: [CLASSICAL_OCR.md](CLASSICAL_OCR.md)

## Change log

- 2026-12-31: Initial review of arXiv 2612.47867 and the reference implementation for deterministic-path and evaluation insights.