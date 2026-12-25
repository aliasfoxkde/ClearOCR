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
- [x] APP-003/004 — production TypeScript/Vite app build and responsive shell. Verified with locked-dependency typecheck/build and real-browser viewport, keyboard-focus and navigation checks. Since PR #42 (2026-12-25) the app also runs experimental deterministic OCR end to end; PDF execution and PWA remain disconnected.
- [x] APP-019 — shared multi-page document/page source contract and schema-v1 migration. Raster/PDF transforms and embedded-text provenance are typed and validated; core and downstream adapter tests pass.
- [ ] APP-005/006 — local file intake, queue, preview and image/PDF preparation. (APP-005 in progress: bounded raster queue with content sniffing, dimension limits, camera/clipboard intake, reorder/removal merged to main 2026-12-25 via PR #42 with Playwright coverage; PDF page selection/ranges and mobile queue behavior remain open. APP-006 preparation transforms remain open.)
- [x] APP-007 — engine registry. Merged to main 2026-12-24 via PR #29 (`EngineProvider` trait, capability-based selection, typed errors, error isolation) and wired into `OcrService` dispatch via PR #31.
- [ ] APP-008 — license-cleared OCR engine decision. Gated on the licensed corpus (APP-027) and pure-Rust feasibility (APP-025). PP-OCRv6 acquisition transport is implemented (PR #32); the neural path is not wired into `clearocr-app`.
- [ ] APP-009/010/011 — worker, region review/editor and exports. (In progress via PR #42, 2026-12-25: self-hosted WASM worker with cancellation/progress, synchronized region overlay with editable review, and copy/TXT/versioned-JSON export with Playwright coverage. Crash recovery, memory-leak regression, split/merge/reorder editing, Markdown export and selection/page-scoped export remain open.)
- [ ] APP-012/013/014 — APP-012 has an opt-in local Markdown library and document revision history; job/OCR-result history remains unimplemented. PWA/offline and model manager remain open.
- [ ] APP-015/016/017/018 — accessibility/mobile QA, desktop host, Windows/Linux/Web/WASM packaging and release.

See [P11 tasks](docs/tasks/P11-ocr-application.md) and [agent handoff](docs/session/APP-DEVELOPMENT-HANDOFF.md).

### PDF-first release preparation

- [x] Research and architecture decision for PDF.js browser + PDFium native adapters (ADR-0006); implementation remains TODO.
- [ ] APP-020 — browser PDF.js adapter (in progress: pinned self-hosted parser/renderer assets, bounded local page inspection/rendering and embedded-text extraction; image-only, mixed and password-protected PDF coverage added; OCR handoff, representative real-world acceptance and strict worker/resource tests remain open).
- [ ] APP-021 — optional native PDFium adapter (in progress: `clearocr-pdf` contract/render prototype compiles with bounded geometry and typed errors; PDFium runtime binaries, actual native page tests, Windows/Linux packaging and clean-install checks remain open).
- [ ] APP-022 — explicit embedded-text extraction and per-page OCR policy.
- [ ] APP-023 — searchable PDF export using reviewed text and source-coordinate mapping.
- [ ] APP-024 — deterministic fast-path diagnostics, preprocessing and segmentation upgrade. (Segmentation upgrade merged to main 2026-12-24 via PR #27: overlap-based line grouping, touching-glyph valley splitting, and line/space structure. Diagnostics wired into contract via PR #30: image quality signals now available in `PageResult`. Preprocessing remains open, gated on APP-005/006 web intake.)
- [ ] APP-025 — pure-Rust LSTM/ocrs feasibility comparison and engine selection.
- [ ] APP-026 — calibrated region-level confidence and selective fallback router.
- [ ] APP-027 — licensed OCR corpus and reproducible benchmark harness. (Scoring + manifest validation merged to main 2026-12-24 via PR #29: deterministic CER/WER/exact-line/IoU/detection-recall scoring and family-isolated OCR corpus manifest contract in `clearocr-core`; licensed corpus acquisition remains gated on rights. Additionally 2026-12-24: added a dependency-free corpus-manifest validation harness with rights-metadata enforcement, SHA-256 integrity and split-family isolation, plus 20 unit tests, at `experiments/paddleocr/corpus/validate_corpus.py`; see `experiments/paddleocr/docs/REAL_WORLD_VALIDATION_CONSTRAINTS.md`. 2026-12-25: added false-fast-path/abstention metrics (abstention_rate, false_accept_rate, low_confidence_rate) to the scorer with a dependency-free IoU fallback, and fixed a CTC-confidence softmax-axis bug in the native pipeline; Tier-B expanded slices and Tier-C licensed material remain open.)
- [ ] APP-028 — public website/docs hub and production app launch refresh.
- [ ] Complete remaining P11 tasks per [release preparation plan](docs/planning/RELEASE_PREPARATION_PLAN.md).

See [OCR corpus and benchmark plan](docs/planning/OCR_CORPUS_AND_BENCHMARK_PLAN.md), [OCR engine candidates](docs/knowledge/OCR_ENGINE_CANDIDATES.md), [OCR routing](docs/planning/OCR_PIPELINE_AND_ROUTING.md), [PDF research](docs/knowledge/PDF_SUPPORT_RESEARCH.md), [PDF architecture](docs/planning/PDF_SUPPORT_ARCHITECTURE.md), [ADR-0006](docs/decisions/ADR-0006-pdf-support-architecture.md) and [release handoff](docs/session/RELEASE-PREPARATION-HANDOFF.md).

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

- [x] P10 — PaddleOCR integration feasibility: **research phase complete** 2026-12-23; **model acquisition transport implemented** 2026-12-24. PP-OCRv6 Small recommended (100% exact-line accuracy, 0% CER/WER on synthetic corpus, 31.1 MB footprint). Native Rust ONNX Runtime pipeline implemented; browser PaddleOCR.js integration validated. The MOD-005 explicit download transport (SHA-256 verify, atomic install, disk quota, bounded retry, safe recovery) is implemented and tested, exposed via CLI `model fetch|status|clear|license`, and validated end-to-end against real Hugging Face artifacts. See [benchmark report](experiments/paddleocr/BENCHMARK_REPORT.md), [detailed benchmarks](experiments/paddleocr/docs/BENCHMARKS.md), and [ADR-0005](docs/decisions/ADR-0005-paddleocr-integration.md). Remaining: wire the neural path into the shared engine registry and validate on real-world corpora with licensed test images before production integration. See [P10 task specification](docs/tasks/P10-paddleocr-integration-spike.md) and [PP-OCRv6 knowledge](docs/knowledge/PP_OCRV6.md).

## Consolidation and publication audit

- [x] Remote branch audit: `main`, `release/pdf-application-prep`, `docs/medium-int8-followup`; PR #24 from `docs/medium-int8-followup` to `main` was identified and overlaps files selectively consolidated here.
- [x] Latest release branch Rust/WASM CI verified green (run `51504888686`).
- [x] Copied the verified FP32 Small benchmark raw/scored artifacts and reconciled ADR/P10/benchmark notes from PR #24; do not merge PR #24 separately into main. Keep Medium INT8 exploratory until a working static-quantized model passes.
- [x] Inspect local-only branches/worktrees before cleanup; preserve P9 work and keep it post-v1. (2026-12-24: all local branches audited; `release/pdf-application-prep` unique PDFium/web work restored to remote; superseded branches confirmed merged. 2026-12-25: `release/pdf-application-prep` fully merged via PRs #33–#38 and deleted; stale local branches and the merged model-transport worktree removed; `feat/image-understanding` and `feat/productivity-workbench-plan` worktrees retained.)
- [ ] Refresh `site/index.html`, docs hub and `site/app/` only after functional features pass. (2026-12-25: stale "OCR not connected" claims removed from site/wiki/README; `site/app/` is rebuilt by the Pages workflow from `web/app`.)
- [x] Add web build/test/browser CI (lint + typecheck + Vite build + Playwright E2E via `npm run verify`, run on every push/PR); verify Pages deploy; sync separate GitHub Wiki. Remaining: publish versioned release assets for the next release. (`v0.1.0-beta.1` developer preview published 2026-12-24.)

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
