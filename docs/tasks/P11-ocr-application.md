# P11 — OCR Application Productization

**Status:** In progress; release blocked. APP-001/002/003/004/019 are complete. Raster OCR runs experimentally through the shared Rust service in a browser worker with session review and text/JSON export. A selected PDF page or bounded ordered range can also be rasterized locally and queued through that worker, but results retain raster-pixel geometry and do not map back to PDF points. The optional native PDFium adapter remains experimental and is not packaged for release. PWA lifecycle and production OCR validation are incomplete. PP-OCRv6 remains a native prototype and acquisition transport is incomplete. P11 is not release-ready while its P0 engine, corpus, full PDF workflow and release acceptance gates remain open.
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
- **Evidence:** strict TypeScript check and locked Vite production build pass; emitted scripts/styles resolve under `/ClearOCR/app/`; generated HTML has no CDN dependency. Pages now builds the app before upload, and CI runs the same verification. Chromium browser E2E runs against the built production preview.

### APP-004 — Responsive app shell
- P1 · M · Depends APP-003
- Workspace/history/models/settings/help; desktop side rail/mobile bottom nav; design tokens/theme/empty/loading/error states.
- Tests: component, keyboard and 320px/360px/tablet/desktop screenshots.
- Acceptance: no horizontal overflow, visible focus, no hover-only actions.
- **Evidence:** Playwright CLI opened the Vite app at `/ClearOCR/app/`; checked 320×760, 360×800, 768×1024 and 1280×900 with no horizontal overflow; verified mobile/desktop navigation states, mobile Settings navigation and a visible 2px keyboard focus outline. OCR/PWA and persistence remain labelled unavailable/planned; PDF inspection is labelled experimental.

### APP-005 — Local file intake and queue
- P0 · L · Depends APP-004 · IN PROGRESS
- Picker/drop/paste/camera-gallery fallback/multi-select for raster and PDF; content sniffing, byte/page bounds, reorder/remove, lazy previews and URL lifecycle. PDF page selection/ranges and page-level errors are part of v1.
- Tests: malformed/empty/oversized/wrong MIME/TIFF fallback/duplicates/queue overflow/cleanup/mobile.
- Acceptance: no network request carries file contents; invalid item does not discard good items.
- **Progress/evidence:** raster input checks PNG/JPEG/BMP/WebP/TIFF signatures and header dimensions before queueing; each image is limited to 12 MiB and 20 megapixels, and the queue to 20 files/48 MiB. Invalid neighboring files do not discard valid selections. Queue removal, ordering controls, lazy thumbnail loading and object-URL cleanup are present. Camera/gallery capture and clipboard image intake route through the same bounded validation path. A selected PDF page or ordered range of up to 20 pages can be rendered sequentially as bounded PNG rasters and added through the same validation path; a failed page is reported while later pages continue, and queue-capacity rejection stops further rendering. Raster files are explicitly disclosed as having raster-pixel review coordinates, with no PDF-point mapping claimed. The production build/path verifier and `PLAYWRIGHT_PORT=4204 npm run test:e2e` passed all 18 Chromium scenarios, including selected-page OCR, ordered range OCR, reversed-range rejection and 320px mobile range intake without horizontal overflow. TIFF browser fallback, page-level recovery under injected render failures, exact PDF source mapping and cross-device mobile/browser coverage remain open.

