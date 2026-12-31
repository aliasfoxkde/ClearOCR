# Productivity Capability Matrix — Proposed P12/P13

**Status:** Planning matrix; rows marked Implemented carry task evidence, everything else remains a proposal.  
**Evidence date:** 2026-12-30
**Authority:** P11 implementation/release status remains in [APP_CAPABILITY_MATRIX.md](APP_CAPABILITY_MATRIX.md) and [P11 tasks](../tasks/P11-ocr-application.md). This matrix tracks post-v1 product proposals and must not overwrite the frozen v1 scope.

## Status vocabulary

- **Baseline:** repository already has a narrow foundation; this does not imply a complete user workflow.
- **P11:** in the active release plan; only mark available with P11 acceptance evidence.
- **P12 proposal / P13 proposal:** future product scope, not implemented.
- **Conditional:** only when a runtime/provider supports the required capability.
- **Not a goal:** deliberately outside current product direction.

## Current baseline snapshot

| Area | Current evidence | Important limitation |
|---|---|---|
| Rust domain/application | Shared Rust workspace, schema-v2 document/page contract, engine registry, optional PP-OCRv6 provider and selective router. | No full semantic document IR, typed table cells or business-field extraction; neural quality and router calibration gates remain. |
| CLI | Local raster OCR, engine selection and optional model acquisition; Linux CLI `.deb` packaging is implemented. | No portable profile runner or folder automation; native PDFium runtime and broader package acceptance remain open. |
| HTTP | Loopback `/health`, `/v1/ocr` with engine selection, and the workflow/job API (P13-009): validate/run, job status/result/cancel. | In-memory bounded job store; no history API. |
| MCP | Stdio OCR tool with engine selection plus `workflow_validate`/`workflow_run` tools (P13-010). | No history or structured-field tools. |
| WASM | Shared browser binding runs the experimental deterministic recognizer through the application service. | Not representative-quality general OCR; neural inference is not a Web/WASM capability. |
| Web UI | Bounded raster/PDF intake, worker OCR, source-linked review, split/merge/order, text and searchable-PDF export, opt-in Studio storage, model manager and offline app shell. | Recognition remains experimental; durable OCR job/result history and broad mobile/browser acceptance remain open. |
| PDF | PDF.js page rendering, embedded-text extraction, per-page OCR policy and searchable-PDF output are implemented in Web. | Native PDFium runtime packaging and platform acceptance remain open. |
| Desktop | Tauri 2 is selected and the shared-service prototype builds; Linux CLI `.deb` exists. | Clean-VM desktop QA and GUI installers remain open; no packaged ClearOCR Local GUI claim. |

## Implemented P12 evidence (Web)

