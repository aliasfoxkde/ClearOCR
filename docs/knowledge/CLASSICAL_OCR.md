# Classical OCR Methods and Scope

Classical OCR is feasible when the domain is constrained. It is not a substitute for a general-purpose recognizer across arbitrary fonts, scripts, handwriting and image conditions.

Candidate pipeline:
1. Decode and normalize input.
2. Estimate background/foreground and threshold.
3. Deskew and remove noise only when validated.
4. Label connected components.
5. Group components into lines and words.
6. Normalize glyph crops to canonical dimensions.
7. Extract interpretable features: projections, contours, aspect ratio, holes, component count and bitmap similarity.
8. Compare against known templates or a constrained classifier.
9. Use score margins and rejection thresholds; preserve alternatives and geometry.

Risks: touching glyphs, broken strokes, font variation, anti-aliasing, punctuation, kerning, ligatures, low resolution and background texture. Each must be represented in evaluation slices. A VAE is not a prerequisite for deterministic OCR and would introduce a learned representation; it should be considered only as a separately evaluated research experiment, not assumed to be a deterministic simplifier.

External reference: [OCR Without Neural Nets (arXiv 2612.47867)](OCR_WITHOUT_NEURAL_NETS.md) reviews a published 797-line classical pipeline (multi-variant thresholding, projection-energy deskew, shear unstick, bridge-aware valley segmentation, DP joint decode, ridge-regression classifier on synthetic font glyphs) and ranks which techniques ClearOCR could adopt for this fast path.
