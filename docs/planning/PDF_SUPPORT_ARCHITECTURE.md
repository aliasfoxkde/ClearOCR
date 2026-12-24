# PDF Support Architecture

**Status:** Accepted implementation direction. A bounded browser inspection slice using PDF.js 6.5.438 exists; PDF-to-OCR, shared-service handoff and native PDFium integration remain incomplete.
**Related:** [Product spec](APP_PRODUCT_SPEC.md), [PWA/platform architecture](PWA_AND_PLATFORM_ARCHITECTURE.md), [PDF research](../knowledge/PDF_SUPPORT_RESEARCH.md), [ADR-0006](../decisions/ADR-0006-pdf-support-architecture.md).

## Goals

1. Make PDF a first-class multi-page input in the web app, PWA, CLI, HTTP, MCP and Windows/Linux desktop.
2. Support image-only/scanned PDFs and digitally generated PDFs with a usable text layer.
3. Keep processing local and bounded; never send user documents to a remote renderer or OCR provider.
4. Feed each page into the same OCR engine registry and versioned result contract used by raster images.
5. Preserve the source PDF and reversible page-coordinate transforms.
6. Support reviewed searchable-PDF export as a later gated capability.

## Component boundaries

    Web / PWA
      PDF.js display API + worker
            |
            | bounded page raster + page metadata + transform
            v
    Document/page orchestration ---- Engine registry ---- OCR engines
            ^                                               |
            |                                               v
    Native / CLI / HTTP / MCP                    OcrDocument (shared contract)
      clearocr-pdf + pdfium-render

### Shared document pipeline

Introduce a document-source/page abstraction in existing core/application boundaries. Do not put PDFium types, PDF.js objects, canvas objects or file handles in clearocr-core domain results.

Recommended responsibilities:

- **clearocr-core:** document/page source metadata, page identity/order, normalized page geometry, coordinate transforms, typed source errors and format-neutral contracts.
- **clearocr-app:** import/validate, page selection, job orchestration, page-level status, bounded scheduling, aggregation/partial failure, engine selection and export orchestration.
- **clearocr-pdf (new optional native crate):** PDFium binding, page metadata, embedded-text extraction and bounded page rasterization. Keep FFI/runtime dependency isolated and feature-gated.
- **clearocr-wasm:** existing image OCR boundary plus adapter interface for rendered page bytes; do not put PDFium into this crate.
- **TypeScript app:** PDF.js worker adapter, page virtualization, thumbnail rendering and worker-to-WASM page handoff.
- **CLI/HTTP/MCP:** accept PDFs through the document service; maintain current image endpoint/CLI behavior for backward compatibility.

### Coordinate model

The existing OCR result uses page-raster pixel coordinates. Preserve that contract for glyph/line bounds, but extend document/page source metadata before PDF geometry is exposed.

For PDF pages, retain:
- Zero-based internal page index and one-based user-facing page number.
- MediaBox and CropBox in PDF points.
- Page rotation as normalized quarter turns, plus source rotation reported by the renderer.
- Render DPI/effective scale, raster width/height and pixel format.
- A validated invertible transform from raster pixel coordinates to PDF page user-space coordinates.
- Page content origin/coordinate orientation.

For raster images use an identity source-to-raster transform with source dimensions and orientation metadata. For PDFs, geometry must round-trip between rendered pixel space, the UI canvas and PDF point space within a documented tolerance.

Do not store only a descriptive string in provenance for a transform required to place text overlays or export PDF. Add typed transform fields in the next versioned contract. Bump schema when serialized contract changes and provide v1 read/migration tests. Avoid silently changing the meaning of existing pixel coordinates.

### PDF content strategies

Each page has an explicit content strategy:

1. **Embedded text extraction:** extract selectable text and geometry when the user chooses it or a validated policy selects it. Tag the origin as embedded text, not OCR. Score/confidence is absent, not fabricated.
2. **Raster OCR:** render the page and send the raster to the selected OCR engine. Tag engine/model and transforms in provenance.
3. **OCR over existing text:** explicit re-OCR option for poor or stale text layers. Do not silently combine duplicate extracted text and OCR text.
4. **Mixed document:** choose independently per page; one document may contain text-extracted and OCR-processed pages.

Preserve text reading order and source boxes. Native text extraction may have imperfect order/encoding; surface warnings and allow OCR instead.

## Adapter decisions

### Browser/PWA