| Capability | Evidence | Date |
|---|---|---|
| Review Mode: issue model, status filters, uncertain-region navigation, selection-to-canvas sync, per-page completion | `web/app/features/local-queue.ts`, `web/app/tests/review-mode.spec.ts` (P12-002) | 2026-12-30 |
| Keyboard-first review: shortcut map, help dialog, focus-safe listener, snapshot undo/redo | `web/app/features/local-queue.ts`, `web/app/tests/review-mode.spec.ts` (P12-004) | 2026-12-29 |
| Bulk review over explicit line selection with undo | `web/app/features/local-queue.ts`, `web/app/tests/review-mode.spec.ts` (P12-004) | 2026-12-30 |
| Source magnifier: nearest-neighbor crop of the active line's source region, bounds outlined, follows navigation and reruns | `web/app/features/local-queue.ts`, `web/app/tests/review-mode.spec.ts` (P12-003) | 2026-12-30 |
| Text normalization: versioned rule set (NFKC, line endings, whitespace, zero-width) with live preview, opt-in user dictionary, explicit apply; raw text never mutated | `web/app/features/text-normalization.ts`, `web/app/features/local-queue.ts`, `web/app/tests/review-mode.spec.ts` (P12-005) | 2026-12-30 |
| Accessibility/performance budget: keyboard-operable normalization panel (Escape-close, focus return), consistent `aria-current` across all nav containers, 320px/200%-zoom no-overflow, worker-isolated OCR, documented resource budgets | `web/app/index.html`, `web/app/features/local-queue.ts`, `web/app/tests/accessibility.spec.ts`, `docs/planning/P12_PERFORMANCE_BUDGET.md` (P12-011) | 2026-12-30 |
| Export profiles: portable versioned JSON profile (target, scope, filename template, collision), Web save/load, template-driven download filenames, strict validation with typed errors | `web/app/features/export-profile.ts`, `web/app/features/local-queue.ts`, `web/app/tests/review-mode.spec.ts` (P12-008) | 2026-12-30 |
| Page manager: thumbnail strip, multi-select, reorder (move up/down), delete, duplicate over the working set; export reflects working order; source immutability preserved | `web/app/features/local-queue.ts`, `web/app/tests/review-mode.spec.ts` (P12-006) | 2026-12-30 |
| Blank/duplicate page suggestions: deterministic content-coverage + contrast diagnostics, dHash duplicate detection (benchmark: identical=0, 3° rotation=8, different=25 bits), advisory badges + select-suggested; user confirms removals | `web/app/features/page-diagnostics.ts`, `web/app/features/local-queue.ts`, `web/app/tests/review-mode.spec.ts` (P12-007) | 2026-12-30 |
| History search: deterministic inverted index over saved revisions, token AND queries, category/tag/date filters, line/column locators, versioned JSON export, cached index per library refresh | `web/app/features/history-search.ts`, `web/app/features/document-manager.ts`, `web/app/tests/storage.spec.ts` (P12-009) | 2026-12-30 |
| History storage contract: quota-bound IndexedDB (LibraryQuotaError on QuotaExceededError/TimeoutError), single-revision delete, storage estimate readout, v1→v2 data-preserving migration | `web/app/features/document-library.ts`, `web/app/tests/storage.spec.ts` (P12-009) | 2026-12-30 |
| History search benchmark: in-memory inverted index vs SQLite FTS5 (1500 docs / 2962 entries); index beats FTS5 on query latency, FTS5 wins build time; recorded for the native storage decision | `experiments/history-search-benchmark/` (P12-009) | 2026-12-30 |

These are Web-surface evidence only; Installed Local parity is not claimed.

## Implemented P13 evidence (core/CLI/HTTP/MCP)

| Capability | Evidence | Date |
|---|---|---|
| Structured document IR (v3) | `crates/clearocr-core/src/ir.rs`; ADR-0008; migration + round-trip tests (P13-002/003) | 2026-12-30 |
| Export projections (text/Markdown/HTML/JSON/asset manifest) | `crates/clearocr-core/src/export.rs` + `tests/export_projections.rs`, 25 tests (P13-004) | 2026-12-30 |
| Table provider contract | `crates/clearocr-core/src/table_provider.rs` (P13-005) | 2026-12-30 |
| Extraction templates + deterministic fields | `crates/clearocr-core/src/extraction.rs`, `extraction_engine.rs` (P13-006) | 2026-12-30 |
| Structured review/export (JSON/CSV) | `crates/clearocr-core/src/extraction_review.rs` (P13-007) | 2026-12-30 |
| CLI profile validate + workflow run | `clearocr profile validate`, `clearocr workflow` (P13-008 partial, P12-010) | 2026-12-30 |
| HTTP workflow/job API | `clearocr-server` workflow endpoints, bounded job store (P13-009) | 2026-12-31 |
| MCP workflow tools | `clearocr-mcp` `workflow_validate`/`workflow_run` (P13-010) | 2026-12-31 |
| Cross-adapter parity fixtures | `fixtures/parity/`, `fixtures/profiles/`, parity tests (P13-015) | 2026-12-30 |
| Structured-IR security gate | `crates/clearocr-core/tests/security_gate.rs` (29 tests); URL scheme allowlist, asset-path sanitization, typed table errors, CSV formula guard (P13-014) | 2026-12-31 |

## Proposed capability by deployment surface

