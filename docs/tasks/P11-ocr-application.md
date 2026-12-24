# P11 — OCR Application Productization

**Status:** In progress. APP-001/002 and APP-003/004 are complete. The TypeScript/Vite browser shell is responsive, but OCR, PDF and PWA execution are not connected. A PP-OCRv6 native inference prototype exists in clearocr-model but is not wired into clearocr-app. PDF is now a first-class v1 input target, with implementation decisions in ADR-0006 and the PDF architecture/research documents.
**Priority:** Product-critical.

Authority: [Release preparation plan](../planning/RELEASE_PREPARATION_PLAN.md), [Product specification](../planning/APP_PRODUCT_SPEC.md), [UX specification](../planning/APP_UX_AND_INTERACTION.md), [PWA/platform architecture](../planning/PWA_AND_PLATFORM_ARCHITECTURE.md), [PDF architecture](../planning/PDF_SUPPORT_ARCHITECTURE.md), [ADR-0006](../decisions/ADR-0006-pdf-support-architecture.md).

## Entry conditions

Start from this branch and preserve current main as the stable base. Read the release plan, PDF architecture/ADR/research, APP product/UX/PWA specs, core/application contracts and release handoff. The classical recognizer remains experimental. PP-OCRv6 inference prototype exists in clearocr-model but is not integrated or production-validated; model acquisition transport is incomplete. Do not port/use OCRia-nano or licensed derivatives without separate written license.

## P11.0 — Product contract

### APP-001 — Freeze v1 scope and capability matrix — DONE
- P0 · M · No dependencies
- Files: APP_PRODUCT_SPEC, RELEASE_CRITERIA, wiki.
- List inputs, exports, engines, platforms, privacy and non-goals; label Available/Experimental/Planned/Unsupported; define v1 vs post-v1.
- Tests: capability/link audit and public-copy review.
- Acceptance: every claim maps to implementation evidence or an explicit planned label.
- **Evidence:** `docs/planning/APP_CAPABILITY_MATRIX.md` freezes v1 scope with Available/Experimental/Planned/Unsupported labels; public copy audited for ungrounded accuracy/speed/language/release claims.

### APP-002 — Shared OCR result and engine contract — DONE
- P0 · L · Depends APP-001
- Files: clearocr-core, clearocr-app, engine contracts and serialization tests.
- Add schema version, document/page/region IDs, source-coordinate polygons, text/edit state, score semantics, warnings, provenance, timing and transform mapping; engine capability discovery.
- Tests: round trips, invalid geometry/scores, transform fixtures, compatibility.
- Acceptance: same contract across CLI/HTTP/MCP/WASM/native; no tensors/sessions in domain types.
- **Evidence:** `clearocr-core::contract` defines versioned `OcrDocument`/`PageResult`/`TextLine`/`GlyphRegion` with schema version, source-coordinate boxes, acceptance states, uncalibrated score semantics, warnings and provenance. Wired through `clearocr-app::OcrService::recognize_document` and consumed by CLI, HTTP, MCP and WASM. Round-trip, invalid-geometry, acceptance and conversion tests pass; no tensors/sessions in domain types.

## P11.1 — Browser app foundation

### APP-003 — Production web build
- P1 · M · Depends APP-002
- Files: web, package manifest, build scripts, site, CI.
- Introduce TypeScript/Vite with lockfile; lightweight components; separate shell/features/state/worker/WASM adapter; preserve static Pages site.
- Tests: typecheck/lint/reproducible build/root-subpath smoke.
- Acceptance: production bundle loads at /app/ with correct paths and no CDN-only dependency.
- **Evidence:** strict TypeScript check and locked Vite production build pass; emitted scripts/styles resolve under `/ClearOCR/app/`; generated HTML has no CDN dependency. Pages now builds the app before upload, and CI runs the same verification.

### APP-004 — Responsive app shell
- P1 · M · Depends APP-003
- Workspace/history/models/settings/help; desktop side rail/mobile bottom nav; design tokens/theme/empty/loading/error states.
- Tests: component, keyboard and 320px/360px/tablet/desktop screenshots.
- Acceptance: no horizontal overflow, visible focus, no hover-only actions.
- **Evidence:** Playwright CLI opened the Vite app at `/ClearOCR/app/`; checked 320×760, 360×800, 768×1024 and 1280×900 with no horizontal overflow; verified mobile/desktop navigation states, mobile Settings navigation and a visible 2px keyboard focus outline. OCR/PDF/PWA and persistence remain labelled unavailable/planned.

### APP-005 — Local file intake and queue
- P0 · L · Depends APP-004
- Picker/drop/paste/camera-gallery fallback/multi-select for raster and PDF; content sniffing, byte/page bounds, reorder/remove, lazy previews and URL lifecycle. PDF page selection/ranges and page-level errors are part of v1.
- Tests: malformed/empty/oversized/wrong MIME/TIFF fallback/duplicates/queue overflow/cleanup/mobile.
- Acceptance: no network request carries file contents; invalid item does not discard good items.