### APP-006 — Image/PDF preparation
- P0 · L · Depends APP-005/019
- Rotate/crop/deskew/scale/grayscale/threshold/brightness/contrast; immutable source and typed transform mapping. PDF pages preserve MediaBox/CropBox, rotation, raster size, render scale and reversible raster-pixel-to-PDF-point mapping.
- Tests: transform properties, coordinate round trip, PDF bounds, undo/reset.
- Acceptance: boxes map to original source; transforms never overwrite source.
- **Progress/evidence:** Bounded brightness (`[-100,100]`), contrast (`[-100,100]`) and optional fixed threshold (`[0,255]`) run through the existing Rust/WASM service. Added clockwise right-angle rotation using schema-v2 `PageSource::Raster.raster_to_source`; OCR boxes map back to original raster coordinates for overlay display, while caller-owned source bytes remain unchanged. No shared schema or migration changed. `host-build-lease -- cargo test -p clearocr-wasm` passed 12 tests, including rotated dimensions and corner round trips for 90°/180°/270°; `cargo clippy -p clearocr-wasm --all-targets -- -D warnings` and a wasm32 release build pass. `wasm-bindgen` bindings and `wasm-opt -O` output were regenerated; the optimized WASM artifact is 1,743,717 bytes. Scoped ESLint, TypeScript, production build/path verification and all 18 Chromium scenarios pass, including rotation mapping/provenance, PDF page/range OCR and 320px page-range intake. Crop, deskew, arbitrary scale, undo/reset and PDF-point mapping remain open; APP-006 remains partial.

## P11.2 — Recognition and review

### APP-007 — Engine provider/capability registry
- P0 · L · Depends APP-002 · IN PROGRESS
- Provider lifecycle, capability metadata, typed errors, progress/cancel hooks. Deterministic engine remains experimental.
- Tests: fake/unavailable provider, error isolation, capability selection and no-network.
- Acceptance: explicit, testable selection independent of UI/transport.
- **Progress/evidence:** Declared the provider registry in the application crate and routed `OcrService::recognize_document` through its configured provider ID. CLI, HTTP, MCP and WASM adapters already use that shared document entry point, so they now share provider selection; unknown/unavailable providers remain typed errors. `cargo test -p clearocr-app` passes 21 tests, app Clippy passes with warnings denied, adapter suites pass (CLI 10, server 15, MCP 27, WASM 9), and full `npm run verify` passes, including all 12 Chromium tests. Engine-specific progress/cancellation hooks and production provider decision remain open; APP-007 is not complete.

### APP-008 — Production OCR engine decision/integration
- P0 · XL · Depends APP-001/002/007/025
- Compare the deterministic fast path, selected pure-Rust LSTM candidate(s), PP-OCRv6 Small and optional ocrs on the same licensed corpus. Integrate selected provider(s) only after code/model/dictionary/runtime/licence review. Models remain opt-in and checksum-verified.
- Tests: held-out CER/WER, exact-line, recall/IoU, false fast-path acceptance, abstention, native/browser parity, memory, cold/warm latency, bundle/model size and model lifecycle.
- Acceptance: one documented engine decision; thresholds declared before tuning; no quality/language claim without real data; no restricted model/code; PP-OCRv6 acquisition transport remains incomplete until implemented.

### APP-009 — Worker/progress/cancel
- P1 · L · Depends APP-003/007/008 · IN PROGRESS
- WASM in worker, transferable buffers, progress/cancel and teardown.
- Tests: UI responsiveness, cancel cleanup, crash recovery, memory leak regression.
- Acceptance: OCR does not block UI on supported browsers; tested fallback.
- **Progress/evidence:** raster queue items call the existing shared WASM service in a module worker; image buffers transfer to the worker and files are processed sequentially with per-file progress and cancellation. The production build path check passed, and the 18-scenario Chromium production-preview suite passes, including synthetic uppercase `A` recognition, same-origin-only WASM requests, cancellation, bounded queue cases, offline app reload, selected PDF page/range OCR, and worker crash recovery. A deliberately invalid first worker bundle reports the failed file, starts a replacement worker, and processes the next file. PDF results currently use raster pixels and do not preserve PDF-point mapping. Full job history, PDF page-level failure injection, memory regression and supported-browser QA remain open. The engine remains experimental.