| Capability | Static Web/WASM | Installed Local | Phase / notes |
|---|---|---|---|
| Manual image/PDF intake | Yes, bounded | Yes | P11 |
| OCR and embedded-text extraction | Yes, provider and browser capability permitting | Yes, provider permitting | P11 |
| Basic result editing and source overlay | Yes | Yes | P11 baseline editor |
| Advanced Review Mode / uncertainty navigator | Implemented (Web, P12-002) | Proposed | P12; extends APP-010 |
| Source magnifier | Implemented (Web, P12-003) | Proposed | P12-003 |
| Review filters, keyboard-first workflow | Implemented (Web, P12-004) | Proposed | P12 |
| Basic PDF page selection/rendering | Yes, bounded | Yes, adapter permitting | P11 |
| Page reorder/rotate/delete, split/merge | Yes, bounded and foreground | Yes | P12; builds on P11 page contract |
| Blank-page/duplicate suggestions | Yes, bounded | Yes | P12/P13 conditional on diagnostics |
| Text normalization/cleanup | Implemented (Web, P12-005) | Proposed | P12-005 |
| Export TXT/Markdown/JSON/searchable PDF | Download | Arbitrary output path | P11 baseline then extensions |
| Export profiles and filename templates | Import/export portable profile JSON | Persistent profile files | P12 |
| Sequential workflow/profile execution | Implemented (shared service + Web, P12-010): foreground, bounded, cancellable; normalize/export skipped with reasons | Foreground/headless; CLI exposed (`clearocr workflow`) | P12-010 |
| Folder watch and scheduled processing | No | Optional, explicit configuration | P13 only |
| Current-job search | Yes | Yes | P11/P12 depending current UI |
| Persistent full-text history search | Implemented (Web, P12-009): opt-in, IndexedDB/quota-bound | Opt-in local index; native choice benchmarked (P12-009) | P12 |
| Structured document IR | Shared contract | Shared contract | P13; schema ADR/migration required |
| Tables/figures/formulas as typed content | Conditional provider | Conditional provider | P13 |
| Field templates and deterministic validation | Yes for supported result structure | Yes | P13 |
| Source-linked structured data review | Yes | Yes | P13 |
| CSV/JSON table/field export | Download | File output | P13 |
| CLI profile execution | No | Implemented (P13-008 partial): `profile validate` + `workflow` run; inspect/list/export out of scope | P13 |
| Local job/profile HTTP API | No hosted API; no automatic localhost probing | Implemented (P13-009): loopback workflow/job endpoints | P13 |
| MCP document/profile tools | Not directly in static browser | Implemented (P13-010): workflow tools; history/field tools open | P13 |
| Folder automation | No | Implemented (P13-011): `clearocr watch` batch scan for OS schedulers; hash dedupe, quarantine, atomic output | P13 |
| MinerU/Docling external parser adapter | Not default; likely unsuitable runtime | Evaluation completed 2026-12-31: no demonstrated format/quality gap — ClearOCR IR covers Text/Heading/List/Table/Figure/Equation/Code/Header/Footer; product scope is images+PDF; no Office formats needed | P13-012 done; no adapter |
| OpenCodifier decision policy | No mandatory dependency | Spike completed 2026-12-31: MCP server cache bug (stale results across distinct states) blocks reliable integration; revisit after upstream fix | P13-013 spike done; no integration |

## Feature status ownership

- P11 status and claims remain exclusively in APP_CAPABILITY_MATRIX.md.
- This matrix remains Proposed until a phase is accepted.
- When P12/P13 features are actually implemented, update both the relevant task evidence and user-facing capability matrix. Do not silently reclassify a plan as available.
- Mark each capability by runtime separately. A native-only feature must not appear enabled in the Web UI.
- "Supported" requires tests on the specified platform/browser and representative inputs, not only a crate compiling.

## Non-goals

- No ClearOCR-hosted parsing backend or SSR.
- No document upload or hidden network processing.
- No browser background folder monitoring.
- No required account, sync or cloud archive.
- No assumption that all MinerU/Docling formats or models will be adopted.
- No mandatory LLM or remote extraction service.
