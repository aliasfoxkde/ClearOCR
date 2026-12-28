# ClearOCR — PDF Application and Release Preparation Plan

**Status:** Browser P11 workflow implementation is substantially complete; release acceptance remains open. Native PDFium packaging, clean-VM desktop validation, GUI installers, adequate multi-family corpus validation/held-out evaluation and exact-source release publication are still gated. Tier-C now has split labels and a descriptive single-family held-out score; it remains below the ≥50-document/≥5-family acceptance target.
**Baseline:** main at c87b0d043d67882d6f46602707daaa7db940b6ca (PR #23 merged).  
**Branch:** release/pdf-application-prep  
**Scope:** first-party functional application, first-class multi-page PDF input, OCR engine integration, review/export, web/PWA and Windows/Linux distribution.

## Product call

Build one cohesive local-first OCR application. PDF is a first-class v1 input, not an optional research feature. Keep implementation lean and phase-gated:

- PDF.js + worker for browser/PWA.
- PDFium + pdfium-render behind optional clearocr-pdf for native targets.
- One format-neutral page/job interface and one versioned OCR result contract.
- Embedded PDF text extraction is separate from OCR and explicitly attributed.
- PP-OCRv6 Small remains the leading existing model-based candidate, subject to real-world corpus, licence, runtime and parity gates.
- Evaluate pure-Rust Tesseract LSTM ports (`tesseract-core`, `tesseroxide`) and `ocrs` as general CPU fallbacks; do not adopt overlapping engines without measured benefit.
- Improve the deterministic path as a narrow fast path with diagnostics, adaptive preprocessing, better segmentation and explicit abstention; it is not general OCR.
- Route uncertain regions through a confidence-gated provider pipeline. Raw engine scores are not directly comparable or calibrated probabilities.
- Searchable-PDF export comes after OCR review and source-coordinate transforms.
- P9 image classification and advanced document understanding are not release blockers.

## Repository state at branch start

- PR #23 delivered APP-001/002: capability labels and schema-v1 OcrDocument, wired through CLI/HTTP/MCP/WASM.
- Current main CI is green on Ubuntu/Windows and the WASM compile check.
- Static Pages landing page and /app/ preview exist; the preview does not execute OCR.
- clearocr-model contains PP-OCRv6 detection/recognition pipeline and postprocessing prototypes, plus a pinned manifest and SHA-256 verification. Its acquisition module intentionally has no HTTP downloader.
- `OcrService::recognize_document` now selects providers through the shared application registry; the default classical provider remains experimental, and no neural provider is integrated or production validated.
- P10's 14-image synthetic benchmark is feasibility evidence only, not real-world release evidence.
- No PDF parser, renderer, page scheduler or PDF tests are integrated.
- Current branch progress: APP-020 pins PDF.js 6.5.438, self-hosts parser/renderer and support assets, and provides bounded local page preview, embedded-text extraction with provenance, selected/range OCR and per-page routing. APP-022 defines explicit embedded-text/OCR policy, and APP-023 exports a new searchable PDF with reviewed text and mapped geometry. Browser PDF coverage and failure/resource guards are implemented; native PDFium remains gated on packaged runtime/platform tests.
- Current branch progress: APP-021 adds `clearocr-pdf` with exact `pdfium-render` 0.9.8 / `pdfium_8179` bindings, explicit runtime-path binding, bounded rendering and shared PDF geometry. Runtime binaries and native integration evidence are not yet available.
- macOS is deferred; preserve that constraint.

## Phased delivery

### Phase 0 — Canonical product and engineering contract

**This branch's documentation deliverable.**

- Reconcile all project status descriptions and eliminate claims that neural inference is wholly absent or already production integrated.
- Freeze PDF product behavior, platform split, document/page contract, geometry rules, resource policy, licensing and export semantics.
- Add ADR-0006, PDF research, release plan, SVG reference and current handoff.
- Extend APP task IDs and the acceptance matrix.
- No application/runtime code changes in this phase.

**Exit:** all docs agree; each planned capability has one implementation owner/task and measurable acceptance gate.

### Phase 0.5 — Cross-branch consolidation and OCR engine feasibility

- Inventory remote branches, open/closed PRs, local branches and worktrees before modifying or deleting anything. At the final audit, PR #24 from `docs/medium-int8-followup` to `main` was open and overlaps ADR-0005, P10, benchmark report and raw/scored result files now selectively consolidated here; verify the final diff and prevent a double merge.
- Complete APP-027: versioned corpus manifests, source rights/provenance, source-family split hygiene, ground-truth geometry and a reproducible benchmark/scoring harness. Keep the existing synthetic set as regression evidence, not production quality proof.
- Carry forward the `docs/medium-int8-followup` FP32 Small benchmark re-run and raw/scored artifacts. Do not adopt its proposed Medium INT8 target: dynamic INT8 Small has shape failures, and static INT8 Medium has no working inference or measured accuracy yet.
- Preserve local-only P9/image-understanding work, but keep it post-v1 unless a concrete release dependency is demonstrated.
- Evaluate `tesseract-core`, `tesseroxide` and `ocrs` against PP-OCRv6 Small on the same corpus. Decide on at most one pure-Rust LSTM/general fallback based on native and WASM viability, quality, size, memory, latency and licence evidence.
- Define the deterministic fast path, confidence evidence, region router and abstention semantics before wiring UI controls to scores.

**Exit:** no unique relevant work is lost; benchmark artifacts are reproducible; engine candidates have a pass/fail comparison; no model or language support is claimed without evidence.

### Phase 1 — Production app foundation and shared document pipeline

- Implement TypeScript/Vite app structure, responsive shell and browser test harness.
- Introduce a format-neutral document/page source contract and page-level job orchestration.
- Migrate OCR result contract to a compatible schema version with typed source geometry and transform mapping.
- Preserve v1 readers/migration tests and raster image behavior.
- Expose engine registry/capability status through the shared service.

**Exit:** raster workflow remains green; app bundle works at Pages /ClearOCR/app/ subpath; versioned document/page contract round-trips; no PDF dependency leaks into core.

### Phase 2 — First-class PDF import and page handling

- Browser: self-hosted PDF.js, worker, page thumbnails, page virtualization, render selected pages to bounded rasters.
- Native: clearocr-pdf with pinned pdfium-render and PDFium runtime on Windows/Linux.
- Support multi-page file metadata, page selection/ranges, rotation/reorder in working session, per-page progress and page-level failures.
- Add embedded-text extraction as a distinct selectable source; mixed docs route page by page.
- Extend CLI/HTTP/MCP document inputs without breaking raster API/CLI behavior.
- Implement encryption/password UX, malformed-input handling and strict resource caps.

**Exit:** same fixtures recognized through web and native adapters; stable page order; geometry round-trip under tolerance; no document network egress; per-page cancellation/recovery; no unbounded all-page rasterization.

### Phase 3 — OCR fast path, engine integration and quality

- Upgrade the deterministic path: image diagnostics, adaptive thresholding, deskew/morphology where useful, line/word segmentation, split/merge hypotheses, glyph normalization/features, bounded contextual validation and measurable abstention.
- Add engine registry provider interfaces and lifecycle to clearocr-app.
- Use APP-027's identical licensed corpus to benchmark `tesseract-core`, `tesseroxide` and `ocrs` against PP-OCRv6 Small. Select one general CPU fallback only if it clears native/WASM, quality, licence and resource gates.
- Integrate PP-OCRv6 Small through the same provider contract when justified by corpus evidence; keep the model optional.
- Implement a region-level router with explicit confidence evidence, calibration version, route reason and engine provenance. Bundle schema-v1 migration with PDF/source geometry changes where practical.
- The PP-OCRv6 prototype is not integrated; verify pinned artifacts, dictionary/pre/postprocessing, runtime versions, licence and dependency notices before integration.
- Implement explicit model acquisition transport with timeout, size caps, streaming progress/cancel, temp files, hash verification and atomic install. No hidden downloads.
- Establish a licensed real-world corpus and measure CER/WER, exact-line accuracy, detection recall/IoU, false acceptance/abstention, latency, throughput, cold start and peak memory.
- Keep experimental status for any engine or language not passing thresholds; use the same engine APIs from CLI/HTTP/MCP/WASM.

**Exit:** genuine inference is used through the application service; native/browser parity and real corpus thresholds pass; disabled/no-model behavior is reliable; no false accuracy or language claims.

### Phase 4 — Full OCR workspace, page review and export

- Local intake/preview, page strip, crop/rotate/deskew/preprocess with immutable originals.
- Worker progress/cancel and bounded batch execution.
- Synchronized source canvas, region overlays, keyboard/touch review, edits, split/merge/reorder, undo/redo and rerun conflict handling.
- Export TXT/Markdown/versioned JSON, then searchable PDF with invisible text overlay aligned to PDF user-space. Preserve original appearance; never overwrite source; disclose signature invalidation.
- CSV remains gated on actual table structure; DOCX remains deferred until layout fidelity is proven.

**Exit:** end-to-end user workflow works for raster and PDF, with stable edits and exports; PDF output is searchable and geometrically aligned in at least two independent readers.

### Phase 5 — Privacy, storage, offline and model lifecycle

- Memory-only default; opt-in local history with inspect/export/delete/clear.
- PWA shell/cache/update lifecycle; cache engine/runtime assets only, never user PDFs by default.
- Explicit optional model manager; checksum verification, atomic install, cache accounting and removal.
- Verify browser offline shell and offline OCR only when all required engine/model/runtime assets are already present.

**Exit:** no silent persistence/download/egress, deletion tests clear derived objects, offline claims match installed assets.

### Phase 6 — Mobile and native packaging

- Mobile browser QA and camera/gallery progressive enhancement; no promise of native mobile app.
- Tauri 2 desktop host evaluation after browser workflow stabilizes.
- Windows x64 installer/portable archive; Linux x64 AppImage/deb/tar after dependency review.
- Bundle pinned PDFium shared library with native app/CLI artifacts and notices.
- Release CLI/HTTP/MCP separately; ensure no unintended network listeners.

**Exit:** clean install/upgrade/uninstall and end-to-end OCR/PDF smoke tests on clean Windows/Linux environments.

### Phase 7 — Website, application launch, release candidate and publication

- Refresh the public landing page and docs hub against the final capability matrix. Preserve the current visual identity, but replace early-project copy only with tested feature claims.
- Replace the static `site/app/` preview with the production application. Ensure OCR is wired, PDF import/page handling work, worker/model states are truthful, and assets resolve under `/ClearOCR/app/`.
- Add web lint/typecheck/unit/build/browser CI; the current workflow validates Rust and WASM compilation only.
- Run exact commit/tag CI, browser tests, Windows/Linux builds, SBOM, checksums, provenance and dependency/model notices.
- Complete security/resource-exhaustion review, supported-format matrix, fresh-user walkthrough, release notes and rollback procedure.
- Merge the consolidated release PR to `main`; confirm Pages deploys `site/` (the existing workflow deploys on main pushes affecting `site/**`).
- Sync the separate GitHub Wiki from tracked `wiki/` source and verify parity.
- Publish a versioned GitHub Release and assets only after required gates are evidenced.

**Exit:** no P0/P1 release blockers; exact source commit maps to all artifacts; live website, app, docs and wiki match tested behavior.

## Prioritization calls

**P0 (must ship):** local raster + PDF import; multi-page processing; production-capable OCR engine with honest capability disclosure; CLI; shared local service; reviewed text; TXT/JSON exports; resource/privacy gates.

**P1 (release train):** HTTP/MCP document APIs; PWA/offline shell; searchable PDF export; opt-in history; model manager; Windows/Linux installers; SBOM/checksums/provenance.

**Post-v1:** PDF/A or PDF/UA claims, document editing/forms/signatures, attachments, table structure/CSV, DOCX layout fidelity, handwriting, broad vision/classification, cloud processing, account/sync and macOS.

## Cross-cutting gates

- No PDF parsing/rendering on main UI thread.
- One full-resolution page raster in flight initially; page thumbnails lazy and virtualized.
- Original file never mutated.
- Text extraction never masquerades as OCR or receives invented confidence.
- Every region's geometry maps through explicit transforms to source page coordinates.
- Per-page errors preserve successful pages.
- Every model/runtime/library has pinned versions, hashes where applicable, license and notices.
- Tests cover cross-browser/native PDF rendering, malformed/encrypted documents, page limits, raster limits, cancellation, memory, text extraction and searchable output.
- Public docs never claim a feature until its acceptance criteria have evidence.
- The release PR must include the refreshed website and production `site/app/`; verify Pages deployment after merge.
- Update the separate published GitHub Wiki only after tracked `wiki/` source is merged to main.
- Keep branch/worktree cleanup separate from delivery: never delete unique local work to make the branch list look clean.
- The tracked `wiki/` source is updated on this branch; sync the separate published GitHub Wiki after this branch is merged.

## Reference map

- Product behavior: [APP_PRODUCT_SPEC](APP_PRODUCT_SPEC.md), [UX](APP_UX_AND_INTERACTION.md)
- PDF implementation: [PDF architecture](PDF_SUPPORT_ARCHITECTURE.md), [PDF research](../knowledge/PDF_SUPPORT_RESEARCH.md), [ADR-0006](../decisions/ADR-0006-pdf-support-architecture.md)
- OCR corpus/benchmark: [corpus and benchmark plan](OCR_CORPUS_AND_BENCHMARK_PLAN.md)
- Atomic work: [P11 task plan](../tasks/P11-ocr-application.md)
- Release evidence: [Release criteria](RELEASE_CRITERIA.md), [phase exits](PHASES.md)
- Visual direction: [PDF workflow reference](../design/clearocr-pdf-workflow.svg)
- Copy/paste instructions: [Release handoff](../session/RELEASE-PREPARATION-HANDOFF.md)
