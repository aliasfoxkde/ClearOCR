# Browser PDF fixture

`synthetic-two-page.pdf` was generated locally with ReportLab 4.4.10. It contains
synthetic text only: page 1 is a single line; page 2 has a two-column layout
(left and right columns at distinct x positions), multiple lines per column, and
a Unicode line. It contains no private or externally sourced document content
and is included under the repository's MIT license.

`empty-text-layer.pdf` was also generated locally with ReportLab 4.4.10. It is a
single image-only page (vector graphics, no text operators), so PDF.js yields an
empty text layer. It verifies that embedded-text extraction reports "no embedded
text" instead of fabricating OCR output. It contains no private or externally
sourced document content and is included under the repository's MIT license.
