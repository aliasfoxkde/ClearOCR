# ClearOCR Productivity Workbench — Agent Handoff

**Branch:** feat/productivity-workbench-plan  
**Scope:** Continue P11 implementation to its release gates, then enter P12/P13 in dependency order. Keep the v1 capability matrix authoritative and preserve schema-v2 compatibility until the P13 migration ADR.

## Branch and P11 audit — 2026-12-24

- The requested branch was present on `origin` and had no existing worktree. It is checked out in `/nas/Temp/repos/ClearOCR-productivity-workbench`; the original `/nas/Temp/repos/ClearOCR` checkout remains on `feat/model-acquisition-transport` with its pre-existing uncommitted model transport changes untouched.
- P11 work from `release/pdf-application-prep` and the newer mainline was reconciled into this branch. The separate source worktree remains intact. The merged changes include the engine registry, corpus/scoring foundations, browser PDF inspection, local document library and optional PDFium adapter.
- Consolidation validation passed before the current browser OCR changes: focused Rust tests across core/classical/app/PDF/CLI/server/MCP/WASM passed; the gated PDFium integration test was ignored in that run. The latest selected-PDF-page raster queue slice passed `npm run build:web`, `node scripts/verify-web-build.mjs`, and `PLAYWRIGHT_PORT=4204 npm run test:e2e` (13 Chromium scenarios).
- Current P11 implementation adds bounded raster signature/dimension-checked intake, camera/gallery and clipboard intake, selected PDF page and ordered range raster queueing, brightness/contrast/threshold and right-angle rotation preparation through shared Rust/WASM, source-linked line editing with raw-text restore, copy/TXT/versioned JSON export, and a static offline app shell with a versioned service worker. Scoped ESLint, TypeScript, Vite production build/path checks and all 18 Chromium scenarios passed, including offline reload/cache-scope, the 48 MiB queue boundary, PDF page/range OCR and rotated source overlay mapping. Twelve WASM unit tests, Clippy with warnings denied, the optimized wasm32 release build and artifact regeneration passed. P11 remains partial and release-blocked.
- APP-006 now includes bounded tonal preparation and right-angle rotation through the shared Rust/WASM service. Rotation maps results to original raster coordinates through the existing schema-v2 source transform; no contract migration was required. Twelve WASM tests, Clippy with warnings denied, the optimized wasm32 build, scoped lint/typecheck/build checks and all 18 Chromium scenarios pass. Crop, deskew, arbitrary scale, undo/reset and PDF-point mapping remain open.
- APP-027's corpus manifest validator is now compiled and exported from core; it enforces exact split counts, family isolation, unique IDs, safe relative paths and rights metadata, with explicit fixture-byte SHA-256 verification. Core tests (89 unit, 5 integration), Clippy, docs, formatting and the WASM build pass. The manifest/scoring data is still synthetic-only; corpus rights, representative ground truth and benchmark evidence remain open.
- APP-007's registry is now compiled into `clearocr-app` and backs `OcrService::recognize_document`, which the existing CLI/HTTP/MCP/WASM adapters use. App tests/Clippy, CLI/server/MCP/WASM suites and full `npm run verify` pass. Provider-specific progress/cancel hooks and a production engine decision remain open.
- P11 remains release-blocking. APP-005/006, APP-007's provider progress/cancel lifecycle, and APP-008 through APP-018 remain unfinished; APP-020/021 are partial, APP-022/023 and APP-025/026/028 remain open, while APP-024/027 have partial foundations. A selected PDF page can now reach shared OCR through the bounded raster queue, but output geometry is raster-pixel based and multi-page scheduling/PDF-point mapping remain open. The production OCR, complete document workflow, release packaging and publication gates are not accepted.
- P12/P13 remain planning-only until P11 release acceptance. Continue in the P11 task dependency order, recording measured evidence in P11 authority documents. Keep schema v2 unchanged until the P13-001/002 audit and migration ADR gates are reached.

Read in this order:
1. docs/planning/PRODUCTIVITY_WORKBENCH.md — product direction, P12/P13 scope and priorities.
2. docs/planning/WEB_AND_LOCAL_AUTOMATION.md — static Web/WASM vs optional installed Local capabilities.
3. docs/planning/DOCUMENT_IR_AND_EXTRACTION.md — Rust-native document representation, provenance, provider and structured extraction model.
4. docs/knowledge/PRODUCTIVITY_RESEARCH.md — MinerU, Docling, ABBYY, NAPS2, Stirling PDF, Paperless-ngx and OpenCodifier insights.
5. docs/planning/PRODUCTIVITY_CAPABILITY_MATRIX.md — proposed Web/Local/CLI/API/MCP capability split; P11 matrix remains frozen.
6. docs/planning/PRODUCTIVITY_VALIDATION.md — user testing, metrics, corpus and release evidence.
7. docs/tasks/P12-P13-productivity.md — atomic tasks, dependencies and phase exit gates.
8. Existing P11 authority: docs/planning/RELEASE_PREPARATION_PLAN.md, docs/tasks/P11-ocr-application.md, docs/planning/APP_PRODUCT_SPEC.md, docs/planning/APP_UX_AND_INTERACTION.md.

**Instructions**
- Preserve P11 as the release-critical workstream; P12/P13 are additive. Do not rebuild APP-010 editor, APP-011 baseline exports, APP-012 history, APP-009 worker or APP-016/017 desktop packaging.
- Keep APP_CAPABILITY_MATRIX.md as frozen v1 evidence; use the productivity matrix for proposals.
- Web remains a free static client-side product: no SSR, hosted OCR, document uploads, account or default localhost probing.
- Implement workflows once in Rust application services; keep TypeScript/WASM/native/CLI/HTTP/MCP as adapters.
- Prioritize Review Mode, uncertainty navigation, page management, text cleanup, export profiles and local searchable history before advanced semantic extraction.
- Define a ClearOCR-owned structured document IR; audit schema v2 and write a migration ADR before changing contracts.
- Profiles are versioned declarative JSON, not user scripts. Web runs bounded foreground batches; folder watching/scheduling require installed Local.
- Use MinerU/Docling as architecture and feature references, not default dependencies or schemas.
- OpenCodifier is optional for deterministic routing/policy/trace patterns only; do not use it as OCR or arbitrary field extraction.
- No feature is complete until tests, capability labels, docs and evidence are updated.
- Priority labels in the P12/P13 task file are phase-local; P11 remains the release gate.
- Extend existing CLI, /v1/ocr server and MCP adapters; do not create parallel transports.
- Run task-based validation and document evidence; do not claim usability/accuracy wins without measured data.

Deliver phase-by-phase with small PRs, measured acceptance, no speculative feature sprawl.