- Use pinned, self-hosted Mozilla PDF.js display API and worker; research snapshot 6.5.438.
- Configure worker via the app bundler, not a remote CDN.
- Parse/render in a dedicated worker. Virtualize page thumbnails; render full-quality OCR raster only for selected/active pages.
- Convert canvas pixels to bounded transferable raster representation. Pass it through established WASM adapter, preserving the PDF-to-raster transform.
- Release canvases, ImageBitmaps, transfer buffers, PDF.js page/document proxies and worker resources at page completion, cancellation and document removal.
- Browser text extraction uses PDF.js text APIs; retain per-item positions and provenance.
- Current implementation can open local bytes, navigate a selected page, render a 2 MP-bounded preview and explicitly extract embedded text under byte/page/geometry limits. PDF.js `PDFPageProxy.view` exposes the effective visible rectangle; it does not publicly expose the exact MediaBox and CropBox independently. Preserve that limitation in adapter metadata until an approved source for exact boxes is established; do not infer or duplicate box values. See APP-020 progress for the remaining browser acceptance gaps.

### Native Windows/Linux

- Create optional clearocr-pdf around pinned pdfium-render (research snapshot 0.9.8) and a pinned PDFium shared library.
- **Current adapter progress:** `clearocr-pdf` pins `pdfium-render` 0.9.8 with `pdfium_8179` bindings and requires a caller-provided explicit library path. It implements bounded in-memory open, embedded-text extraction, RGBA rendering and shared source transforms. No PDFium binary or runtime path policy has been packaged or exercised yet; see APP-021.
- Runtime resolution order: app-bundled library in approved resource directory, then an explicitly configured system library only when the user/admin configured it. Do not search arbitrary writable directories.
- Package PDFium separately per target/architecture. Preserve PDFium and bundled third-party notices, exact upstream build/revision, byte size and SHA-256.
- Treat calls into one PDFium instance as serialized. Use one bounded render worker; do not attempt unconstrained multithreaded page rendering through a shared instance.
- Keep native PDFium optional so image-only workflows can still start and report PDF support unavailable when the library is absent.

### CLI, HTTP and MCP

- CLI accepts PDF path and page-range selection while preserving existing raster input behavior. Output one versioned OcrDocument with stable page order and page warnings.
- Keep POST /v1/ocr backward-compatible for raster requests. Add a document endpoint or explicit media-type path for PDFs; enforce byte/page/render limits before scheduling.
- MCP gets an explicit document OCR tool with supported input types, max bytes/pages, page-range options and typed failures. Do not stream raw unbounded PDF data into JSON-RPC frames; support documented file/path or bounded upload transport per host capabilities.
- Do not bind HTTP beyond loopback by default. Remote access is a separate security decision.

## Page lifecycle

    Queued -> Inspecting -> PasswordRequired (if encrypted)
       -> MetadataReady -> ThumbnailReady (lazy) -> Ready
       -> Rendering -> ExtractingText OR Recognizing -> ReviewReady -> Exported

Failures are page-scoped where possible. Completed pages survive another page's failure. Cancellation stops new work, disposes active render tasks and releases temporary buffers. The document remains removable even when one page fails.

## Resource policy

Make these configurable policy constants, not scattered literals:
- Maximum source bytes.
- Maximum page count.
- Maximum MediaBox/CropBox dimensions and aspect ratio.
- Maximum raster long side and pixel area.
- Maximum total in-flight raster bytes and pages.
- Maximum thumbnail bytes.
- Maximum render time and total job time.
- Maximum text items/characters extracted per page.
- Maximum concurrent documents/jobs.

Start with one full-resolution page in flight. Thumbnail rendering should use a much lower bounded scale. Establish platform-specific defaults only after Windows/Linux/browser/mobile-class memory tests. Existing 12 MiB raster/HTTP boundary must not be silently reinterpreted as a PDF limit.

## Searchable PDF export

Implement after page OCR, review editing and coordinate mapping are stable. Generate a new PDF copy; do not rewrite the original. The export adapter must:
- Preserve visual page content, page boxes, rotation and page order.
- Add selectable/searchable text aligned with source page geometry.
- Use reviewed text by default and preserve a raw-result option.
- Preserve Unicode through licensed/available fonts and fail visibly when a glyph cannot be represented.
- Handle mixed embedded-text/OCR pages without duplicating text.
- Disclose that modification invalidates any existing digital signatures.
- Pass text-search, geometry, rendering-regression and cross-reader tests.
- Avoid PDF/A or PDF/UA claims without separate conformance validation.

## Non-goals for the first PDF slice

No PDF editing/authoring suite, form filling, digital-signature signing, attachment extraction, JavaScript execution, embedded-file export, OCR table understanding or automatic document classification. PDF import, extraction and OCR are the scope; advanced PDF editing remains outside ClearOCR.