### APP-006 — Image/PDF preparation
- P0 · L · Depends APP-005/019
- Rotate/crop/deskew/scale/grayscale/threshold/brightness/contrast; immutable source and typed transform mapping. PDF pages preserve MediaBox/CropBox, rotation, raster size, render scale and reversible raster-pixel-to-PDF-point mapping.
- Tests: transform properties, coordinate round trip, PDF bounds, undo/reset.
- Acceptance: boxes map to original source; transforms never overwrite source.

## P11.2 — Recognition and review

### APP-007 — Engine provider/capability registry
- P0 · L · Depends APP-002
- Provider lifecycle, capability metadata, typed errors, progress/cancel hooks. Deterministic engine remains experimental.
- Tests: fake/unavailable provider, error isolation, capability selection and no-network.
- Acceptance: explicit, testable selection independent of UI/transport.

### APP-008 — Production OCR engine decision/integration
- P0 · XL · Depends APP-001/002/007
- Build licensed real-world corpus. Compare deterministic and license-cleared candidates. Integrate existing PP-OCRv6 Small prototype only after revision/dictionary/runtime/licence review and full application-service integration. Implement full detector/preprocess/crop/recognizer/decode. Models opt-in/checksummed.
- Tests: held-out CER/WER, exact-line, recall/IoU, false fast-path acceptance, abstention, native/browser parity, memory, cold/warm latency.
- Acceptance: thresholds declared before tuning; no quality claim without real data; no restricted model/code.

### APP-009 — Worker/progress/cancel
- P1 · L · Depends APP-003/007/008
- WASM in worker, transferable buffers, progress/cancel and teardown.
- Tests: UI responsiveness, cancel cleanup, crash recovery, memory leak regression.
- Acceptance: OCR does not block UI on supported browsers; tested fallback.

### APP-010 — Region overlay and editor
- P1 · L · Depends APP-002/008
- Synchronized polygon/text selection; accepted/uncertain/rejected/edited states; edit/split/merge/delete/reorder/accept/reject; preserve raw output.
- Tests: pointer/keyboard parity, transforms, edit persistence and rerun conflicts.
- Acceptance: text maps to source geometry; edits not silently overwritten.

### APP-011 — Copy/export
- P1 · M · Depends APP-010
- Whole/selection/page export; TXT/Markdown/versioned JSON. Searchable PDF is APP-023 after review and transform validation; CSV remains table-structure gated.
- Tests: round trip, Unicode, long text, ordering and region selection.
- Acceptance: reproducible exports; unavailable formats not advertised.

## P11.3 — Local data/offline

### APP-012 — Local history/storage controls
- P1 · L · Depends APP-005/010
- Memory-only default; explicit history opt-in; inspect/export/delete/clear and storage quota behavior.
- Tests: reload, eviction, partial writes, migration, cascade delete, quota, no log leakage.
- Acceptance: no persistence without consent; delete removes derived objects.

### APP-013 — PWA/service worker/update lifecycle
- P1 · L · Depends APP-003/009
- App-shell precache, versioned assets, offline status, update notice, safe activation and install enhancement.
- Tests: clean online/offline reload, migration, stale WASM, no doc caching and subpath routing.
- Acceptance: shell reloads offline; OCR offline only when engine/model assets are cached.

### APP-014 — Model manager/cache
- P1 · L · Depends APP-007/008/013
- Model source/revision/licence/size/hash; explicit confirmation, streaming/cancel, SHA validation, atomic install, quota/update/remove.
- Tests: bad hash, mismatched pair, archive traversal, interruption, offline load, remove/quota.
- Acceptance: no hidden download; only license-cleared models obtainable.

## P11.4 — Platform/release

### APP-015 — Mobile/accessibility
- P1 · L · Depends APP-004 through APP-014
- Touch, safe areas, camera/gallery, mobile editor, screen-reader states, reduced motion, zoom and low-memory devices.
- Tests: iOS Safari/PWA, Android Chrome/PWA, desktop Chromium/Firefox/Edge; automated and manual accessibility.
- Acceptance: critical workflow passes at 320px; keyboard does not cover editor/export.

### APP-016 — Desktop host decision/prototype
- P1 · L · Depends APP-003/007
- Prototype Tauri 2 reusing same UI/service; review WebView2/Linux WebKit, CSP, filesystem scope, native dialogs and updater.
- Tests: clean Windows VM/two Linux distributions, native-vs-CLI parity, no localhost listener.
- Acceptance: ADR chooses Tauri or tested alternative; no second OCR implementation.

### APP-017 — Native packaging and release assets
- P1 · L · Depends APP-016
- Windows x64 GUI installer + portable ZIP; Linux x64 AppImage/deb/tar; CLI/server/MCP; WASM/web archive; checksums/SBOM/provenance.
- Tests: clean install/upgrade/uninstall, startup/OCR smoke, paths and hashes.
- Acceptance: artifacts attached to versioned GitHub Release; no macOS artifacts.

### APP-018 — Release gates and docs
- P0 · L · Depends all prior
- Docs for features/inputs/limits/storage/licences/install/update/troubleshooting; release notes and rollback.
- Tests: fresh-user walkthrough, links/support matrix, release SHA reproducibility.
- Acceptance: no planned capability appears available; exact SHA passes CI/platform QA.

