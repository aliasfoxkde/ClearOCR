# ClearOCR brand guide

## Identity

ClearOCR should feel precise, calm, technical, and trustworthy. Avoid playful robot imagery, neural-network clichés, gradients used as decoration, and inflated AI language.

## Palette

| Token | Value | Use |
|---|---|---|
| Navy | #14263D | Primary identity, headings, dark surfaces |
| Mint | #36C2A0 | Active state, scan frame, positive verification |
| Slate | #4F6B8A | Secondary text and supporting UI |
| Pale blue | #E5ECF6 | Page background |
| Off-white | #F4F7FB | Surface and document paper |

CSS variables are in brand-tokens.css.

## Typography

Use a system sans-serif stack for UI and a system monospace stack for code or OCR output. Inter is a preferred first choice when already installed, but do not fetch it at runtime. No font binary is bundled: this keeps the application self-contained and avoids redistributing font files before a specific font license and subset are selected.

## Assets

- clearocr-mark.svg: square mark and app icon source.
- clearocr-logo.svg: horizontal logo.
- favicon.svg: scalable favicon.
- social-preview.svg: Open Graph/social preview source.
- brand-tokens.css: reusable palette and typography tokens.

All graphics are editable SVG source. Keep the mark legible at small sizes and retain clear contrast between navy and mint.
