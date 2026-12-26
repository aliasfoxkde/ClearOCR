# P11 — OCR Application Productization

**Status:** In progress. APP-001/002, APP-003/004, APP-011, APP-013, APP-014, APP-019 and APP-022 are complete. The browser app runs the experimental deterministic OCR end to end: bounded raster intake/queue, a self-hosted WASM worker with cancellation and progress, synchronized region review overlay, copy/TXT/Markdown/versioned-JSON export with all/selection/page scopes (PR #42, 2026-12-25), a verified PP-OCRv6 Small model manager (APP-014), and PDF page rendering with embedded-text extraction and per-page OCR routing (APP-020/022). The PWA shell (APP-013) precaches the app and reports offline/update state. A PP-OCRv6 native inference prototype exists in clearocr-model; the explicit model download transport is implemented (PR #32) but the neural path is not yet wired into clearocr-app. PDF is a first-class v1 input target. This plan also includes deterministic fast-path improvements, pure-Rust LSTM feasibility, confidence-gated region routing and public website/app publication.
**Priority:** Product-critical.

Authority: [Release preparation plan](../planning/RELEASE_PREPARATION_PLAN.md), [Product specification](../planning/APP_PRODUCT_SPEC.md), [UX specification](../planning/APP_UX_AND_INTERACTION.md), [PWA/platform architecture](../planning/PWA_AND_PLATFORM_ARCHITECTURE.md), [PDF architecture](../planning/PDF_SUPPORT_ARCHITECTURE.md), [ADR-0006](../decisions/ADR-0006-pdf-support-architecture.md).

## Entry conditions

Start from this branch and preserve current main as the stable base. Read the release plan, PDF architecture/ADR/research, APP product/UX/PWA specs, core/application contracts and release handoff. The classical recognizer remains experimental. PP-OCRv6 inference prototype exists in clearocr-model but is not integrated or production-validated; the explicit model download transport is implemented (PR #32) but user-facing model management (APP-014) is not. Do not port/use OCRia-nano or licensed derivatives without separate written license.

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

### APP-005 — Local file intake and queue — IN PROGRESS
- P0 · L · Depends APP-004
- Picker/drop/paste/camera-gallery fallback/multi-select for raster and PDF; content sniffing, byte/page bounds, reorder/remove, lazy previews and URL lifecycle. PDF page selection/ranges and page-level errors are part of v1.
- Tests: malformed/empty/oversized/wrong MIME/TIFF fallback/duplicates/queue overflow/cleanup/mobile.
- Acceptance: no network request carries file contents; invalid item does not discard good items.
- **Progress/evidence:** bounded local raster queue with content sniffing, dimension limits, camera/clipboard intake, reorder and removal landed on main via PR #42 (2026-12-25). Playwright covers sniffing, invalid-neighbor isolation, paste intake and camera capture. PDF page selection/ranges and page-level errors landed on `feat/p11-completion` (2026-12-25): the PDF workbench accepts a page range (`1-3, 5` or `all`), renders each selected page to a bounded raster, and runs one recognition pass with per-page render-failure reporting, cancellation and a 20-page run bound. This also fixed a latent `renderPage` bug where rounding the scaled viewport up to whole pixels could exceed the raster pixel budget and fail OCR on valid pages. Mobile queue behavior remains open.

### APP-006 — Image/PDF preparation — DONE (web raster path)
- P0 · L · Depends APP-005/019
- Rotate/crop/deskew/scale/grayscale/threshold/brightness/contrast; immutable source and typed transform mapping. PDF pages preserve MediaBox/CropBox, rotation, raster size, render scale and reversible raster-pixel-to-PDF-point mapping.
- Tests: transform properties, coordinate round trip, PDF bounds, undo/reset.
- Acceptance: boxes map to original source; transforms never overwrite source.
- **Evidence (2026-12-25, branch `feat/p11-completion`):** Web raster preparation landed: `web/app/features/image-preparation.ts` provides right-angle rotation, crop, scale, grayscale+tonal (brightness/contrast/fixed threshold) transforms with an immutable source and a typed `TransformMapping` (`preparedToSource` scale/translate/rotation) plus `mapPointToSource`/`mapBoundsToSource` round-trip helpers. `web/app/features/local-queue.ts` wires preparation controls (rotation select, brightness/contrast/threshold sliders, reset) into the recognition run: prepared PNG bytes go to the OCR worker and recognized line/glyph bounds are mapped back to source coordinates before rendering. Source files are never overwritten. 9 Playwright E2E tests (`web/app/tests/image-preparation.spec.ts`) cover control visibility, enable/disable, reset, and OCR runs with rotation/tonal/threshold preparation; full suite 59/59 green. Remaining scope (deskew, arbitrary-angle rotation, PDF MediaBox/CropBox point mapping UI) stays open for the productivity workbench track.

## P11.2 — Recognition and review

### APP-007 — Engine provider/capability registry — DONE
- P0 · L · Depends APP-002
- Provider lifecycle, capability metadata, typed errors, progress/cancel hooks. Deterministic engine remains experimental.
- Tests: fake/unavailable provider, error isolation, capability selection and no-network.
- Acceptance: explicit, testable selection independent of UI/transport.
- **Evidence:** `EngineProvider`/`EngineRegistry` merged via PR #29 (`01f69f9`) with capability-based selection, typed errors and error isolation; wired into `OcrService` dispatch via PR #31 (`0335368`). Fake/unavailable provider and no-network tests pass.

### APP-008 — Production OCR engine decision/integration — IN PROGRESS
- P0 · XL · Depends APP-001/002/007/025
- Compare the deterministic fast path, selected pure-Rust LSTM candidate(s), PP-OCRv6 Small and optional ocrs on the same licensed corpus. Integrate selected provider(s) only after code/model/dictionary/runtime/licence review. Models remain opt-in and checksum-verified.
- Tests: held-out CER/WER, exact-line, recall/IoU, false fast-path acceptance, abstention, native/browser parity, memory, cold/warm latency, bundle/model size and model lifecycle.
- Acceptance: one documented engine decision; thresholds declared before tuning; no quality/language claim without real data; no restricted model/code. PP-OCRv6 acquisition transport is implemented (PR #32); the neural path is now wired into `clearocr-app` behind the `inference` feature (branch `feat/p11-completion`): `PpOcrV6Engine` registers as `ppocrv6-small-neural` in the `EngineRegistry`, converts line-centric neural output to the glyph-centric shared contract with documented synthesized-glyph semantics, and is gated on explicit model assets plus ONNX Runtime library. 10 unit tests cover the conversion logic. Adapter exposure landed on `feat/p11-completion` (2026-12-25): the CLI accepts `--engine <id>` (plus `--model-dir`/`--ort-lib` for the neural path), the HTTP API accepts an `engine` field in the request body (neural path configured via `CLEAROCR_MODEL_DIR`/`CLEAROCR_ORT_LIB`, returning 503 when assets are missing), and the MCP `ocr_image` tool accepts an `engine` argument; all three reject unknown engine ids and never silently fall back to classical. WASM stays classical-only by design (the neural engine declares `wasm: false`). Lean builds (`--no-default-features`) exclude the ONNX runtime, drop the neural engine from advertised engine lists, and report a clear error for the neural id; both default and lean configurations compile and pass their test suites (CLI 19/18, server 18/17, MCP 25 unit + 5 stdio). Tests: 3 new CLI engine-selection tests, 3 new server engine-selection tests, 3 new MCP engine tests (unknown id, neural-without-models, valid tool call with engine argument). Remaining: APP-025 pure-Rust comparison and real-world licensed-corpus validation.

### APP-009 — Worker/progress/cancel — IN PROGRESS
- P1 · L · Depends APP-003/007/008
- WASM in worker, transferable buffers, progress/cancel and teardown.
- Tests: UI responsiveness, cancel cleanup, crash recovery, memory leak regression.
- Acceptance: OCR does not block UI on supported browsers; tested fallback.
- **Progress/evidence:** self-hosted WASM worker with cancellation, progress and teardown landed via PR #42 (2026-12-25); Playwright covers worker execution and cancel-leaves-workspace-usable. Crash recovery and memory-leak regression landed on `feat/p11-completion` (2026-12-25): a corrupt-but-sniffable PNG exercises the worker error-response path and asserts the run finishes, the failure is reported per file, and the workspace stays usable; a repeated-run test instruments `URL.createObjectURL`/`revokeObjectURL` and asserts the live object-URL count stays bounded across three sequential runs instead of growing per run.

### APP-010 — Region overlay and editor — IN PROGRESS
- P1 · L · Depends APP-002/008
- Synchronized polygon/text selection; accepted/uncertain/rejected/edited states; edit/split/merge/delete/reorder/accept/reject; preserve raw output.
- Tests: pointer/keyboard parity, transforms, edit persistence and rerun conflicts.
- Acceptance: text maps to source geometry; edits not silently overwritten.
- **Progress/evidence:** synchronized image-region overlay and editable text review landed via PR #42 (2026-12-25); raw output is preserved and reruns confirm before replacing edits. Split/merge/delete/reorder and pointer/keyboard parity landed on `feat/p11-completion` (2026-12-25): the review list is now re-rendered from the reviewed-line model (the single source of truth), so split-at-caret, merge-down, delete, and move up/down mutate the model and rebuild both the text rows and the source-region overlay in sync. Playwright covers split/merge/delete/reorder with pointer and keyboard parity (Enter on a focused source region selects the matching row).

### APP-011 — Copy/export — DONE
- P1 · M · Depends APP-010
- Whole/selection/page export; TXT/Markdown/versioned JSON. Searchable PDF is APP-023 after review and transform validation; CSV remains table-structure gated.
- Tests: round trip, Unicode, long text, ordering and region selection.
- Acceptance: reproducible exports; unavailable formats not advertised.
- **Progress/evidence:** copy, TXT download and versioned `clearocr.review-export` JSON download landed via PR #42 (2026-12-25); Playwright asserts the export schema. Markdown export landed 2026-12-25: `markdownProjection()` emits one `#` heading per source file, `## Page N` headings only for multi-page documents, and each reviewed line as its own paragraph; Playwright asserts the `.md` download filename, heading and line content. Selection/page-scoped export landed 2026-12-25: per-line export checkboxes, an export-scope selector (All lines / Selected lines (N) / per-document page scopes keyed by stable document id), scope-aware TXT/Markdown/JSON projections, and an empty-selection guard that notifies instead of downloading. Playwright covers selection-scoped export, page-scoped export across documents, Unicode round-trip (TXT + JSON), long-text integrity and review ordering; the full 35-test e2e suite passes.

## P11.3 — Local data/offline

### APP-012 — Local history/storage controls — IN PROGRESS
- P1 · L · Depends APP-005/010
- Memory-only default; explicit history opt-in; inspect/export/delete/clear and storage quota behavior.
- Tests: reload, eviction, partial writes, migration, cascade delete, quota, no log leakage.
- Acceptance: no persistence without consent; delete removes derived objects.
- **Progress/evidence:** the local library now appears as Studio with explicit IndexedDB opt-in, create/import Markdown/plain-text, filename-derived classification suggestions with user override, bounded user-authored tags, searchable metadata, source filename and creation/update metadata, safe Markdown preview/editor, Markdown/TXT export, and revision restore. Tag edits are included in revisions. Image/PDF references still retain the filename only; OCR output and source bytes are not stored. Storage is local and not encrypted. Browser tests cover Studio editing, metadata, tag persistence/search/revision restore, filename classification, filename-only source references, PDF intake and cancellation. Added `tests/storage.spec.ts` (5 tests) covering the acceptance gates: no IndexedDB database is created before opt-in consent; deleting a document cascade-removes its revision history; revision history is capped at 20; Markdown above the 1 MB limit is rejected with an error; and no document content is written to the console. Eviction/quota behavior under browser storage pressure, IndexedDB schema migration, and OCR job/result history integration remain open.

### APP-013 — PWA/service worker/update lifecycle — DONE
- P1 · L · Depends APP-003/009
- App-shell precache, versioned assets, offline status, update notice, safe activation and install enhancement.
- Tests: clean online/offline reload, migration, stale WASM, no doc caching and subpath routing.
- Acceptance: shell reloads offline; OCR offline only when engine/model assets are cached.
- **Progress/evidence:** the app-shell service worker, web app manifest, network-status pill, update notice and install prompt landed on `feat/p11-completion`. The `clearocr-pwa` Vite plugin precaches the built shell under a content-hash cache name and rewrites `sw.js` at build time; activation is conservative (no silent `skipWaiting`, user-initiated reload via the update notice). Cross-origin, non-GET and blob:/data: requests are never cached, so no document content can enter a cache. Playwright (`tests/pwa.spec.ts`, 7 tests) covers the online/offline pill, service-worker registration and script availability at the `/ClearOCR/app/` subpath, manifest validity, the hidden update/install controls on a fresh load, and the install-time precache (index.html + JS/CSS bundles cached under the app scope, nothing outside it). A literal offline-reload assertion is not reliable under Playwright: `context.setOffline()`/`route.abort()` intercept at the browser network layer below the service worker, so the worker never serves the cached navigation; the precache contents are the testable mechanism and are asserted instead.
- **Evidence (2026-12-25, `feat/p11-completion`):** two further acceptance gates landed. A no-document-caching test runs the real local PDF pipeline (load the fixture, extract embedded text) and then inspects every `clearocr-app-*` cache, asserting no entry is a `blob:`/`data:`/document URL and no cached response body contains the document's distinctive text — so user document content can never enter a cache. A migration test seeds a stale `clearocr-app-stalebuild000` cache, forces a fresh install+activate cycle (unregister + reload), and asserts the stale cache is deleted on activation, so a previous build's WASM/bundles never linger and the page cannot serve a mixed old/new shell. The deterministic OCR WASM engine is precached, so deterministic OCR works offline; neural model assets are explicitly downloaded via the model manager (APP-014) and are not precached, so neural OCR offline requires the model to be present. Full Playwright suite passes (46 tests); typecheck and lint are clean.

### APP-014 — Model manager/cache — DONE
- P1 · L · Depends APP-007/008/013
- Model source/revision/licence/size/hash; explicit confirmation, streaming/cancel, SHA validation, atomic install, quota/update/remove.
- Tests: bad hash, mismatched pair, archive traversal, interruption, offline load, remove/quota.
- Acceptance: no hidden download; only license-cleared models obtainable.
- **Progress/evidence:** `web/app/features/model-manager.ts` pins the PP-OCRv6 Small manifest (det.onnx, rec.onnx, rec.yml; Apache-2.0; pinned Hugging Face revisions; SHA-256 + size per artifact). Downloads require an explicit `window.confirm`; nothing is fetched on load. Each artifact is streamed with progress, size-checked, then SHA-256-verified; the cache is written only after every artifact verifies, so a mismatch, network failure or cancel leaves the cache untouched (atomic install). Cancel aborts the in-flight fetch. Remove deletes the whole `clearocr-models-v1` bucket; the Models view shows license, publisher, per-artifact size/digest, storage-quota estimate and an Installed/Partial/Not-installed badge. A documented debug seam (`window.__clearocrModelManager`) exposes the acquisition primitives for automated tests. Playwright (`tests/model-manager.spec.ts`, 6 tests) covers: pinned manifest rendering with zero unconfirmed requests; checksum-mismatch rejection with an empty cache; size-mismatch rejection; verified install → offline cache load → remove; cancel mid-download stores nothing; and the full UI download → Installed → Remove flow. `npm run lint`, `npm run typecheck`, `vite build` and `npx playwright test` (31 passed) all green on 2026-12-25.

## P11.4 — Platform/release

### APP-015 — Mobile/accessibility — IN PROGRESS
- P1 · L · Depends APP-004 through APP-014
- Touch, safe areas, camera/gallery, mobile editor, screen-reader states, reduced motion, zoom and low-memory devices.
- Tests: iOS Safari/PWA, Android Chrome/PWA, desktop Chromium/Firefox/Edge; automated and manual accessibility.
- Acceptance: critical workflow passes at 320px; keyboard does not cover editor/export.
- **Progress/evidence (2026-12-25, `feat/p11-completion`):** automated accessibility hardening landed: `aria-current="page"` now tracks the active view across all three nav containers (desktop nav, side rail, mobile bottom nav) instead of only the desktop nav; body bottom padding and topbar padding honor `env(safe-area-inset-*)` so the fixed mobile nav and sticky topbar never collide with iOS home indicators/notches; `(pointer:coarse)` media query raises touch targets (mobile nav, review decision/operation buttons, secondary/text/icon buttons) to ≥40–44px. New `web/app/tests/accessibility.spec.ts` (5 Playwright tests) covers aria-current tracking across nav containers, zero horizontal overflow at 320px, mobile nav usability at 320px, keyboard `:focus-visible` outline via real Tab navigation, and reduced-motion transition collapse. Full suite 64/64 green. Remaining: real iOS Safari/Android Chrome device passes, Firefox/Edge matrix, and low-memory device validation — these need physical devices/browsers not available in this environment.

### APP-016 — Desktop host decision/prototype — DECISION RECORDED; PROTOTYPE PENDING
- P1 · L · Depends APP-003/007
- Prototype Tauri 2 reusing same UI/service; review WebView2/Linux WebKit, CSP, filesystem scope, native dialogs and updater.
- Tests: clean Windows VM/two Linux distributions, native-vs-CLI parity, no localhost listener.
- Acceptance: ADR chooses Tauri or tested alternative; no second OCR implementation.
- **Evidence (2026-12-25, `feat/p11-completion`):** [ADR-0007](../decisions/ADR-0007-desktop-host-selection.md) records the decision: **Tauri 2 selected** as desktop host. Rationale: in-process `clearocr-app` reuse (no second OCR implementation, ADR-0002), unchanged TypeScript UI reuse, Rust-first alignment, WebView2/WebKitGTK coverage matching the Windows/Linux-only v1 scope, first-party dialog/fs/updater plugins, small footprint vs Electron. Alternatives (Electron, PWA-only, Neutralino) rejected with recorded reasons. Implementation constraints (narrow commands, explicit dialogs, platform data dirs, restricted CSP, shared code paths, explicit model acquisition) are carried into the ADR. Remaining: the Tauri 2 prototype scaffold and the clean-VM validation gates (Windows WebView2, two Linux distributions with WebKitGTK OffscreenCanvas/canvas parity, updater/signing, offline install) — these require VM/GUI infrastructure not available in this environment and are explicit prerequisites for APP-017 packaging.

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
- **Progress/evidence:** pinned PDF.js 6.5.438 is bundled with self-hosted parser/renderer workers, CMaps, standard fonts and WASM helpers under `/ClearOCR/app/`. The UI opens a local PDF, navigates pages, renders a 2 MP bounded preview and explicitly extracts embedded text; limits are 64 MiB, 500 pages, 20,000 points per side and 40 million square points. Parser receives bytes only; no document URL is passed. `npm run verify` passes, including Chromium E2E against the built production preview at `/ClearOCR/app/`. Tests cover a locally generated two-page fixture with a CropBox, page rotation and Unicode text, page rendering, embedded-text extraction, parser/renderer worker requests, same-origin-only requests, rendering cancellation and malformed PDF rejection. Added image-only (empty-text-layer), mixed text/image-only (mixed-text-and-image) and AES-256 password-protected (encrypted-password) fixtures; a password-protected PDF now surfaces a stable "password-protected" message instead of a raw PDF.js error, and per-page extraction correctly reports "no embedded text" on image-only pages. A manual responsive check also passed at 320/360/768/1280px. This is an inspection slice, not OCR input integration. Public PDF.js page metadata exposes the effective visible page rectangle but not an exact public MediaBox/CropBox pair; do not fabricate those values for the shared contract. Representative real-world PDF coverage, independent resource-limit tests, cross-browser/PWA acceptance and worker-only proof remain open.

### APP-021 — Native PDFium adapter — IN PROGRESS
- P0 · L · Depends APP-019
- Add optional clearocr-pdf crate using pinned pdfium-render and an explicitly resolved PDFium shared library. Expose page metadata, text extraction and bounded rasterization. Package pinned PDFium binaries for Windows/Linux with hashes and notices; no runtime download.
- Tests: Windows/Linux load, missing-library error, page raster, text extraction, crop/rotation, corrupted file, password handling, limits and shutdown.
- Acceptance: native CLI/desktop PDF processing uses the same page contract; image-only operation remains usable when PDF support is unavailable.
- **Progress/evidence:** added the optional `clearocr-pdf` crate with exact `pdfium-render = 0.9.8`, API bindings `pdfium_8179`, explicit library-path binding, bounded in-memory input/page/render limits, embedded-text extraction, RGBA page render, MediaBox/CropBox/rotation metadata and shared raster-to-PDF transforms. `cargo test -p clearocr-pdf` passes three unit tests for render caps, all four rotation transforms and missing explicit library errors; its gated integration test is ignored by default. The explicit Linux PDFium 8179 archive was downloaded for local validation only (SHA-256 `b4766a6bf2856efbcc6c3cc7d6ae9022bdc6bb36ddc1acdd92d1f1873f773f4b`). The gated test passed against that library for two-page embedded text, rotated page render and source geometry after separating displayed text coordinates from unrotated contract geometry. `cargo fmt --all -- --check` and `cargo clippy -p clearocr-pdf --all-targets -- -D warnings` pass. Windows runtime, source-pinned shipping assets, model/runtime notices, malformed/encrypted behavior and clean-install validation remain open; do not mark the native adapter production-ready.

### APP-022 — Embedded-text extraction and per-page routing — DONE
- P1 · M · Depends APP-020/021
- Offer Extract embedded text and Run OCR separately. Mixed documents choose per page; preserve extraction source, positions, reading order and warnings. Re-OCR is explicit and does not silently duplicate existing text. Scores remain absent for embedded text.
- Tests: valid ToUnicode mappings, missing/bad mappings, reversed or column reading order, empty/bad hidden layers, duplicate prevention and OCR fallback.
- Acceptance: text provenance is explicit and no extracted text is falsely represented as OCR confidence.
- **Progress/evidence:** embedded-text extraction and per-page routing landed on `feat/p11-completion` (2026-12-25). `LocalPdfDocument.extractText` returns PDF.js text items with position (`transform`), `hasEOL` and `dir`; `reconstructReadingOrder` groups items into lines by vertical position (preferring the `hasEOL` flag, falling back to a median-glyph-height y-proximity threshold), sorts each line left-to-right, and orders lines top-to-bottom. The Extract button labels the result as embedded text with the page number and an explicit "not OCR" provenance note; Run OCR remains a separate explicit action. The synthetic two-page fixture was regenerated with a two-column layout and Unicode text; Playwright verifies column reading order (left column precedes right within a shared row, bottom line last) and the not-OCR provenance label.
- **Evidence (2026-12-25, `feat/p11-completion`):** the reading-order heuristic was extracted into a pure, dependency-free module `web/app/features/pdf-reading-order.ts` (re-exported from `pdf-document.ts`) so it is unit-testable in Node without a rendered page, and hardened to sanitize malformed PDF.js transforms (NaN/missing/short `transform` entries) to finite coordinates so grouping and sorting stay deterministic and never throw. New unit tests (`web/app/tests/pdf-reading-order.spec.ts`, 7 tests) cover reversed content-stream order, left-to-right within-line sorting, two-column row interleaving, `hasEOL`-forced breaks, empty/whitespace-only input, malformed transforms, and the median-glyph-height fallback. New e2e coverage adds a re-OCR duplicate-prevention test (re-running OCR on the same page replaces the prior result via the replace-matching file-name key, never duplicating) and an empty-text-layer test using a new image-only fixture `empty-text-layer.pdf` (ReportLab 4.4.10, vector graphics only) that asserts extraction reports "No embedded text found on this page … not OCR" instead of fabricating output. Full Playwright suite passes (44 tests); typecheck, lint, `vite build` and `verify-web-build.mjs` are clean.

### APP-023 — Searchable PDF export — DONE
- P1 · XL · Depends APP-010/011/019/020/021/022
- Produce a new PDF with original visual page content preserved and reviewed OCR text as an invisible/searchable layer, aligned through the validated PDF-point transform. Support mixed embedded-text/OCR pages without duplication. Do not overwrite source.
- Tests: searchable text, Unicode/font coverage, page size/order/rotation preservation, geometry alignment, text edits, mixed pages and visual regression in at least two independent PDF readers.
- Acceptance: export is searchable, visually unchanged within agreed tolerance, uses reviewed text by default, and clearly discloses that original digital-signature validity is not retained. No PDF/A or PDF/UA claim without separate conformance validation.
- **Progress/evidence (branch `feat/p11-completion`, 2026-12-25):** the export path is implemented and exercised by e2e tests. New `web/app/features/searchable-pdf.ts` builds the output with `pdf-lib` 1.17.1 (added as a pinned dependency): each recognized page is copied from the original document to preserve artwork, then an invisible text layer (PDF text rendering mode 3) of the reviewed lines is overlaid. Recognized line bounds are captured in raster pixels at OCR render time; the PDF.js viewport transform recorded for that render is inverted (`invertViewportTransform`) to map them back to unrotated PDF user-space points, and each line's four corners are mapped so the box stays axis-aligned under rotation. A page that already carries embedded text is copied as-is and never re-layered, so mixed documents never gain duplicate text. Text is drawn with the Helvetica standard font; code points outside WinAnsi/CP1252 are replaced with "?" so the encoder never aborts. `LocalPdfDocument` keeps an independent copy of the source bytes (PDF.js detaches the supplied buffer) and `renderForOcr` now returns the viewport transform alongside the canvas; `pdf-intake.ts` threads a per-page `PdfSourceGeometry` (shared source bytes, page index, raster size, transform, `hadEmbeddedText`) through `recognizePdfPage`/`recognizePdfPages` into the review model. The export button discloses that digital signatures in the source file are not retained.
- **Verification:** `npm run typecheck` and `npm run lint` pass; `web/app/tests/pdf-intake.spec.ts` (9 tests) passes, including "exports a searchable PDF that preserves artwork and adds an invisible text layer" and "exports a mixed PDF without duplicating the embedded-text page's layer" (the latter asserts the embedded-text page gains no `3 Tr` operator while the image-only page does). The web bundle is rebuilt at the `/ClearOCR/app/` subpath.
- **Known limitations (recorded, not hidden):** (1) text orientation on rotated pages (`/Rotate != 0`) is approximate — positions are correct but the glyph baseline is drawn horizontally in user space; (2) only pages the user explicitly OCR'd receive a layer; (3) the invisible layer uses the Helvetica standard font, so non-Latin scripts are not covered.
- **Visual regression harness (2026-12-26, `research/paddleocr-ecosystem-enhancements`):** `experiments/searchable-pdf-visual/` closes the remaining acceptance gap. `export-searchable.mjs` reproduces the browser pipeline's OCR raster geometry (PDF.js viewport scale selection: max 4x, 2 MPixel budget, 0.98 shrink loop), synthesizes realistic review lines per page, detects `hadEmbeddedText` with PDF.js `getTextContent`, builds the export with the real `buildSearchablePdf` module, and verifies alignment by decoding the exported content streams (pdf-lib, FlateDecode) and checking every line's expected baseline — computed with an independent inverse viewport transform — appears as a `Tm` operator within 0.5 pt. `visual_regression.py` renders each source/export pair at 150 DPI in two independent readers (PyMuPDF and Poppler/pdftoppm) and asserts mean absolute pixel difference <= 0.5/255 and differing pixels <= 0.05% at an 8/255 threshold. Tolerance rationale: the export copies content streams verbatim and appends only render-mode-3 operators, so a correct reader must produce identical pixels; tolerances absorb renderer non-determinism only.
- **Evidence (2026-12-26):** both fixtures (`empty-text-layer.pdf` vector-only, `mixed-text-and-image.pdf` embedded-text + image-only pages) pass in both readers with worst mean diff 0.0; alignment read-back max error 0 pt, 0 missing lines. Negative control: flipping the layer's render mode 3 -> 0 in the exported stream makes text visible and the harness measures mean diff 10.6/255 with 6.3% differing pixels — far beyond tolerance, confirming sensitivity. Recorded in `experiments/searchable-pdf-visual/README.md` and `output/report.json`.
- **Remaining acceptance gaps:** none for the visual-regression criterion; APP-023 acceptance is met (searchable, visually unchanged within measured tolerance, reviewed text by default, signature-validity disclosure in the export UI).

### APP-027 — Licensed OCR corpus and reproducible benchmark harness — IN PROGRESS
- P0 · L · Depends APP-001/002
- Build versioned corpus manifests, source-document-family IDs, SHA256 provenance, licence/permission records, ground-truth text/line geometry, and development/validation/held-out splits. Retain existing synthetic corpus as Tier A; expand controlled synthetic slices and add licensed public-domain/partner material as rights allow. Add deterministic scripts for CER/WER, exact-line, detection/IoU, false fast-path acceptance, accepted coverage, fallback/abstention, latency, memory and artifact measurements.
- Tests: manifest validation, hash verification, split-family isolation, deterministic generation/scoring, Unicode/raw-vs-normalized scoring, source geometry, and rejection of fixtures lacking rights metadata.
- Acceptance: every candidate is evaluated on identical frozen inputs; validation-only tuning and held-out test protocol is reproducible; reports include corpus/version/runtime/model hashes and provenance. Synthetic-only results are never presented as production accuracy.
- **Progress/evidence (branch `feat/p11-completion`):** Tier-A synthetic corpus (14 documents, 11 slices) retained. Added `corpus/build_manifest.py` deriving a fixture-format `corpus_manifest.json` (rights/provenance/split per fixture, family-isolated splits, SHA-256 verified) from `ground_truth.json`; `run_benchmark.py` orchestrating validate → pipeline → score → hashed report (corpus manifest/GT/image hashes, model ONNX hashes, runtime identity, exact commands, synthetic-data caveat); `corpus/test_benchmark_harness.py` wired into CI as a `corpus-harness` job. Split-aware scoring landed: `score.py --manifest/--split` aggregates per split and restricts to one split, and `run_benchmark.py --split` produces split-tagged reports, so the held-out-only evaluation protocol is reproducible (held-out split = latin_2/receipt/japanese, 100% exact-line, 0% CER/WER). Full end-to-end run reproduces the FP32 Small baseline (100% exact-line, 0% CER/WER). False-fast-path/abstention metrics landed: `score.py` now reports per-slice/per-split `abstention_rate` (GT lines with no matched detection), `false_accept_rate` (matched but misrecognized lines) and `low_confidence_rate` (matched lines below `--score-threshold`, default 0.5), with 4 new unit tests (21 total). The scorer's IoU gained a dependency-free Sutherland-Hodgman fallback so the CI harness runs on a bare interpreter. Fixed a real bug in `native/pipeline.py`: `ctc_decode` softmaxed over the time axis instead of the charset axis, collapsing every CTC confidence to ~0.0001; after the fix the Small baseline's mean max-softmax confidence is ~0.06 (median ~0.02), i.e. the model is markedly overconfident in its argmax — a calibration input for APP-026. Remaining: Tier-B expanded synthetic slices, Tier-C licensed real-world material.

### APP-024 — Deterministic fast-path quality upgrade — IN PROGRESS (corpus-gated)
- P0 · L · Depends APP-005/006/027
- Add bounded image diagnostics, adaptive preprocessing selection, deskew/morphology where justified, improved line/word segmentation, glyph normalization/features and limited split/merge hypotheses. Preserve source geometry and raw alternatives. Keep the 5×7 recognizer narrow until corpus evidence expands its scope.
- Tests: deterministic repeatability, quality slices, geometry round trips, malformed/resource limits, ablation of preprocessing stages, CER/WER and false acceptance.
- Acceptance: reproducible held-out benefit without regressions on unaffected inputs; no broad OCR claim.
- **Status (2026-12-25, `feat/p11-completion`):** the bounded-diagnostics foundation is complete: `clearocr-core::vision::diagnostics` computes brightness, contrast, sharpness (Laplacian variance), clipping ratio, bounded skew estimate (±5°, downsampled search) and text-scale estimate — all deterministic, advisory, `None` when unavailable — and `OcrService::recognize_document` attaches them to every recognized `PageResult.diagnostics`. The classical engine already implements Otsu binarization, connected-component segmentation with size filtering, wide-component valley splitting, vertical-overlap line grouping and space insertion, with 15 unit tests covering pipeline behavior, abstention, resource limits and segmentation.
- **Scope expansion (2026-12-25, user-approved):** the 5×7 template alphabet expanded from 36 (A-Z, 0-9) to 62 templates: +26 lowercase (a-z). Punctuation was designed and then **removed**: solid 3×3 blobs normalize to fully-inked blocks and become false-accept magnets for dust/noise (geometrically ambiguous at template resolution); the engine abstains instead. Design verified by `experiments/paddleocr/corpus/design_alphabet.py`: min pairwise Hamming distance ≥ 3 over the shipped 62. Regression tests: `expanded_alphabet_is_present_and_classifiable` (all 62 classify in isolation) and `every_template_round_trips_through_full_pipeline` (all 62 survive binarize → segment → classify at 2px/cell). Scope claims updated in `EngineDescriptor.scripts`, MCP tool description, web app copy, ARCHITECTURE.md, ROADMAP.md, RELEASE_ARTIFACTS.md and OCR_ENGINE_CANDIDATES.md.
- **Known limitation (recorded, not hidden):** the bbox-stretch classifier distorts narrow glyphs (e.g. '1' at 3px wide samples to a pattern matching 'J'); thin-stroke templates fragment under the component filter at 1px/cell. The engine's guarantee is exact-template rendering, not arbitrary fonts. Real-font accuracy requires the neural path (APP-008) or a future feature-based classifier.
- **Corpus gate (recorded, not fabricated):** the acceptance criterion "reproducible held-out benefit" for preprocessing/segmentation upgrades requires a corpus matched to the engine's scope. The existing Tier-A corpus (`experiments/paddleocr/corpus`) is neural-scope (real fonts, mixed case) and cannot score the 5×7 engine; a template-rendered slice would be circular (templates matched against templates). Adaptive preprocessing selection, deskew application, morphology and segmentation upgrades remain **blocked on corpus evidence** and are not implemented speculatively.

### APP-025 — Pure-Rust general OCR feasibility spike — DONE (no-go recorded)
- P0 · L · Depends APP-007/027
- Compare `tesseract-core` 5.5.3-0, `tesseroxide` 0.1.0 and `ocrs` 0.14.0 with PP-OCRv6 Small. Verify Cargo registry resolution, code/model licences, Linux/Windows builds, wasm32/browser support, language coverage, region geometry, memory, cold/warm latency and model/runtime sizes. Select at most one general Rust fallback or record a no-go.
- Tests: identical licensed corpus, clean offline builds after explicit model acquisition, native/browser parity, no unintended C/C++ dependency, no silent network/model requests.
- Acceptance: source-backed comparison and a recorded selection/rejection; no dependency is integrated solely because it compiles.
- **Evidence (branch `feat/p11-completion`, 2026-12-25):** source/license/build investigation completed (read-only) and recorded in `docs/knowledge/OCR_ENGINE_CANDIDATES.md` ("Feasibility spike results and decision"). All three candidates are pure Rust, permissively licensed (Apache-2.0 / MIT OR Apache-2.0), and return word/line geometry; none links Tesseract/Leptonica C/C++. **Decision: no-go for immediate integration.** Rationale: (1) the accuracy gate is blocked — no Tier-C licensed corpus exists (APP-027), so no engine can be selected on evidence; (2) `tesseract-core`/`tesseroxide` are weeks-old single-maintainer ports with negligible adoption (~21/~50 downloads) — unacceptable maturity risk; (3) `ocrs` overlaps the already-selected PP-OCRv6 neural path (APP-008) and is an "early preview". `ocrs` 0.14.0 is recorded as the strongest future candidate (most mature: 22 releases, ~988k downloads, explicit wasm support) with explicit re-evaluation triggers (Tier-C corpus, PP-OCRv6 production validation, clean offline+wasm build, early-preview caveat resolved). Gated and not run: corpus benchmark, runtime/memory measurements, Windows/browser parity (require licensed corpus and target hardware). The two-path architecture (deterministic fast path + PP-OCRv6 Small) is retained; no third engine is added.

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
4. APP-007 engine registry is complete; APP-006 web raster preparation is complete (2026-12-25). Remaining APP-006 scope (deskew, arbitrary-angle rotation, PDF point-mapping UI) stays on the productivity workbench track.
5. Complete APP-027 corpus/benchmark baseline, then run APP-024 deterministic fast-path upgrade and APP-025 pure-Rust OCR feasibility; select at most one general fallback.
6. Complete APP-008 selected engine integration, then APP-026 confidence calibration and region routing.
7. Implement APP-009 worker/progress/cancel, APP-010 review/editor, APP-011 TXT/Markdown/JSON exports, then APP-023 searchable PDF export.
8. Complete APP-012/013/014 history, PWA/offline and model lifecycle.
9. Complete APP-015/016/017 accessibility, desktop host and Windows/Linux packaging.
10. Complete APP-028 website/docs/app launch refresh after feature acceptance.
11. Close APP-018 only after clean-install, security, licensing, release assets, PR merge, Pages deploy and wiki sync pass.

PDF ingestion is P0 first-class v1 scope. Searchable PDF output is P1 in the same release train but is gated on review and geometry evidence. Do not delay useful PDF import to finish PDF authoring/export.

Fake-provider UI fixtures are test-only and visibly labelled. APP-008 remains an independent quality/licensing gate.
