# Supported Inputs and Limits

The current decoder targets PNG, JPEG, BMP, TIFF, and WebP raster images. CLI and HTTP apply a 12 MiB input/decoded-image bound; HTTP also limits the encoded request body.

**PDF:** browser inspection is experimental. Self-hosted PDF.js opens local files up to 64 MiB and 500 pages, allows page navigation, renders a selected preview capped at 2 MP, and separately extracts embedded text. PDF-to-OCR, native PDFium, exact source-box mapping and representative acceptance remain planned. The limits are initial browser safeguards, not a release validation result.

## Recognition scope
The current deterministic recognizer is an experimental fixed 5×7 template baseline for clean, high-contrast printed Latin letters (upper and lower case) and digits. It uses connected components, overlap-based line grouping and touching-glyph valley splitting. In the web app it runs on-device through a self-hosted WASM worker with cancellation and a synchronized review overlay.

## Not supported or not validated
- PDF-to-OCR workflow in the current build; the browser inspection slice is experimental and PDF pages are not connected to OCR.
- Handwriting, cursive, lowercase distinctions, broad punctuation, detached marks, or touching glyphs.
- Arbitrary fonts, stylized text, multilingual scripts, or general documents.
- Tables, columns, forms, reading-order inference, or document structure.
- Skewed, blurred, noisy, low-resolution, or photographed documents.

Template similarity is not a calibrated probability. A positive acceptance flag is not a guarantee of correctness. Evaluation must report CER, WER, exact-line accuracy, false acceptance, and abstention on a representative corpus.


## Engine evaluation and model lifecycle

- Deterministic fast-path improvements are planned; the current 5×7 templates remain narrow and experimental.
- Pure-Rust Tesseract LSTM ports and `ocrs` are under evaluation, not integrated.
- PP-OCRv6 Small is a native inference prototype, not connected to the application service. Explicit checksum-verified model acquisition transport is available, but inference integration and quality/runtime/licensing gates remain open.
- Scores are not calibrated probabilities. No general accuracy or language claim is made without a representative licensed corpus.
