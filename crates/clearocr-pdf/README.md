# clearocr-pdf

Optional native PDFium adapter. It accepts bounded in-memory PDF bytes, exposes
PDFium page text as embedded text without OCR confidence, and renders bounded
RGBA pages with the shared PDF source geometry contract.

The application must pass an explicit PDFium shared-library path to
`PdfiumRuntime::bind`. The crate does not search arbitrary directories, bundle a
PDFium binary, or download one. Windows/Linux runtime packaging and clean-install
validation are separate release gates and are not complete.

Limits currently enforced by this adapter: 64 MiB input, 500 pages, 36–600 DPI,
12,000 pixels per rendered side, and 16 million rendered pixels. PDFium calls
remain serialized by `pdfium-render`'s `thread_safe` feature.