## P11.5 — First-class PDF support

### APP-019 — Shared document/page source contract — DONE
- P0 · L · Depends APP-002
- Add format-neutral document and page source metadata, page IDs/order, page dimensions, page boxes, rotation, pixel-space geometry and validated reversible source transforms. Add typed text origin/provenance so embedded text is not confused with OCR. Bump serialized schema when required and provide v1 compatibility/migration tests.
- Tests: raster identity transform; PDF points-to-pixels and inverse round trip; CropBox/MediaBox/rotation; mixed page sizes; schema v1 migration; invalid/singular transform rejection.
- Acceptance: one page input contract serves raster, PDF.js and PDFium; PDF parser/runtime types never leak into core domain types.
- **Evidence:** schema v2 carries raster/PDF source geometry, validated invertible raster-to-source transforms and explicit OCR/embedded-text origin. `read_document_json` migrates v1 raster documents without changing their pixel-box meaning. Tests cover v1 migration, identity and rotated PDF round trips, mixed raster page dimensions, invalid crop/singular transforms and embedded-text OCR-score rejection. Tests passed for core, app, CLI, server, MCP and WASM; core Clippy, core docs, WASM target check and workspace formatting passed.

### APP-020 — Browser PDF.js adapter — TODO
- P0 · L · Depends APP-003/004/019
- Add pinned/self-hosted PDF.js display API and worker; support import, metadata, lazy thumbnails/page virtualization, page selection/ranges, render-to-bounded-raster and embedded text extraction. Resolve all worker/support asset paths under the GitHub Pages /ClearOCR/app/ subpath.
- Tests: digital/text PDF, image-only scan, mixed pages, Unicode text, rotated/cropped/mixed-size pages, worker cancellation/cleanup, offline asset availability, no remote document egress.
- Acceptance: browser PDF pages feed the shared page/OCR service locally; no parser/render work on main UI thread; no CDN dependency.

### APP-021 — Native PDFium adapter — TODO
- P0 · L · Depends APP-019
- Add optional clearocr-pdf crate using pinned pdfium-render and an explicitly resolved PDFium shared library. Expose page metadata, text extraction and bounded rasterization. Package pinned PDFium binaries for Windows/Linux with hashes and notices; no runtime download.
- Tests: Windows/Linux load, missing-library error, page raster, text extraction, crop/rotation, corrupted file, password handling, limits and shutdown.
- Acceptance: native CLI/desktop PDF processing uses the same page contract; image-only operation remains usable when PDF support is unavailable.

### APP-022 — Embedded-text extraction and per-page routing — TODO
- P1 · M · Depends APP-020/021
- Offer Extract embedded text and Run OCR separately. Mixed documents choose per page; preserve extraction source, positions, reading order and warnings. Re-OCR is explicit and does not silently duplicate existing text. Scores remain absent for embedded text.
- Tests: valid ToUnicode mappings, missing/bad mappings, reversed or column reading order, empty/bad hidden layers, duplicate prevention and OCR fallback.
- Acceptance: text provenance is explicit and no extracted text is falsely represented as OCR confidence.

### APP-023 — Searchable PDF export — TODO
- P1 · XL · Depends APP-010/011/019/020/021/022
- Produce a new PDF with original visual page content preserved and reviewed OCR text as an invisible/searchable layer, aligned through the validated PDF-point transform. Support mixed embedded-text/OCR pages without duplication. Do not overwrite source.
- Tests: searchable text, Unicode/font coverage, page size/order/rotation preservation, geometry alignment, text edits, mixed pages and visual regression in at least two independent PDF readers.
- Acceptance: export is searchable, visually unchanged within agreed tolerance, uses reviewed text by default, and clearly discloses that original digital-signature validity is not retained. No PDF/A or PDF/UA claim without separate conformance validation.

## Execution order

1. APP-001/002 are complete; implement APP-003/004 production web foundation and responsive shell.
2. Implement APP-019 shared document/page contract and schema migration before exposing PDF geometry.
3. Implement APP-005 bounded intake/queue, then APP-020 browser PDF.js and APP-021 native PDFium adapters; add APP-022 embedded-text policy.
4. Complete APP-006 reversible image/PDF preparation, then APP-007 engine registry and APP-008 validated PP-OCRv6 application integration.
5. Implement APP-009 worker/progress/cancel, APP-010 review/editor, APP-011 TXT/Markdown/JSON exports, then APP-023 searchable PDF export.
6. Complete APP-012/013/014 history, PWA/offline and model lifecycle.
7. Complete APP-015/016/017/018 accessibility, desktop host, Windows/Linux packaging and final release gates.

PDF ingestion is P0 first-class v1 scope. Searchable PDF output is P1 in the same release train but is gated on review and geometry evidence. Do not delay useful PDF import to finish PDF authoring/export.

Fake-provider UI fixtures are test-only and visibly labelled. APP-008 remains an independent quality/licensing gate.
