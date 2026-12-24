# ADR-0006 — First-Class PDF Support

- **Status:** Accepted for implementation planning
- **Date:** 2026-12-23
- **Related:** P11, APP-005/006/007/008/009/011/013/014/017/018; [PDF research](../knowledge/PDF_SUPPORT_RESEARCH.md); [PDF architecture](../planning/PDF_SUPPORT_ARCHITECTURE.md)

## Context

ClearOCR's product specification calls for multi-page PDF import, page-level OCR and searchable-PDF export, but the input matrix still treats PDF as a later separately gated feature. A PDF path must handle digitally generated PDFs and scanned/image-only PDFs, preserve page geometry, work locally in browser and native targets, and not create a second OCR implementation.

The existing core contract stores OCR geometry in source raster pixels and is versioned at schema v1. The current browser page is a static interface preview. Native PP-OCRv6 inference code exists as a prototype under clearocr-model, but the shared clearocr-app service still calls the classical recognizer; inference and model acquisition are not a production engine integration.

## Decision

1. **PDF is a first-class v1 input**, including multi-page documents, page selection/ranges, page-level progress and partial failure.
2. **Browser/PWA uses Mozilla PDF.js** display APIs and a self-hosted worker. Pin the exact version and lockfile; do not use a runtime CDN.
3. **Native adapters use PDFium via pdfium-render** in a new optional clearocr-pdf crate. Pin wrapper and PDFium runtime independently. Package the dynamic library and notices in Windows/Linux distributions; do not fetch native binaries at runtime.
4. **Both adapters produce the same format-neutral page input** for clearocr-app and the same versioned OcrDocument output. PDF parser types do not cross the core domain boundary.
5. **Embedded PDF text is a distinct extraction source**, not an OCR engine result. It must have explicit provenance and no fabricated confidence. Support per-page selection between text extraction and OCR for mixed documents.
6. **PDF geometry is mapped, not guessed.** Add typed source-page metadata and a reversible transform between raster pixels and PDF points; bump the shared schema when serialized contract changes and preserve v1 compatibility.
7. **Searchable PDF export follows** recognition, page geometry, review/editing and text provenance. Export a new file; do not mutate the original; disclose digital-signature invalidation.
8. All processing is local by default, bounded by bytes/pages/pixels/time/memory, and cancellable. No PDF JavaScript/actions, URL fetches or attachment extraction.

## Why this choice

PDF.js is designed for browser PDF parsing/rendering and has a separate display API and worker. It avoids loading a second PDF runtime into browser WASM and keeps PWA dependencies self-hosted. PDFium is a mature native renderer with Rust bindings for rendering and text extraction. Runtime dynamic linking isolates native binary distribution from the Rust wrapper.

The split is intentional: UI and OCR algorithm remain shared while platform-specific PDF adapters own PDF parsing/rasterization. Pixel-identical rendering is not required; geometry mapping and output parity are.

## Alternatives considered

| Option | Decision |
|---|---|
| PDF.js for web + PDFium for native | Selected: platform-native strengths, local processing, thin adapters |
| PDFium WASM everywhere | Rejected for first implementation: duplicate browser runtime/heap complexity; PDF.js already provides browser path |
| lopdf alone | Rejected for rendering: parser/object manipulation is not a full page rasterizer |
| MuPDF | Not selected: no demonstrated need outweighs separate licensing/binary review |
| Apache PDFBox | Not selected: introduces JVM runtime and separate service boundary |
| Remote/cloud PDF conversion | Rejected: conflicts with local-first privacy |

## Consequences

- Add a shared document/page abstraction and typed PDF source metadata.
- Add clearocr-pdf and native PDFium runtime packaging.
- Add self-hosted PDF.js and worker assets to the production Vite app.
- Extend CLI/HTTP/MCP contracts for bounded multi-page documents.
- Add password, encrypted file, malformed structure, page-count and memory behavior.
- Maintain independent native/browser PDF adapter tests plus cross-adapter result/geometry tests.
- Update third-party notices/SBOM for PDF.js, pdfium-render, PDFium and selected binary distribution dependencies.
- PDF input can be in v1; searchable PDF export remains a later v1 gate.
- No claim of PDF support is valid until both browser and native acceptance matrices pass.
