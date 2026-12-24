# ClearOCR — Release / PDF Application Handoff

**Branch:** release/pdf-application-prep  
**Base:** main at c87b0d043d67882d6f46602707daaa7db940b6ca  
**Status:** Implementation in progress. APP-003/004 are complete; APP-019 is the next atomic task.

## Copy/paste agent instructions

Implement the ClearOCR release plan on this branch. First read, in order:

1. docs/planning/RELEASE_PREPARATION_PLAN.md — authoritative phases, priorities and release gates.
2. docs/planning/PDF_SUPPORT_ARCHITECTURE.md and docs/decisions/ADR-0006-pdf-support-architecture.md — mandatory PDF design decisions.
3. docs/knowledge/PDF_SUPPORT_RESEARCH.md — source-backed library, version, licensing and security research.
4. docs/tasks/P11-ocr-application.md — atomic APP task IDs and acceptance tests.
5. docs/planning/APP_PRODUCT_SPEC.md, APP_UX_AND_INTERACTION.md, PWA_AND_PLATFORM_ARCHITECTURE.md, APP_CAPABILITY_MATRIX.md and RELEASE_CRITERIA.md.
6. docs/ARCHITECTURE.md, crates/clearocr-core/src/contract.rs, crates/clearocr-app/src/lib.rs, crates/clearocr-model/src/, current CI and site preview.

### Non-negotiable decisions

- PDF is first-class v1 input, multi-page and page-selectable.
- Browser: self-hosted PDF.js display API + worker. Native Windows/Linux: optional clearocr-pdf crate using pinned pdfium-render + pinned PDFium shared libraries.
- One shared document/page orchestration and versioned OcrDocument output. PDF parser types remain in adapters, not core result types.
- Preserve a reversible transform from page raster pixels to PDF page points, including CropBox, MediaBox, rotation and render DPI. Bump contract schema with v1 migration tests; do not silently redefine pixel boxes.
- Embedded PDF text is a distinct source (no fake OCR confidence). Support mixed documents page by page and explicit OCR over existing text.
- Never rasterize all pages into memory. Lazy thumbnails, one full-size page in flight initially, bounded page/job/byte/pixel/time/memory limits.
- No PDF JavaScript/actions, remote resources, URL following, attachment extraction or cloud rendering. Passwords are in-memory only; no bypass.
- Keep uploaded PDFs immutable. Searchable PDF is a new output and must disclose that source digital signatures are not retained/valid on the output.
- The existing PP-OCRv6 Rust prototype is not yet wired into clearocr-app. Integrate through the engine registry and real-world corpus gates; do not claim the current application already uses it.
- Preserve raster compatibility, current CLI/API image behavior, local-only defaults and macOS-deferred scope.
- P9 image understanding is post-v1. No extra framework or abstraction without a task/acceptance requirement.

### Execution order

1. Reconcile docs/status and implement APP-003/004 production TypeScript/Vite shell.
2. Implement APP-019 shared paged-document source contract and schema migration.
3. Implement APP-020 PDF.js browser adapter and APP-021 native PDFium adapter; add APP-022 embedded text extraction policy.
4. Add PDF coverage to CLI/HTTP/MCP and complete APP-005/006 import/preparation.
5. Implement APP-007 engine registry, then APP-008 real PP-OCRv6 integration and corpus validation.
6. Add APP-009 worker/progress/cancel, APP-010 review/editor, APP-011 exports and APP-023 searchable PDF output.
7. Complete APP-012/013/014 privacy/history/PWA/model lifecycle, then APP-015/016/017 platform packaging.
8. Close APP-018 only after clean-install, security, licensing, release artifacts and docs pass.

Deliver each smallest coherent vertical slice as a focused PR or commit. Update task evidence and handoff after each completed slice. Do not mark work done merely because it compiles.

### Validation expectations

Existing Rust commands remain mandatory:

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo doc --workspace --no-deps
    cargo check -p clearocr-wasm --target wasm32-unknown-unknown

Add web typecheck/lint/unit/build/browser tests. PDF tests must include text PDFs, image-only scans, mixed pages, rotated/cropped/mixed-size pages, Unicode, bad passwords, malformed PDFs, huge page boxes, page-count abuse, cancellation, memory bounds, source-coordinate round trips, and searchable-PDF verification in independent readers.

## Initial branch baseline

- Main CI run 51476230444 passed on the inspected main head: Ubuntu, Windows and WASM jobs succeeded.
- APP-001/002 are merged; schema v1 was present before this implementation work.
- The `/app/` route was a static HTML/CSS/JS preview before this implementation work.
- PP-OCRv6 inference code exists in clearocr-model, but OcrService still invokes the classical recognizer. Model acquisition transport remains unimplemented.
- P10's 14-image synthetic benchmark is not sufficient to claim production accuracy.
- PDF support is not implemented yet. This branch records a researched implementation plan only.

## Progress — 2026-12-23

- **APP-003/004 complete:** added the strict TypeScript/Vite application source under `web/app/`, a locked npm dependency graph, a production build to `site/app/`, CI verification, and Pages build integration for `/ClearOCR/app/`.
- Browser shell verification: `npm ci && npm run verify` passed. Playwright CLI checked `/ClearOCR/app/` at 320×760, 360×800, 768×1024 and 1280×900 with no horizontal overflow, verified mobile and desktop navigation, and confirmed visible keyboard focus. The generated app HTML has no CDN dependencies.
- Capability boundary: the shell and local-only preview queue work. OCR, PDF import, WASM execution, PWA installation and history persistence remain disconnected/planned. No OCR capability is marked available.
- **APP-019 complete:** core schema v2 has raster/PDF source metadata, validated affine mapping and explicit OCR/embedded-text origin. Tests cover v1 migration, mixed-size pages, identity/rotated transforms, invalid crop geometry and embedded-text score exclusion. `cargo test -p clearocr-core -p clearocr-app -p clearocr-cli -p clearocr-server -p clearocr-mcp -p clearocr-wasm`, core Clippy, core docs, WASM target check and `cargo fmt --all -- --check` passed. Full-workspace CI remains required before release. Next: APP-020/021 PDF adapters.