### APP-010 — Region overlay and editor
- P1 · L · Depends APP-002/008 · IN PROGRESS
- Synchronized polygon/text selection; accepted/uncertain/rejected/edited states; edit/split/merge/delete/reorder/accept/reject; preserve raw output.
- Tests: pointer/keyboard parity, transforms, edit persistence and rerun conflicts.
- Acceptance: text maps to source geometry; edits not silently overwritten.
- **Progress/evidence:** raster OCR results show line regions over the source image, link region/line selection, expose current text editing, display an explicit review state and retain the original OCR text with a restore action. A rerun prompts before replacing edited text; Chromium verifies the user can cancel and keep edits. The complete 9-scenario Chromium production-preview suite passed. Polygon transforms, durable session edits, per-region decisions, line split/merge/delete/reorder and full keyboard/touch parity remain open.

### APP-011 — Copy/export
- P1 · M · Depends APP-010 · IN PROGRESS
- Whole/selection/page export; TXT/Markdown/versioned JSON. Searchable PDF is APP-023 after review and transform validation; CSV remains table-structure gated.
- Tests: round trip, Unicode, long text, ordering and region selection.
- Acceptance: reproducible exports; unavailable formats not advertised.
- **Progress/evidence:** the Web review workspace can copy reviewed text and download TXT or versioned `clearocr.review-export` JSON containing the canonical OCR document plus raw/current line text and review state. Filenames are normalized before download. The complete 9-scenario Chromium production-preview suite passed, including edited text, original text, review state and JSON export checks. Selection/page/Markdown export, Unicode/long-text/rerun cases and export parity through other adapters remain open.

## P11.3 — Local data/offline

### APP-012 — Local history/storage controls — IN PROGRESS
- P1 · L · Depends APP-005/010
- Memory-only default; explicit history opt-in; inspect/export/delete/clear and storage quota behavior.
- Tests: reload, eviction, partial writes, migration, cascade delete, quota, no log leakage.
- Acceptance: no persistence without consent; delete removes derived objects.
- **Progress/evidence:** added a responsive local document library with explicit IndexedDB opt-in, create/import Markdown/plain-text, filename-derived category suggestions with user override, safe Markdown preview/editor, Markdown and TXT export, per-document version history/restore, delete and clear controls, plus filename-only image/PDF source references. Storage is local and not encrypted; OCR output and source bytes are not created or persisted. `npm run verify` passes five Chromium browser scenarios for opt-in, editing, reload persistence, revision restore, filename classification, filename-only source references, PDF intake and cancellation. Eviction/quota behavior, IndexedDB migration, and integration with actual OCR job/result history remain open.

### APP-013 — PWA/service worker/update lifecycle
- P1 · L · Depends APP-003/009
- App-shell precache, versioned assets, offline status, update notice, safe activation and install enhancement.
- Tests: clean online/offline reload, migration, stale WASM, no doc caching and subpath routing.
- Acceptance: shell reloads offline; OCR offline only when engine/model assets are cached.
- **Progress/evidence:** the static app now emits a versioned service worker that precaches only the app shell and its self-hosted assets, including WASM and PDF.js files; it does not cache document URLs or POST requests. The worker serves cached app navigation/assets offline, removes superseded app caches on activation and waits for an explicit user action before `SKIP_WAITING`. A web app manifest and same-origin icon are emitted under `/ClearOCR/app/`. `npm run build:web`, the static-path verifier and a Chromium offline-reload/cache-scope test pass. Cross-browser/iOS/Android install behavior, forced update migration and memory/quota handling remain open; keep APP-013 in progress.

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
- **Progress/evidence:** the selected PDF page-range intake is exercised at a 320px Chromium viewport and remains visible, queueable and free of horizontal document overflow. iOS Safari/PWA, Android Chrome/PWA, broader assistive-technology, keyboard-overlay and low-memory checks remain open; APP-015 is not complete.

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

