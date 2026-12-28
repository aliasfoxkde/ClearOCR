# ClearOCR Productivity Workbench — Agent Handoff

**Branch:** feat/productivity-workbench-plan  
**Scope:** Continue P11 implementation to its release gates, then enter P12/P13 in dependency order. Keep the v1 capability matrix authoritative and preserve schema-v2 compatibility until the P13 migration ADR.

## Branch and P11 audit — 2026-12-28

- Main has been merged into this feature branch to reconcile 61 newer P11 commits and preserve the proposed P12/P13 documents. The requested productivity worktree remains the working branch; the main worktree is unchanged.
- P11 now includes local PDF page workflows and searchable-PDF export, browser crop/scale/rotation preprocessing, review operations, opt-in Studio storage, explicit PP-OCRv6 model acquisition, neural adapter integration, native packaging foundations and Tier-C benchmark evidence. The static Web product remains client-side and does not upload document contents.
- Release acceptance remains open: the Tauri host checks and builds on this Debian 13 host, but still needs clean-VM validation; Windows GUI and complete GUI packages are not built; the native PDFium runtime is not packaged; exact integrated-source Pages/wiki/release verification is pending.
- The Tier-C pilot contains 24 fixtures/968 lines from three rights-reviewed public-domain families. Development/validation/held-out splits now agree across both manifests and pass image-hash validation, but each partition has only one source family. The held-out PP-OCRv6 score is recorded as descriptive evidence; expand to at least five families and adequate split breadth before calibration or production claims.
- P12/P13 implementation remains gated on P11 release acceptance. P13-001 is complete as a non-mutating schema-v2 audit; keep schema v2 unchanged until P13-002 produces the migration ADR after the P11 gate.
- Local verification on the reconciled branch: scoped ESLint, TypeScript, production Web build, `/ClearOCR/app/` path/PWA verifier, 66 Chromium E2E tests, and 48 corpus harness tests. Package-scoped Rust tests passed: core 94, classical 17, app 31 (42 with `inference`), model 22, CLI 19, server 18, MCP 30, WASM 12 and PDF 3; the one PDFium runtime integration test is ignored because its pinned binary is absent. `cargo fmt --all -- --check` passed.
- Impeccable triage: the current landing-page scan is clean; the app type hierarchy finding was real and is fixed by raising panel and image-preparation heading sizes. No ignores were added.
- Remaining P11 gates are external or evidence-dependent: clean-VM Tauri validation, GUI installers, packaged PDFium runtime, Tier-C expansion and multi-family held-out quality evaluation, plus exact-source Pages/wiki/release publication.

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
