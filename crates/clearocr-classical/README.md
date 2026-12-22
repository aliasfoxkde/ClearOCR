# clearocr-classical

Deterministic CPU-first OCR for clean, high-contrast printed Latin glyphs. The initial recognizer uses Otsu thresholding, 8-connected components, approximate line/space grouping, a fixed 5x7 uppercase/digit template alphabet, and per-glyph abstention.

This is an experimental baseline, not production-grade general OCR. Synthetic template tests do not establish real-world accuracy. See [evaluation criteria](../../docs/knowledge/OCR_EVALUATION.md).
