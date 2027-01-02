# PDF Support Research — ClearOCR

**Research checked:** 2026-12-23  
**Purpose:** Select a maintainable PDF stack for first-class multi-page import, local rendering, embedded-text extraction, OCR, and searchable-PDF export.  
**Decision status:** Recommended architecture recorded in [ADR-0006](../decisions/ADR-0006-pdf-support-architecture.md).

## Executive recommendation

Use two rendering adapters behind one document/page contract:

- **Browser/PWA:** Mozilla PDF.js, pinned and self-hosted with its worker. Render pages and inspect the embedded text layer in the browser; pass bounded page rasters through the existing WASM OCR boundary.
- **Native Windows/Linux:** PDFium through the Rust pdfium-render wrapper, isolated in a new optional clearocr-pdf crate. Load a separately packaged, pinned PDFium dynamic library at runtime. Use the same page/job/result contract as the browser.
- **Embedded text:** expose text-layer extraction as a distinct source operation, not as OCR and not as an invisible automatic confidence boost. Permit page-level selection between embedded text and OCR; mixed PDFs must be handled page by page.
- **Output:** after OCR review/editing exists, add searchable PDF export as a separate gated feature. Keep original files immutable.

Do not embed PDFium WASM into ClearOCR's browser build. PDF.js is designed for browser display/rendering and avoids a second large native/WASM runtime path. Do not make lopdf the rendering engine: it parses/manipulates PDF objects but does not provide the page rasterization needed for scanned PDFs.

## Candidate evaluation

### Mozilla PDF.js — selected for browser/PWA

- Official documentation distinguishes its core parser, display API and viewer. The display layer exposes rendering and document information; the core runs in the worker. Build ClearOCR's own UX around the display API rather than embedding an unmodified viewer.
- The checked stable prebuilt release was **6.5.438** on 2026-12-23. Pin the npm package and lockfile to the release actually validated by implementation; do not rely on CDN or floating latest.
- Self-host the display module, worker, required character maps and standard-font assets. Resolve worker URLs from the built application so GitHub Pages /ClearOCR/app/ subpath deployments work.
- PDF.js is Apache-2.0 licensed. Preserve its license and third-party notices in the browser distribution.
- Run PDF parsing/rendering and OCR orchestration in a worker. Render thumbnails lazily and OCR one bounded page at a time. Keep the source PDF in memory/session state unless the user opts into local history.
- Use PDF.js text APIs as an explicit embedded-text extraction source. Keep extracted text and OCR results distinguishable in provenance.

Sources:
- https://mozilla.github.io/pdf.js/getting_started/
- https://github.com/mozilla/pdf.js
- https://github.com/mozilla/pdf.js/blob/master/LICENSE

### PDFium + pdfium-render — selected for native adapters

- pdfium-render is an idiomatic Rust wrapper around PDFium, the C++ PDF library used by Chromium. It supports PDF page rasterization, text/image extraction and PDF document manipulation.
- The docs.rs latest release checked was **0.9.8**. Pin a tested exact version in Cargo.lock; do not float it. Confirm the effective feature set and transitive advisory status before enabling it.
- The Rust wrapper is MIT OR Apache-2.0. PDFium has a BSD-style license; the binary distribution and its bundled third-party components still require their own notices and inventory.
- The crate does **not** contain PDFium. It binds at runtime to a system-provided or separately packaged dynamic library. For ClearOCR desktop/CLI release assets, ship a known compatible PDFium build beside the application, with exact upstream revision, platform/architecture, SHA-256 and notices recorded. Do not download native libraries at application runtime.
- PDFium does not guarantee thread safety. pdfium-render protects calls with a mutex; calls are effectively serialized. Use a bounded single PDFium worker/queue and overlap only downstream image preprocessing/OCR where memory and engine behavior allow. Do not design for concurrent calls into one PDFium instance.
- Treat PDFium as optional: image-only workflows should remain buildable where feasible. Give a clear runtime error when the PDFium shared library is absent.

