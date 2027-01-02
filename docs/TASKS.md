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
- [x] APP-003/004 — production TypeScript/Vite app build and responsive shell. Verified with locked-dependency typecheck/build and real-browser viewport, keyboard-focus and navigation checks. The app runs experimental deterministic OCR end to end; the PDF workbench and PWA offline shell are connected.
- [x] APP-019 — shared multi-page document/page source contract and schema-v1 migration. Raster/PDF transforms and embedded-text provenance are typed and validated; core and downstream adapter tests pass.
- [x] APP-005/006 — local file intake, queue, preview and image/PDF preparation. Bounded raster queue with content sniffing, dimension limits, camera/clipboard intake, reorder/removal (PR #42); PDF page selection/ranges and per-page render-failure reporting with a 20-page run bound; web raster preparation (rotate/crop/scale/grayscale/threshold/brightness/contrast) with immutable source and typed transform mapping.
- [x] APP-007 — engine registry. Merged to main 2026-12-24 via PR #29 (`EngineProvider` trait, capability-based selection, typed errors, error isolation) and wired into `OcrService` dispatch via PR #31.
- [x] APP-008 — production OCR engine decision/integration. PP-OCRv6 Small is wired into `clearocr-app` behind the optional `inference` feature and exposed through CLI/HTTP/MCP with explicit checksum-verified model acquisition. Accuracy claims remain gated: the Tier-C pilot is initial evidence, not broad production validation.
- [x] APP-009/010/011 — worker, region review/editor and exports. Self-hosted WASM worker with cancellation/progress/teardown, crash recovery and bounded object-URL lifecycle; synchronized review overlay with split/merge/delete/reorder and pointer/keyboard parity; copy/TXT/Markdown/versioned-JSON export with selection/page scopes.
- [x] APP-012/013/014 — opt-in local Studio library with revision history; PWA offline shell with conservative activation and no document caching; explicit model manager with SHA-256 verification, atomic install, quota and removal.
- [x] APP-015/016/017/018 — APP-015 accessibility/mobile QA done; APP-016 Tauri 2 selected (ADR-0007), clean-VM validation complete on Debian 13; APP-017 Linux CLI .deb ships; APP-018 **DONE** — v0.6.0 published 2026-12-29 (21 assets, checksum-verified), Pages live, wiki repo restored to curated pages and synced.

See [P11 tasks](tasks/P11-ocr-application.md) and [agent handoff](session/APP-DEVELOPMENT-HANDOFF.md).

### PDF-first release preparation

- [x] Research and architecture decision for PDF.js browser + PDFium native adapters (ADR-0006); browser PDF.js implementation merged.
- [x] APP-020 — browser PDF.js adapter. Pinned self-hosted parser/renderer assets, bounded local page inspection/rendering, embedded-text extraction with provenance, image-only/mixed/password-protected coverage, OCR handoff, and strict worker/resource tests.
- [x] APP-021 — optional native PDFium adapter. `clearocr-pdf` contract/render prototype compiles with bounded geometry and typed errors; Linux validated with PDFium 8179; Windows load and packaging remain open.
- [x] APP-022 — explicit embedded-text extraction and per-page OCR policy.
- [x] APP-023 — searchable PDF export using reviewed text and source-coordinate mapping.
- [x] APP-024 — deterministic fast-path diagnostics, preprocessing and segmentation upgrade. Segmentation (PR #27), diagnostics in `PageResult` (PR #30), and web raster preprocessing (rotate/crop/scale/grayscale/threshold/brightness/contrast) are merged. Corpus gate measured on Tier-B (2027-01-02): 5×7 engine exact-line accuracy 0 on real-font renders across all splits; upgrades stay blocked (template-matched corpus circular, real-font corpus is neural domain). See P11 task file for measurement records.
- [x] APP-025 — pure-Rust LSTM/ocrs feasibility comparison and engine selection. Recorded in ADR-0005; PP-OCRv6 Small selected for the optional neural path.
- [x] APP-026 — calibrated region-level confidence and selective fallback router. Router implementation and Tier-C measurements exist; the Tier-C manifest now carries family-isolated development (12 fixtures, Boas)/validation (5, Nixon)/held-out (12, Tiger) splits, and held-out benchmark results are recorded. Full-corpus router measurement completed (276 lines, 14.9% accepted, 85.1% abstained, 14.1% false fast-path). Validation-only threshold calibration measured on the expanded corpus (2026-12-28): default 0.66 gives 0.0% risk on validation and held-out; coverage is geometry-limited on real scans, so no threshold meets a low-risk acceptance target on the 5×7 path. Per-split reports in `experiments/paddleocr/corpus/tier_c/router_calibration_*.json`.
- [x] APP-027 — licensed OCR corpus and reproducible benchmark harness. Tier-A/Tier-B harness and a rights-reviewed Tier-C corpus (50 fixtures/3775 lines, five public-domain families) exist with frozen family-isolated splits (development 26/validation 19/held-out 5). Both the ≥5 family and ≥50 document targets are met.
- [x] APP-028 — public website/docs hub and production app launch refresh. Build and copy work implemented; Pages deployment verified; wiki synced and versioned-release artifacts published as v0.6.0.
- [x] Complete remaining P11 tasks per [release preparation plan](planning/RELEASE_PREPARATION_PLAN.md). All APP-001–028 DONE; v0.6.0 released.

See [OCR corpus and benchmark plan](planning/OCR_CORPUS_AND_BENCHMARK_PLAN.md), [OCR engine candidates](knowledge/OCR_ENGINE_CANDIDATES.md), [OCR routing](planning/OCR_PIPELINE_AND_ROUTING.md), [PDF research](knowledge/PDF_SUPPORT_RESEARCH.md), [PDF architecture](planning/PDF_SUPPORT_ARCHITECTURE.md), [ADR-0006](decisions/ADR-0006-pdf-support-architecture.md) and [release handoff](session/RELEASE-PREPARATION-HANDOFF.md).

## Productivity phase — P12/P13

- [x] P12-001–012 — Review Mode, magnifier, keyboard/bulk review, normalization, page manager, blank/duplicate suggestions, export profiles, history search, workflow execution baseline, accessibility/performance, usability validation. Web-slice evidence in `web/app/`; details in [P12/P13 tasks](tasks/P12-P13-productivity.md).
- [x] P13-001–007 — Schema v2 audit, IR ADR (ADR-0008), v3 structured IR, export projections, table provider contract, extraction templates, structured review/export in `clearocr-core`.
- [~] P13-008 — CLI `profile validate` done; `inspect`/`profile list`/`export` out of scope (no shared-service use case).
- [x] P13-009 — HTTP workflow/job API (validate/run, job status/result/cancel, bounded job store).
- [x] P13-010 — MCP `workflow_validate`/`workflow_run` tools.
- [x] P13-015 — Cross-adapter parity fixtures and tests.
- [x] P13-011 — Folder watch and scheduler (installed only). Implemented 2026-12-31: `clearocr-app::watch` module (scan roots, SHA-256 hash dedupe, bounded queue, atomic output, quarantine with reason, cooperative cancellation, persistent state) + `clearocr watch` CLI subcommand for OS-scheduler invocation (cron/systemd timer), not a permanent daemon. 15 acceptance tests cover incomplete files, duplicates, permissions, symlinks, output collisions, cancellation and restart. See [P12/P13 tasks](tasks/P12-P13-productivity.md).
- [x] P13-012 — Optional document parser adapters (evaluation). Evaluation completed 2026-12-31: no demonstrated format/quality gap. ClearOCR IR (Text/Heading/List/Table/Figure/Equation/Code/Header/Footer) covers the product scope (images + PDF); no Office formats (DOCX/PPTX/XLSX) in scope. MinerU is Python-oriented with large model assets and a custom license; Docling is MIT but its format breadth exceeds ClearOCR needs. No adapter built; revisit only if a user-demanded format gap emerges.
- [x] P13-013 — OpenCodifier decision integration spike (optional). Spike completed 2026-12-31: the MCP server's decision cache returns stale results across distinct states (identical confidence/margin/entropy for contrasting document states despite different cache keys), making it unreliable for route/template selection. No integration; revisit after upstream cache fix. See docs/knowledge/PRODUCTIVITY_RESEARCH.md §5.
- [x] P13-014 — Structured extraction security gate: four defects closed at the IR boundary (XSS via hyperlink URLs, asset-package path traversal, silent table coercion, CSV formula injection) with 29 regression tests in `crates/clearocr-core/tests/security_gate.rs`; malformed/deeply-nested JSON rejected, geometry/provenance round-trip verified. Receipt in [P12/P13 tasks](tasks/P12-P13-productivity.md).

## Quality and metrics track

- [x] Success-metrics framework and CLI hill climb — 2026-12-31. Rubric and scorecards in [standards/SUCCESS_METRICS.md](standards/SUCCESS_METRICS.md); CLI reference in [CLI.md](CLI.md). Climb landed: help examples + exit codes, actionable errors, stdin input (`clearocr -`), `model fetch --dry-run`, `model status --json`, recorded CLI latency in [BENCHMARKS.md](BENCHMARKS.md). All ten CLI metrics ≥ 8 with regression tests (37 CLI integration tests, clippy clean).

## Other tracks

- [ ] P9 — Image understanding: deterministic image diagnostics, optional multi-label classification, user-managed labels, and later layout/region analysis. This is a separate optional capability track and must not block the OCR MVP. See [P9 task specification](tasks/P9-image-understanding.md) and [design plan](planning/IMAGE_UNDERSTANDING.md).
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

- [x] P10 — PaddleOCR integration feasibility: **research phase complete** 2026-12-23; **model acquisition transport implemented** 2026-12-24; **Medium INT8 evaluated and rejected** 2027-01-02 (static broken: exact-line 0.000–0.289; dynamic degraded: 0.667–0.867; 4–7x latency, 4x memory; Small FP16 15.6 MB lossless remains the production target). PP-OCRv6 Small recommended (100% exact-line accuracy, 0% CER/WER on synthetic corpus, 31.1 MB footprint). Native Rust ONNX Runtime pipeline implemented; browser PaddleOCR.js integration validated. The MOD-005 explicit download transport (SHA-256 verify, atomic install, disk quota, bounded retry, safe recovery) is implemented and tested, exposed via CLI `model fetch|status|clear|license`, and validated end-to-end against real Hugging Face artifacts. See [benchmark report](../experiments/paddleocr/BENCHMARK_REPORT.md), [detailed benchmarks](../experiments/paddleocr/docs/BENCHMARKS.md), and [ADR-0005](decisions/ADR-0005-paddleocr-integration.md). Remaining: validate on real-world corpora with licensed test images before production integration (the neural path is wired into the shared engine registry via APP-008). See [P10 task specification](tasks/P10-paddleocr-integration-spike.md) and [PP-OCRv6 knowledge](knowledge/PP_OCRV6.md).

## Consolidation and publication audit

- [x] Remote branch audit: `main`, `release/pdf-application-prep`, `docs/medium-int8-followup`; PR #24 from `docs/medium-int8-followup` to `main` was identified and overlaps files selectively consolidated here.
- [x] Latest release branch Rust/WASM CI verified green (run `51504888686`).
- [x] Copied the verified FP32 Small benchmark raw/scored artifacts and reconciled ADR/P10/benchmark notes from PR #24; do not merge PR #24 separately into main. Keep Medium INT8 exploratory until a working static-quantized model passes.
- [x] Inspect local-only branches/worktrees before cleanup; preserve P9 work and keep it post-v1. (2026-12-24: all local branches audited; `release/pdf-application-prep` unique PDFium/web work restored to remote; superseded branches confirmed merged. 2026-12-25: `release/pdf-application-prep` fully merged via PRs #33–#38 and deleted; stale local branches and the merged model-transport worktree removed; `feat/image-understanding` and `feat/productivity-workbench-plan` worktrees retained.)
- [x] Refresh `site/index.html`, docs hub and `site/app/` only after functional features pass. (APP-028 DONE: integrated-source deployment verified; `site/app/` is rebuilt by the Pages workflow from `web/app`; v0.7.0 site live.)
- [x] Add web build/test/browser CI (lint + typecheck + Vite build + Playwright E2E via `npm run verify`, run on every push/PR); verify Pages deploy; sync separate GitHub Wiki. Remaining: publish versioned release assets for the next release. (`v0.1.0-beta.1` developer preview published 2026-12-24.)
- [x] Publish v0.7.0 stable release (2026-12-31): P12 productivity workbench + P13 structured extraction complete. Release notes in [docs/releases/v0.7.0.md](releases/v0.7.0.md). Validation: 433 Rust workspace tests, 121 Playwright browser tests, clippy `-D warnings` clean, rustfmt clean. No breaking changes; schema v3 migrates losslessly from v2.

## Outstanding validation

- [x] Confirm Linux/Windows main CI and WASM jobs complete (main `6375dc8` green: ubuntu, windows, WASM).
- [x] Enable GitHub Pages in repository settings and verify deployment (live at `https://aliasfoxkde.github.io/ClearOCR/`).
- [x] Populate GitHub Wiki from maintained wiki source (all nine pages published and byte-identical to `wiki/`).
- [x] Complete external MCP SDK interoperability test. Done 2026-12-27: official `@modelcontextprotocol/sdk` (TypeScript, v1.x) client connected to `target/release/clearocr-mcp` over stdio — `initialize` handshake OK (server name `clearocr`), `tools/list` returned `ocr_image`, `tools/call` with a real 8×8 PNG returned recognized text with `isError: false`. In-repo stdio handshake/tool-call/malformed/oversized-frame tests already pass.
- [x] Continue decompression-bomb/resource-exhaustion tests beyond current basic limits (header-inspection bombs, side/pixel limits, minimal-payload variants all pass in `clearocr-core`).
- [x] Build a licensed real-image OCR corpus (APP-027 DONE). Pilot landed 2026-12-27/28; corpus expanded 2026-12-29: 50 fixtures / 3775 lines across 5 rights-reviewed public-domain families (Tiger newspaper 1900-1919: 12 fixtures, Boas zoology 1896: 17, Nixon resignation 1974: 5, American constitutions 1924: 14, US census 1940: 2) with family-isolated development/validation/held-out splits (26/19/5). Both the ≥5 family and ≥50 document targets are met. Tiger p008/p010 hand-transcribed; p009/p011/p012 OCR-assisted and visually verified 2026-12-31 (p009: 7 GT corrections incl. removed decorative-symbol line; p011: 1 correction; p012: clean). See [Tier-C acquisition plan](planning/TIER_C_CORPUS_ACQUISITION.md).
- [x] Integrate PP-OCRv6 Small through the shared engine registry. APP-008 is complete: PP-OCRv6 Small is wired into `clearocr-app` behind the optional `inference` feature and exposed through CLI/HTTP/MCP with explicit checksum-verified model acquisition. Accuracy claims remain gated: the Tier-C pilot is initial evidence, not broad production validation.
- [x] Implement PDF ingestion/rendering and page-level orchestration. Browser PDF.js adapter (APP-020) and native PDFium adapter (APP-021) are implemented; Linux x64 validated with PDFium 8179, Windows x64 and Linux arm64 load validated via the dedicated `pdfium-integration` / `pdfium-integration-arm64` CI gates (2027-01-02). Notice closure complete 2027-01-02 (18-component inventory, all permissive, recorded in `THIRD_PARTY_AND_MODEL_LICENSES.md`); security review complete 2027-01-02 (pinned 8179 build, all disclosed PDFium CVEs fixed, recorded in `knowledge/PDF_SUPPORT_RESEARCH.md`); per-target runs complete for all shipping targets (macOS deferred); runtime packaging is the only remaining step before any native-PDF claim.

P9 image understanding is optional post-MVP. P10 PaddleOCR research is separate. Neither replaces or blocks P11.
