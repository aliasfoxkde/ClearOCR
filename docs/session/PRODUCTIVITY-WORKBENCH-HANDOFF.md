# ClearOCR Productivity Workbench — Agent Handoff

**Branch:** feat/productivity-workbench-plan  
**Scope:** Documentation/planning only. Do not start implementation without reconciling P11 status and dependencies.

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