### APP-018 — Release gates, consolidation and publication
- P0 · L · Depends all prior
- Docs for features/inputs/limits/storage/licences/install/update/troubleshooting; release notes, changelog and rollback. Consolidate approved remote/local branch work without losing unique changes. Merge the release PR, verify GitHub Pages deployment, sync the separate GitHub Wiki from `wiki/`, and publish versioned artifacts.
- Tests: fresh-user walkthrough, links/support matrix, release SHA reproducibility, Pages/app URL smoke test, wiki source parity and clean-install checks.
- Acceptance: no planned capability appears available; exact SHA passes CI/platform QA; live site/app/docs/wiki match the release.

## P11.5 — First-class PDF support

### APP-019 — Shared document/page source contract — DONE
- P0 · L · Depends APP-002
- Add format-neutral document and page source metadata, page IDs/order, page dimensions, page boxes, rotation, pixel-space geometry and validated reversible source transforms. Add typed text origin/provenance so embedded text is not confused with OCR. Bump serialized schema when required and provide v1 compatibility/migration tests.
- Tests: raster identity transform; PDF points-to-pixels and inverse round trip; CropBox/MediaBox/rotation; mixed page sizes; schema v1 migration; invalid/singular transform rejection.
- Acceptance: one page input contract serves raster, PDF.js and PDFium; PDF parser/runtime types never leak into core domain types.
- **Evidence:** schema v2 carries raster/PDF source geometry, validated invertible raster-to-source transforms and explicit OCR/embedded-text origin. `read_document_json` migrates v1 raster documents without changing their pixel-box meaning. Tests cover v1 migration, identity and rotated PDF round trips, mixed raster page dimensions, invalid crop/singular transforms and embedded-text OCR-score rejection. Tests passed for core, app, CLI, server, MCP and WASM; core Clippy, core docs, WASM target check and workspace formatting passed.

### APP-020 — Browser PDF.js adapter — IN PROGRESS
- P0 · L · Depends APP-003/004/019
- Add pinned/self-hosted PDF.js display API and worker; support import, metadata, lazy thumbnails/page virtualization, page selection/ranges, render-to-bounded-raster and embedded text extraction. Resolve all worker/support asset paths under the GitHub Pages /ClearOCR/app/ subpath.
- Tests: digital/text PDF, image-only scan, mixed pages, Unicode text, rotated/cropped/mixed-size pages, worker cancellation/cleanup, offline asset availability, no remote document egress.
- Acceptance: browser PDF pages feed the shared page/OCR service locally; no parser/render work on main UI thread; no CDN dependency.
- **Progress/evidence:** pinned PDF.js 6.5.438 is bundled with self-hosted parser/renderer workers, CMaps, standard fonts and WASM helpers under `/ClearOCR/app/`. The UI opens a local PDF, navigates pages, renders a 2 MP bounded preview and explicitly extracts embedded text; limits are 64 MiB, 500 pages, 20,000 points per side and 40 million square points. Parser receives bytes only; no document URL is passed. A selected page or ordered range up to 20 pages can be rasterized sequentially and sent through the existing bounded queue into the shared OCR worker; each result uses raster-pixel coordinates and does not claim PDF-point mapping. Queue rejection stops additional rendering; individual page rendering errors are reported and do not discard earlier successful pages. Production-preview Chromium coverage passed all 18 current scenarios, including selected-page and ordered-range queue/OCR, reversed-range rejection and 320px mobile intake. PDF.js public page metadata exposes the effective visible page rectangle but not an exact public MediaBox/CropBox pair; do not fabricate those values for the shared contract. Embedded-text/OCR page policy, representative real-world/image-only/mixed/encrypted coverage, independent resource-limit tests, cross-browser/PWA acceptance, worker-only proof, injected page-failure evidence and exact source mapping remain open; APP-020 stays in progress.

