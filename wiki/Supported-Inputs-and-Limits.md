# Supported Inputs and Limits

The current decoder targets PNG, JPEG, BMP, TIFF, and WebP raster images. CLI and HTTP apply a 12 MiB input/decoded-image bound; HTTP also limits the encoded request body.

**PDF:** the browser PDF workbench is implemented. Self-hosted PDF.js opens local files up to 64 MiB and 500 pages, allows page navigation and page-range selection, renders selected pages to bounded rasters for OCR, and separately extracts embedded text with explicit provenance. A native PDFium adapter (`clearocr-pdf`) exists for Linux; Windows validation and representative real-world PDF acceptance remain open. The limits are initial safeguards, not a release validation result.

## Recognition scope
The current deterministic recognizer is an experimental fixed 5×7 template baseline for clean, high-contrast printed Latin letters (upper and lower case) and digits. It uses connected components, overlap-based line grouping and touching-glyph valley splitting. In the web app it runs on-device through a self-hosted WASM worker with cancellation and a synchronized review overlay.

## Not supported or not validated
- Native PDFium PDF-to-OCR on Windows (Linux validated); representative real-world PDF acceptance testing.
- Handwriting, cursive, confusable glyph shapes in arbitrary fonts (e.g. l/I/1, O/0), broad punctuation, detached marks, or touching glyphs.
- Arbitrary fonts, stylized text, multilingual scripts, or general documents.
- Tables, columns, forms, reading-order inference, or document structure.
- Skewed, blurred, noisy, low-resolution, or photographed documents.

Template similarity is not a calibrated probability. A positive acceptance flag is not a guarantee of correctness. Evaluation must report CER, WER, exact-line accuracy, false acceptance, and abstention on a representative corpus.


## Engine evaluation and model lifecycle

- Deterministic fast-path improvements are planned; the current 5×7 templates remain narrow and experimental.
- Pure-Rust Tesseract LSTM ports and `ocrs` are under evaluation, not integrated.
- PP-OCRv6 Small neural engine is integrated into the application service behind the `inference` feature (opt-in, explicit checksum-verified model acquisition, never automatic). Real-world accuracy validation is gated on a licensed Tier-C corpus; synthetic-corpus results are not production accuracy claims.
- Scores are not calibrated probabilities. No general accuracy or language claim is made without a representative licensed corpus.
