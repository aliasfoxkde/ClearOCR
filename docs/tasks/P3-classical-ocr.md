# P3 — Classical Segmentation and Glyph Recognition

## OCR-001 — Golden corpus and provenance
- Priority: P0 · Complexity: M · Dependencies: FND-002
- Create manifest with image hash, source, license, split, text ground truth, font/size/quality labels and expected scope. Separate train/template, validation and test data.
- Acceptance: no test leakage; every sample has provenance and transcription review status.

## OCR-002 — Connected components
- Priority: P1 · Complexity: L · Dependencies: IMG-003
- Implement binary mask labeling, bounding boxes, area, centroid, aspect ratio and holes; test touching/noisy glyph cases.
- Acceptance: deterministic component map and diagnostics on fixtures.

## OCR-003 — Line and word segmentation
- Priority: P1 · Complexity: L · Dependencies: OCR-002
- Implement projection profiles and component grouping; support line ordering and whitespace inference; preserve geometry.
- Acceptance: segmentation metrics and failure visualizations on corpus.

## OCR-004 — Glyph normalization and features
- Priority: P1 · Complexity: L · Dependencies: OCR-003
- Normalize glyph crops; extract interpretable features (bitmap, projections, contours, aspect ratio, holes, component count); version feature representation.
- Acceptance: stable features with unit tests and golden fixtures.

## OCR-005 — Recognition and abstention
- Priority: P0 · Complexity: L · Dependencies: OCR-004
- Implement constrained template/feature matching; expose top candidates and score margins; define unknown/ambiguous result; never force a character.
- Acceptance: false acceptance measured; unsupported glyphs abstain; deterministic results reproducible.

## OCR-006 — Evaluation harness
- Priority: P1 · Complexity: M · Dependencies: OCR-001, OCR-005
- Compute CER/WER with documented Unicode normalization and edit-distance policy; add segmentation metrics; report per-domain slices.
- Acceptance: reproducible JSON/CSV report and fixed baseline.