### APP-021 — Native PDFium adapter — IN PROGRESS
- P0 · L · Depends APP-019
- Add optional clearocr-pdf crate using pinned pdfium-render and an explicitly resolved PDFium shared library. Expose page metadata, text extraction and bounded rasterization. Package pinned PDFium binaries for Windows/Linux with hashes and notices; no runtime download.
- Tests: Windows/Linux load, missing-library error, page raster, text extraction, crop/rotation, corrupted file, password handling, limits and shutdown.
- Acceptance: native CLI/desktop PDF processing uses the same page contract; image-only operation remains usable when PDF support is unavailable.
- **Progress/evidence:** added the optional `clearocr-pdf` crate with exact `pdfium-render = 0.9.8`, API bindings `pdfium_8179`, explicit library-path binding, bounded in-memory input/page/render limits, embedded-text extraction, RGBA page render, MediaBox/CropBox/rotation metadata and shared raster-to-PDF transforms. `cargo test -p clearocr-pdf` passes three unit tests for render caps, all four rotation transforms and missing explicit library errors; its gated integration test is ignored by default. The explicit Linux PDFium 8179 archive was downloaded for local validation only (SHA-256 `b4766a6bf2856efbcc6c3cc7d6ae9022bdc6bb36ddc1acdd92d1f1873f773f4b`). The gated test passed against that library for two-page embedded text, rotated page render and source geometry after separating displayed text coordinates from unrotated contract geometry. `cargo fmt --all -- --check` and `cargo clippy -p clearocr-pdf --all-targets -- -D warnings` pass. Windows runtime, source-pinned shipping assets, model/runtime notices, malformed/encrypted behavior and clean-install validation remain open; do not mark the native adapter production-ready.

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

### APP-027 — Licensed OCR corpus and reproducible benchmark harness — TODO
- P0 · L · Depends APP-001/002
- Build versioned corpus manifests, source-document-family IDs, SHA256 provenance, licence/permission records, ground-truth text/line geometry, and development/validation/held-out splits. Retain existing synthetic corpus as Tier A; expand controlled synthetic slices and add licensed public-domain/partner material as rights allow. Add deterministic scripts for CER/WER, exact-line, detection/IoU, false fast-path acceptance, accepted coverage, fallback/abstention, latency, memory and artifact measurements.
- Tests: manifest validation, hash verification, split-family isolation, deterministic generation/scoring, Unicode/raw-vs-normalized scoring, source geometry, and rejection of fixtures lacking rights metadata.
- Acceptance: every candidate is evaluated on identical frozen inputs; validation-only tuning and held-out test protocol is reproducible; reports include corpus/version/runtime/model hashes and provenance. Synthetic-only results are never presented as production accuracy.
- **Progress/evidence:** The corpus-manifest validator is now compiled and exported from `clearocr-core::vision` (it previously existed as an unreferenced source file). Validation checks schema version, rights metadata, split membership and exact split counts, source-family isolation, unique item IDs, normalized relative paths and SHA-256 shape; `verify_ocr_manifest_item` checks fixture bytes against the declared hash. `host-build-lease -- cargo test -p clearocr-core` passed 89 unit and 5 integration tests; Clippy with warnings denied, `cargo doc -p clearocr-core --no-deps`, `cargo fmt --all -- --check`, manifest-schema JSON parsing, and `npm run build:wasm` pass. The existing P11 manifest/scoring foundations remain synthetic-only. A licensed representative image corpus, ground-truth line geometry, source-family split audit and full benchmark report remain open, so APP-027 is not complete.

### APP-024 — Deterministic fast-path quality upgrade — TODO
- P0 · L · Depends APP-005/006/027
- Add bounded image diagnostics, adaptive preprocessing selection, deskew/morphology where justified, improved line/word segmentation, glyph normalization/features and limited split/merge hypotheses. Preserve source geometry and raw alternatives. Keep the 5×7 recognizer narrow until corpus evidence expands its scope.
- Tests: deterministic repeatability, quality slices, geometry round trips, malformed/resource limits, ablation of preprocessing stages, CER/WER and false acceptance.
- Acceptance: reproducible held-out benefit without regressions on unaffected inputs; no broad OCR claim.

