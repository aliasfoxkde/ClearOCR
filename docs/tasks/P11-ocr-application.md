# P11 — OCR Application Productization

**Status:** In progress. APP-001 (capability matrix) and APP-002 (shared versioned OCR result/engine contract) are implemented and wired through CLI/HTTP/MCP/WASM with tests. The interactive UI shell preview remains design-only; OCR execution is not connected to the browser app yet.  
**Priority:** Product-critical.

Authority: [Product specification](../planning/APP_PRODUCT_SPEC.md), [UX specification](../planning/APP_UX_AND_INTERACTION.md), [PWA/platform architecture](../planning/PWA_AND_PLATFORM_ARCHITECTURE.md).

## Entry conditions

Start implementation from current main, not the diverged research PR. Read README, ARCHITECTURE, core/application contracts, docs/design, P11 docs and APP-DEVELOPMENT-HANDOFF. Current recognizer is experimental for clean uppercase Latin/digits. clearocr-model has no ONNX inference. PP-OCRv6 Small is only a candidate. Do not port/use OCRia-nano or licensed derivatives without separate written license.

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

### APP-004 — Responsive app shell
- P1 · M · Depends APP-003
- Workspace/history/models/settings/help; desktop side rail/mobile bottom nav; design tokens/theme/empty/loading/error states.
- Tests: component, keyboard and 320px/360px/tablet/desktop screenshots.
- Acceptance: no horizontal overflow, visible focus, no hover-only actions.

### APP-005 — Local file intake and queue
- P0 · L · Depends APP-004
- Picker/drop/paste/camera-gallery fallback/multi-select; content sniffing, bounds, reorder/remove, preview and URL lifecycle.
- Tests: malformed/empty/oversized/wrong MIME/TIFF fallback/duplicates/queue overflow/cleanup/mobile.
- Acceptance: no network request carries file contents; invalid item does not discard good items.

### APP-006 — Image/PDF preparation
- P1 · L · Depends APP-005
- Rotate/crop/deskew/scale/grayscale/threshold/brightness/contrast; immutable original and transform/source mapping. PDF is separately gated.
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
- Build licensed real-world corpus. Compare deterministic and license-cleared candidates. PP-OCRv6 Small only after revision/dictionary/runtime/licence review. Implement full detector/preprocess/crop/recognizer/decode. Models opt-in/checksummed.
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
- Whole/selection/page export; TXT/Markdown/versioned JSON; searchable PDF/CSV separately gated.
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

## Execution order

1. APP-001/002 and APP-003/004.
2. APP-005/006 import and preparation.
3. APP-007/008 engine and quality gates.
4. APP-009/010/011 worker, review and export.
5. APP-012/013/014 history, PWA and models.
6. APP-015/016/017/018 mobile, desktop and release.

Fake-provider UI fixtures are test-only and visibly labelled. APP-008 remains an independent quality/licensing gate.