Sources:
- https://docs.rs/pdfium-render/latest/pdfium_render/
- https://github.com/ajrcarey/pdfium-render
- https://github.com/chromium/pdfium/blob/main/LICENSE
- https://github.com/bblanchon/pdfium-binaries

#### Release packaging spec (PDFium runtime)

The native PDF path (APP-021) is a contract/render prototype gated on a **separately supplied, version-matched PDFium runtime**. The runtime is never fetched at application runtime; it is packaged beside the application for release. The packaging procedure:

1. **Pin the wrapper.** `pdfium-render = "=0.9.8"` with the `pdfium_8179` API-binding feature (already exact-pinned in `crates/clearocr-pdf/Cargo.toml`). The PDFium build number must match the wrapper's binding feature (8179).
2. **Acquire the runtime explicitly.** Download the prebuilt PDFium archive for each target OS/arch from the pinned distributor (e.g. `bblanchon/pdfium-binaries`) at the release tag matching build 8179. Record the exact release tag and URL.
3. **Verify and record hashes.** Compute the SHA-256 of each downloaded archive; record it beside the application with the upstream revision, platform/architecture and notices (per `docs/THIRD_PARTY_AND_MODEL_LICENSES.md`).
4. **Close notices.** Bundle only after PDFium's BSD-style license and its bundled third-party component notices are inventoried and closed. A prebuilt distributor's repository license does not replace PDFium or dependency notices.
5. **Package beside the application.** Ship the verified PDFium shared library beside the ClearOCR desktop/CLI binary; load it via the explicit library-path binding (`CLEAROCR_PDFIUM_PATH` / the crate's explicit path). Never download at runtime.
6. **Verify the gated test.** With the library installed, run `CLEAROCR_PDFIUM_PATH=<lib> cargo test -p clearocr-pdf -- --ignored` to exercise the native integration (two-page embedded text, page render, bounded render caps). This test is `#[ignore]` by default.

   **Validation record (2026-12-27, Linux x64):** the Linux PDFium 8179 archive (`pdfium-linux-x64.tgz`, release tag `chromium/8179`) was downloaded and its SHA-256 verified as `b4766a6bf2856efbcc6c3cc7d6ae9022bdc6bb36ddc1acdd92d1f1873f773f4b`, matching the recorded value. Running the gated test against `libpdfium.so` initially **failed**, exposing two defects that the `#[ignore]` default had masked:
   - `FPDF_GetPageCropBox` reports an error for pages without an explicit `/CropBox`; the adapter treated this as fatal. Per the PDF specification the crop box defaults to the media box, so `crop_box_rect()` now falls back to the media box (fixes `extract_embedded_text` and `page_metadata`).
   - The synthetic two-page fixture was regenerated in APP-022 (two-column layout) with page 2 `/Rotate 0`, but the gated test still asserted `rotation_degrees: 90`; the assertion was stale and never re-run. Corrected to `0`.

   After both fixes the gated test passes (`1 passed`), `cargo clippy -p clearocr-pdf --all-targets` is clean, and the full `clearocr-pdf` suite is green. The runtime is still **not** packaged or claimed as a release feature; the notice/security/compatibility review and per-target runs remain open.

   **Windows x64 validation (2027-01-02):** the Windows PDFium 8179 archive (`pdfium-win-x64.tgz`, release tag `chromium/8179`, distributor `bblanchon/pdfium-binaries`) was downloaded and its SHA-256 recorded as `836a77c9053f624839c66010cddea7b675628a36b8831d2330178bb169d241b6` (4,046,589 bytes). A dedicated CI job (`pdfium-integration` in `.github/workflows/ci.yml`, `windows-latest`) downloads the pinned archive, verifies the SHA-256, extracts it into `pdfium-runtime/` and runs the gated integration test (`cargo test -p clearocr-pdf --test pdfium_runtime -- --ignored`) with `CLEAROCR_PDFIUM_PATH` pointed at `pdfium-runtime/bin/pdfium.dll`. This closes the Windows load-validation gap for APP-021 as a repeatable CI gate; the download is test-only and explicit, never an application runtime download. Notice closure and the security review are complete (2027-01-02, below); packaging and the release-feature claim remain open.

   **Linux arm64 validation (2027-01-02):** the Linux arm64 PDFium 8179 archive (`pdfium-linux-arm64.tgz`, release tag `chromium/8179`, distributor `bblanchon/pdfium-binaries`) was downloaded and its SHA-256 recorded as `18bb6d568257b28d14f6c3b8bfb48caf73d4615b319ca4d43b424c2a03431d9f` (3,819,293 bytes). A dedicated CI job (`pdfium-integration-arm64` in `.github/workflows/ci.yml`, `ubuntu-24.04-arm`) downloads the pinned archive, verifies the SHA-256, extracts `lib/libpdfium.so` and runs the gated integration test (`cargo test -p clearocr-pdf --test pdfium_runtime -- --ignored`) with `CLEAROCR_PDFIUM_PATH` pointed at the extracted shared object. The `pdfium-render` binding is runtime-loaded (`Pdfium::bind_to_library`), so the Rust workspace builds natively on the arm64 runner and dlopens the archive at test time. This closes the linux-arm64 per-target gap for APP-021 as a repeatable CI gate; the download is test-only and explicit, never an application runtime download.

   **Notice inventory closure (2027-01-02):** both pinned 8179 archives (Linux x64 and Windows x64) were re-downloaded, SHA-256 re-verified against the recorded values, and their `licenses/` directories compared: an identical 18-file inventory. Every bundled component is permissive (PDFium BSD-3-Clause, Abseil/Highway/dragonbox Apache-2.0, fast_float/simdutf/lcms MIT-style, FreeType License, HarfBuzz Old MIT, ICU Unicode V3, libjpeg-turbo IJG + Modified BSD, OpenJPEG 2-clause BSD, libpng PNG Reference v2, llvm-libc Apache-2.0 with LLVM exception, zlib, agg23 Boost-style). No copyleft component is present. The authoritative inventory is recorded in `docs/THIRD_PARTY_AND_MODEL_LICENSES.md`; the register rows in `docs/THIRD_PARTY_LICENSES.md` were updated to match. Notice closure is therefore complete for the pinned build; the per-target compatibility runs (above) and the security review (below) are complete, leaving only runtime packaging as the open step before any native-PDF claim.

   **Security review (2027-01-02):** the pinned PDFium build 8179 (`160.0.8179.0`, published 2026-11-23, Chromium branch 8179, target commit `02feff9f75486f5caac18147db45087b6ffbbec6`) was reviewed against publicly disclosed PDFium CVEs:
   - CVE-2026-130976 (use-after-free, CVSS 8.8 HIGH): fixed in Chrome 158.0.8127.36 (branch 8127). Branch 8179 > 8127, so **fixed** in this build.
   - CVE-2026-121179 (use-after-free): fixed in Chrome 157.0.8103.38 (branch 8103). **Fixed** in this build.
   - CVE-2026-153142 (buffer overflow): fixed in Chrome 159.0.8154.107 (branch 8154). Branch 8179 > 8154, so **fixed** in this build.
   - One post-8179 hardening commit exists: `ae33e57` "Harden non-GC references held by XFA GarbageCollected objects" landed between `chromium/8179` and `chromium/8193` (relates to Chromium issue 575091549, a use-after-free via `loadXML`/GC). XFA form processing is not exercised by ClearOCR's usage (page rasterization and text extraction via `pdfium-render`; no XFA/form path), and the standard `bblanchon/pdfium-binaries` build does not enable XFA. Exposure: low.

   **Exposure surface:** ClearOCR processes user-supplied PDFs locally only; there is no runtime network fetch of PDFium, no embedded-document JavaScript execution path used by the adapter, and bounded render caps limit resource exhaustion. The native path is not bundled in any release asset (`pdfium_included: false`), so no shipped binary currently links this runtime.

   **Conclusion:** the pinned 8179 build is acceptable for the current preview scope, where native PDF support is not claimed. The security-review gate is closed for this pin. **Re-evaluation trigger:** before any native-PDF packaging claim, re-run this review against the latest `bblanchon/pdfium-binaries` release at packaging time and bump the pin if a relevant fix has landed (the XFA hardening commit above is the known candidate). Newer releases exist (8206, 8218, 8230, 8244 as of late December 2026); the pin policy must include a periodic re-evaluation rather than treating 8179 as permanently current.

**Release gate:** native PDF support may only be claimed once the packaged runtime passes the notice/security/compatibility review and the gated test on each target. Notice closure is complete (2027-01-02). The security review is complete for the pinned 8179 build (2027-01-02, above). Per-target compatibility runs are complete for every shipping target: Linux x64 gated test passed (2026-12-27), Windows x64 passed via the `pdfium-integration` CI gate (2027-01-02), and Linux arm64 passed via the `pdfium-integration-arm64` CI gate (2027-01-02); macOS is deferred by user decision. The remaining step before any native-PDF claim is actual packaging of the runtime into release assets (currently `pdfium_included: false`); until then, `docs/RELEASE_ARTIFACTS.md` correctly states the preview release does not claim native PDF support.

### lopdf — useful but not the primary renderer

- The checked current release was lopdf 0.48.0, MIT licensed, with Rust 1.85 minimum.
- It parses/manipulates PDF objects and can extract text via PDF text operators/ToUnicode mappings; it does not provide the page rasterizer required for scanned PDFs.
- It may be evaluated for searchable-PDF writing only if a focused spike shows a clear advantage over PDFium. Avoid adding it as a mandatory dependency just to render or preview pages.
- Its documented 256 MiB per-stream decompression default is not a substitute for ClearOCR's own input/page/render/memory budgets.

Sources:
- https://docs.rs/lopdf/latest/lopdf/
- https://docs.rs/crate/lopdf/latest

### Not selected for the first implementation

- **PDFium WASM:** possible, but adds a second large browser/WASM engine and runtime-management surface. pdfium-render documentation calls out heap limitations in one published WASM distribution for larger documents. Reconsider only if PDF.js has a proven capability gap.
- **MuPDF:** do not introduce without a specific feature need and a dedicated review of its AGPL/commercial licensing route.
- **Apache PDFBox:** capable Apache-2.0 Java PDF library, but adds a JVM runtime and separate service/process boundary unnecessary for the current Rust/TypeScript stack.
- **lopdf-only:** cannot render image-only/scanned pages, so it is insufficient for OCR input.

## Product behavior decisions

### PDF ingestion

- PDF is a first-class document input, not a single image. Preserve page count, page order, page dimensions, page rotation and crop box.
- Import supports page thumbnails, page-range selection, reorder/rotate for the working copy, per-page validation and partial success. Never require all pages to be rasterized in memory at once.
- The original PDF remains immutable. Page rotation, crop, deskew and rasterization are derived page transforms with reversible coordinate mapping.
- Browser PDF.js and native PDFium may render differently. The shared contract is semantic and geometric, not a promise of pixel-identical bitmaps. Compare OCR outputs and source-coordinate mapping on the same corpus.
- PDFs with an embedded text layer can offer **Extract existing text** and **Run OCR** as distinct actions. For mixed documents, decide per page. Do not assign OCR confidence scores to embedded text.
- User chooses page ranges or selected pages before a batch run. Process incrementally, report page-level progress/errors and preserve successful pages when another page fails.

### Rendering and coordinate geometry

PDF page coordinates are usually expressed in points and commonly use a lower-left origin; raster coordinates use pixels and a top-left origin. The adapter must account for MediaBox/CropBox, page rotation, scale/DPI and crop/deskew transforms.

- Store raster result boxes in the page-raster pixel coordinate frame already used by OCR.
- Persist the exact reversible transform from raster pixels to source PDF page coordinates, along with page box, rotation and render scale/DPI.
- Map overlays, edits and export placements through that transform. Never reconstruct geometry from a zoomed canvas.
- Use one bounded page raster at a time initially. Render small thumbnails separately from full-resolution OCR rasters.
- Benchmark 150/200/300 DPI on representative scanned pages and small text before choosing defaults. Adapt render scale to page pixel/long-side caps; avoid one unbounded DPI setting.

### Security and resource policy

PDF is complex, untrusted input. Treat it at least as strictly as image decoding.

- Check magic/content, not extension or browser MIME alone.
- Bound file bytes, page count, page dimensions, raster pixels, total decoded bytes, render time, worker memory, queue concurrency and cancellation cleanup.
- Parse/render in a worker or isolated process boundary where practical. Do not expose a PDF renderer through a public network endpoint.
- Do not execute JavaScript/actions, launch URLs, submit forms, load remote resources, extract attachments or follow embedded links during OCR.
- Password-protected PDFs: prompt for a password, keep it in memory only, and rely on the renderer's supported authorization path. Do not bypass security or attempt password recovery.
- Reject malformed, unsupported-encryption, pathological or over-budget documents with actionable per-file/per-page errors.
- Drop references to source bytes, rendered pages, object URLs, worker tasks and temporary buffers on removal/cancel/failure.
- Fuzz parser/render boundaries and test malformed xref tables, object streams, recursive forms, huge page dimensions, image bombs and page-count abuse.

Initial default budgets are to be measured and tuned during implementation. Do not publish limits until tested on supported Windows/Linux hardware and browser/mobile targets.

### Searchable PDF export

Searchable PDF is a later P11 deliverable, not a prerequisite for enabling PDF input.

- Produce a **new output PDF** with original page appearance preserved and OCR text overlaid invisibly/for search, aligned to source PDF coordinates.
- Preserve page size/order/rotation and original visual content; do not mutate the uploaded source.
- Keep OCR text and user edits in the shared result contract; exports should use reviewed text by default and offer raw OCR only as an explicit choice.
- Define behavior for source PDFs that already contain text, mixed pages, annotations, forms, embedded fonts and encryption.
- Adding an OCR layer changes the file and invalidates existing digital signatures. State this clearly; never claim the exported copy retains original signature validity.
- Do not claim PDF/A or PDF/UA compliance until a separate conformance validator and test corpus prove it.

## Validation corpus and gates

Create a rights-cleared corpus with synthetic fixtures plus licensed real-world material. Cover:
- Digital/text PDFs, image-only scans, mixed text/scan pages and intentionally bad hidden text layers.
- One-page, long multi-page, landscape, rotated, non-default CropBox, mixed page sizes and blank pages.
- Receipts, invoices, forms, tables, books, small fonts, multi-column layouts, low contrast, skew, blur and compression artifacts.
- Unicode, CJK and right-to-left samples only when the selected recognizer dictionary/runtime is independently verified.
- Encrypted PDFs with authorized passwords, invalid passwords, malformed PDFs and unsupported features.

Measure PDF open time, thumbnail time, first-page render, page render latency, OCR end-to-end latency, peak RSS/JS heap, bytes/page, cancellation latency, page ordering, geometry round-trip error, embedded-text extraction accuracy, CER/WER and detection recall. Separate synthetic benchmark results from real-world quality claims.

## Implementation status at research time

No PDF parser/renderer is integrated into ClearOCR at this point. This document records the selected direction and required implementation/verification work; it does not make PDF support an available feature claim.
