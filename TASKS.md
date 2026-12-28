# Task index

## Merged foundation

- [x] Documentation and governance foundation.
- [x] Rust workspace/crates for classical, core, application, model boundary, CLI, HTTP, MCP and WASM.
- [x] Shared application service across CLI, HTTP, MCP and WASM.
- [x] Pure reducer baseline for job lifecycle.
- [x] Experimental Otsu + connected-component + 5×7 OCR with per-glyph abstention.
- [x] CLI JSON, local HTTP, OpenAPI/Swagger UI and MCP stdio baseline.
- [x] Browser WASM binding source.
- [x] Static marketing site, docs hub and wiki source.
- [x] Adapter/input-limit regression tests for CLI, HTTP, MCP and core.

## Productization phase — P11

- [x] APP-001/002 — capability matrix and shared engine/result contracts. APP-001 frozen v1 scope with evidence labels in `docs/planning/APP_CAPABILITY_MATRIX.md`; APP-002 versioned `OcrDocument` contract in `clearocr-core` wired through CLI/HTTP/MCP/WASM with round-trip, invalid-geometry and acceptance tests.
- [x] APP-003/004 — production TypeScript/Vite app build and responsive shell. Verified with locked-dependency typecheck/build and real-browser viewport, keyboard-focus and navigation checks. Experimental browser-worker OCR accepts bounded raster images and selected PDF pages/ranges rasterized locally; full PDF-to-source geometry, mixed-page routing and production OCR acceptance remain incomplete.
- [x] APP-019 — shared multi-page document/page source contract and schema-v1 migration. Raster/PDF transforms and embedded-text provenance are typed and validated; core and downstream adapter tests pass.
- [ ] APP-005/006 — APP-005 has signature/dimension checks, bounded local raster queue, queue ordering/removal, camera/gallery capture, clipboard image intake, and selected-PDF-page plus ordered range raster queueing through the same validation path. Chromium checks pass for invalid neighbors, generic-MIME sniffing, dimensions, reorder, paste, the 12 MiB per-file cap, 20-item queue cap, exact 48 MiB aggregate cap, selected-page OCR, range OCR and reversed-range rejection. TIFF browser fallback and mobile QA remain open. APP-006 has bounded tonal preparation and right-angle rotation through the shared Rust/WASM service; rotation records a schema-v2 raster-to-source mapping and the review overlay applies it. Twelve WASM tests, Clippy with warnings denied, the optimized wasm32 build and 18 browser tests pass. Crop, deskew, arbitrary scale, undo/reset and PDF coordinate mapping remain open. See [P11 APP-006 evidence](docs/tasks/P11-ocr-application.md#app-006--imagepdf-preparation).
- [ ] APP-007/008 — engine registry and license-cleared OCR engine. APP-007 is now wired into `OcrService::recognize_document`, so CLI/HTTP/MCP/WASM adapters share provider selection; app, adapter and Web verification pass. Engine-specific progress/cancel hooks remain open. APP-008 remains gated on licensed corpus evidence and the engine/licence/runtime comparison.
- [ ] APP-009/010/011 — browser worker OCR has progress/cancel and now replaces a worker after a crash so later queued files can continue; source-linked line editing and raw-text restore are in progress, with copy/TXT/versioned JSON baseline export. Full review/export acceptance, memory regression and supported-browser QA remain open.
- [ ] APP-012/013/014 — APP-012 has an opt-in local Markdown library and document revision history; job/OCR-result history remains unimplemented. APP-013 caches the versioned shell and local OCR/PDF assets for offline reload after first online use; mobile install/update and quota acceptance remain open. APP-014 model manager remains open.
- [ ] APP-015/016/017/018 — accessibility/mobile QA, desktop host, Windows/Linux/Web/WASM packaging and release.

See [P11 tasks](docs/tasks/P11-ocr-application.md) and [agent handoff](docs/session/APP-DEVELOPMENT-HANDOFF.md).

### PDF-first release preparation

- [x] Research and architecture decision for PDF.js browser + PDFium native adapters (ADR-0006); implementation remains TODO.
- [ ] APP-020 — browser PDF.js adapter (in progress: pinned self-hosted parser/renderer assets, bounded local inspection/rendering and embedded-text extraction; selected-page and ordered-range raster queue/OCR works with raster-pixel geometry only; embedded-text policy, PDF-point mapping, representative acceptance and strict worker/resource tests remain open; 18 current Chromium scenarios cover the implemented path).
- [ ] APP-021 — optional native PDFium adapter (in progress: `clearocr-pdf` contract/render prototype compiles with bounded geometry and typed errors; PDFium runtime binaries, actual native page tests, Windows/Linux packaging and clean-install checks remain open).
- [ ] APP-022 — explicit embedded-text extraction and per-page OCR policy.
- [ ] APP-023 — searchable PDF export using reviewed text and source-coordinate mapping.
- [ ] APP-024 — deterministic fast-path diagnostics, preprocessing and segmentation upgrade. (Segmentation upgrade merged to main 2026-12-24 via PR #27: overlap-based line grouping, touching-glyph valley splitting, and line/space structure; diagnostics/preprocessing remain open.)
- [ ] APP-025 — pure-Rust LSTM/ocrs feasibility comparison and engine selection.
- [ ] APP-026 — calibrated region-level confidence and selective fallback router.
- [ ] APP-027 — licensed OCR corpus and reproducible benchmark harness. (Manifest validation is now compiled/exported from `clearocr-core::vision` and checks split counts, family isolation, unique IDs, safe relative paths and fixture SHA-256; synthetic scoring foundations exist. Licensed representative images, line geometry, source-family split audit and the complete benchmark report remain open.)
- [ ] APP-028 — public website/docs hub and production app launch refresh.
- [ ] Complete remaining P11 tasks per [release preparation plan](docs/planning/RELEASE_PREPARATION_PLAN.md).

See [OCR corpus and benchmark plan](docs/planning/OCR_CORPUS_AND_BENCHMARK_PLAN.md), [OCR engine candidates](docs/knowledge/OCR_ENGINE_CANDIDATES.md), [OCR routing](docs/planning/OCR_PIPELINE_AND_ROUTING.md), [PDF research](docs/knowledge/PDF_SUPPORT_RESEARCH.md), [PDF architecture](docs/planning/PDF_SUPPORT_ARCHITECTURE.md), [ADR-0006](docs/decisions/ADR-0006-pdf-support-architecture.md) and [release handoff](docs/session/RELEASE-PREPARATION-HANDOFF.md).

## Proposed productivity program — P12/P13 (planning only)

- [ ] P12 — Review Mode, uncertainty navigation, page-manager productivity, text cleanup, export profiles, local search and portable workflow profiles. See [workbench plan](docs/planning/PRODUCTIVITY_WORKBENCH.md) and [atomic tasks](docs/tasks/P12-P13-productivity.md).
- [ ] P13 — Structured document IR, tables/forms/field templates, source-linked validation, native CLI/profile execution, optional API/MCP and installed-only folder automation. See [document IR plan](docs/planning/DOCUMENT_IR_AND_EXTRACTION.md) and [Web/Local architecture](docs/planning/WEB_AND_LOCAL_AUTOMATION.md).
- [ ] Maintain proposed post-v1 surface and evidence gates in [productivity capability matrix](docs/planning/PRODUCTIVITY_CAPABILITY_MATRIX.md) and [validation plan](docs/planning/PRODUCTIVITY_VALIDATION.md); do not alter the frozen v1 matrix for proposals.
- [ ] OpenCodifier integration spike — optional; evaluate deterministic routing/policy/trace patterns only. No dependency or integration approved.

**Sequencing:** P11 remains the active release-critical workstream. P12/P13 are proposed post-P11 extensions and must not be treated as implemented or release blockers.

## Other tracks

- [ ] P9 — Image understanding: deterministic image diagnostics, optional multi-label classification, user-managed labels, and later layout/region analysis. This is a separate optional capability track and must not block the OCR MVP. See [P9 task specification](docs/tasks/P9-image-understanding.md) and [design plan](docs/planning/IMAGE_UNDERSTANDING.md).
  - [x] Deterministic image metadata, quality diagnostics, and attribute tags (VIS-001, VIS-002).
  - [x] Taxonomy, corpus manifest schema, and feasibility study (VIS-003).
  - [x] Benchmark harness and deterministic baseline (VIS-004).
  - [x] Optional classifier boundary, disabled by default (VIS-005, VIS-006).
  - [x] Shared analysis service and CLI/HTTP/MCP/WASM adapters (VIS-007, VIS-008, VIS-009).
  - [x] Browser label presentation and local user annotations (VIS-010).
  - [x] Bounded batch analysis (VIS-011).
  - [ ] Layout/region detection — design only, not implemented (VIS-012).
  - [x] Security/performance/release gate (VIS-013).
  - [ ] Learned classification — disabled pending licensed corpus and model gates.

## Proposed research and integration track

- [x] P10 — PaddleOCR integration feasibility: **research phase complete** 2026-12-23. PP-OCRv6 Small recommended (100% exact-line accuracy, 0% CER/WER on synthetic corpus, 31.1 MB footprint). Native Rust ONNX Runtime pipeline implemented; browser PaddleOCR.js integration validated. See [benchmark report](experiments/paddleocr/BENCHMARK_REPORT.md), [detailed benchmarks](experiments/paddleocr/docs/BENCHMARKS.md), and [ADR-0005](docs/decisions/ADR-0005-paddleocr-integration.md). Remaining: validate on real-world corpora with licensed test images, decide on production integration. See [P10 task specification](docs/tasks/P10-paddleocr-integration-spike.md) and [PP-OCRv6 knowledge](docs/knowledge/PP_OCRV6.md).

## Consolidation and publication audit

- [x] Remote branch audit: `main`, `release/pdf-application-prep`, `docs/medium-int8-followup`; PR #24 from `docs/medium-int8-followup` to `main` was identified and overlaps files selectively consolidated here.
- [x] Latest release branch Rust/WASM CI verified green (run `51504888686`).
- [x] Copied the verified FP32 Small benchmark raw/scored artifacts and reconciled ADR/P10/benchmark notes from PR #24; do not merge PR #24 separately into main. Keep Medium INT8 exploratory until a working static-quantized model passes.
- [x] Inspect local-only branches/worktrees before cleanup; preserve P9 work and keep it post-v1. (2026-12-24: all local branches audited; `release/pdf-application-prep` unique PDFium/web work restored to remote; superseded branches confirmed merged.)
- [ ] Refresh `site/index.html`, docs hub and `site/app/` only after functional features pass.
- [x] Add web build/test/browser CI (lint + typecheck + Vite build + Playwright E2E via `npm run verify`, run on every push/PR); verify Pages deploy; sync separate GitHub Wiki. Remaining: merge release PR and publish versioned release assets.

## Outstanding validation

- [x] Confirm Linux/Windows main CI and WASM jobs complete (main `6375dc8` green: ubuntu, windows, WASM).
- [x] Enable GitHub Pages in repository settings and verify deployment (live at `https://aliasfoxkde.github.io/ClearOCR/`).
- [x] Populate GitHub Wiki from maintained wiki source (all nine pages published and byte-identical to `wiki/`).
- [ ] Complete external MCP SDK interoperability test (requires a real third-party MCP client; in-repo stdio handshake/tool-call/malformed/oversized-frame tests already pass).
- [x] Continue decompression-bomb/resource-exhaustion tests beyond current basic limits (header-inspection bombs, side/pixel limits, minimal-payload variants all pass in `clearocr-core`).
- [ ] Build a licensed real-image OCR corpus.
- [ ] Integrate the existing PP-OCRv6 inference prototype through the shared engine registry only after P10/P11 licence, compatibility and real-world quality gates.
- [ ] Implement PDF ingestion/rendering and page-level orchestration; PDF support is a v1 product requirement, not available in the current build.

P9 image understanding is optional post-MVP. P10 PaddleOCR research is separate. Neither replaces or blocks P11.
