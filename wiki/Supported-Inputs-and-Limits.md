# Supported Inputs and Limits

The decoder targets PNG, JPEG, BMP, TIFF, and WebP raster images. CLI and HTTP apply a 12 MiB input/decoded-image bound; HTTP also limits the encoded request body.

## Recognition scope
The current deterministic recognizer is an experimental fixed 5×7 template baseline for clean, high-contrast printed uppercase Latin letters and digits. It uses connected components and simple line grouping.

## Not supported or not validated
- Handwriting, cursive, lowercase distinctions, broad punctuation, detached marks, or touching glyphs.
- Arbitrary fonts, stylized text, multilingual scripts, or general documents.
- Tables, columns, forms, reading-order inference, or document structure.
- Skewed, blurred, noisy, low-resolution, or photographed documents.

Template similarity is not a calibrated probability. A positive acceptance flag is not a guarantee of correctness. Evaluation must report CER, WER, exact-line accuracy, false acceptance, and abstention on a representative corpus.