### APP-025 — Pure-Rust general OCR feasibility spike — TODO
- P0 · L · Depends APP-007/027
- Compare `tesseract-core` 5.5.3-0, `tesseroxide` 0.1.0 and `ocrs` 0.14.0 with PP-OCRv6 Small. Verify Cargo registry resolution, code/model licences, Linux/Windows builds, wasm32/browser support, language coverage, region geometry, memory, cold/warm latency and model/runtime sizes. Select at most one general Rust fallback or record a no-go.
- Tests: identical licensed corpus, clean offline builds after explicit model acquisition, native/browser parity, no unintended C/C++ dependency, no silent network/model requests.
- Acceptance: source-backed comparison and a recorded selection/rejection; no dependency is integrated solely because it compiles.

### APP-026 — Calibrated region confidence and selective router — TODO
- P0 · L · Depends APP-008/024/025/027
- Add structured confidence evidence, calibration metadata, engine-attempt provenance and route reasons. Route only uncertain regions to the selected fallback; allow no-model abstention. Keep raw scores and score types separate; do not average incomparable engine scores.
- Tests: held-out calibration, false fast-path acceptance vs coverage, disagreement cases, deterministic routing, fallback cancellation, source geometry and no silent acceptance.
- Acceptance: risk/coverage and fallback/abstention are measured; schema migration preserves v1 meaning; no probability is exposed without calibration evidence.

### APP-028 — Public website, docs hub and app launch refresh — IN PROGRESS
- P1 · M · Depends APP-003/004/009/010/011
- Refresh `site/index.html`, `site/docs/`, `site/app/`, screenshots, support matrix, install/help links and project copy. Replace preview/coming-soon labels only after production OCR/PDF workflow passes acceptance. Confirm the production app and assets work at the GitHub Pages `/ClearOCR/app/` subpath.
- Tests: mobile/desktop browser checks, broken links, root/subpath asset resolution, clean reload, no CDN-only dependencies, truthful-copy review.
- Acceptance: public site, docs and app accurately reflect the shipped build and Pages deployment is verified after merge.
- **Progress/evidence:** extracted a shared site navigation/footer web component used by the landing page, docs hub, and app; app and docs include consistent Home/Docs/GitHub links, and footers now expose project, use, contribution, roadmap, license and release links. Landing status now identifies the browser app as an experimental local preview. App output is rebuilt at the `/ClearOCR/app/` subpath. Static served-route checks confirmed landing/docs relative links and common footer rendering. Release-readiness copy review and Pages deployment verification remain open.

## Execution order

1. APP-001/002 are complete; implement APP-003/004 production web foundation and responsive shell.
2. Implement APP-019 shared document/page contract and schema migration before exposing PDF geometry.
3. Implement APP-005 bounded intake/queue, then APP-020 browser PDF.js and APP-021 native PDFium adapters; add APP-022 embedded-text policy.
4. Complete APP-006 reversible image/PDF preparation and APP-007 engine registry.
5. Complete APP-027 corpus/benchmark baseline, then run APP-024 deterministic fast-path upgrade and APP-025 pure-Rust OCR feasibility; select at most one general fallback.
6. Complete APP-008 selected engine integration, then APP-026 confidence calibration and region routing.
7. Implement APP-009 worker/progress/cancel, APP-010 review/editor, APP-011 TXT/Markdown/JSON exports, then APP-023 searchable PDF export.
8. Complete APP-012/013/014 history, PWA/offline and model lifecycle.
9. Complete APP-015/016/017 accessibility, desktop host and Windows/Linux packaging.
10. Complete APP-028 website/docs/app launch refresh after feature acceptance.
11. Close APP-018 only after clean-install, security, licensing, release assets, PR merge, Pages deploy and wiki sync pass.

PDF ingestion is P0 first-class v1 scope. Searchable PDF output is P1 in the same release train but is gated on review and geometry evidence. Do not delay useful PDF import to finish PDF authoring/export.

Fake-provider UI fixtures are test-only and visibly labelled. APP-008 remains an independent quality/licensing gate.
