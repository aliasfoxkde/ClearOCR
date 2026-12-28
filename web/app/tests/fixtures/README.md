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

`mixed-text-and-image.pdf` was generated locally with ReportLab 4.4.10. Page 1
carries a text layer; page 2 is image-only (vector graphics, no text operators).
It verifies per-page handling: extraction finds text on page 1 and reports "no
embedded text" on page 2. It contains no private or externally sourced document
content and is included under the repository's MIT license.

`encrypted-password.pdf` was generated locally from a ReportLab base page and
encrypted with qpdf (AES-256, user password `testuserpass`). It verifies that a
password-protected PDF surfaces a clear, stable message instead of crashing or
opening a workbench. The password is a synthetic test value, not a secret. It
contains no private or externally sourced document content and is included under
the repository's MIT license.
