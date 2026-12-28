# Productivity Capability Matrix — Proposed P12/P13

**Status:** Planning matrix only; no proposed capability below is a release claim.  
**Evidence date:** 2026-12-28
**Authority:** P11 shipped/current state remains in [APP_CAPABILITY_MATRIX.md](APP_CAPABILITY_MATRIX.md). This matrix tracks post-v1 product proposals and must not overwrite the frozen P11 capability contract.

## Status vocabulary

- **Baseline:** repository already has a narrow foundation; this does not imply a complete user workflow.
- **P11:** in the active release plan; only mark available with P11 acceptance evidence.
- **P12 proposal / P13 proposal:** future product scope, not implemented.
- **Conditional:** only when a runtime/provider supports the required capability.
- **Not a goal:** deliberately outside current product direction.

## Current baseline snapshot

| Area | Current evidence | Important limitation |
|---|---|---|
| Rust domain/application | Shared Rust workspace, application service and versioned OcrDocument contract, schema v2. | OCR/document IR does not yet represent full semantic document structure, table cells or business-field extraction. |
| CLI | Local raster image OCR and JSON output. | No portable profile runner, folder watcher or structured extraction workflow. |
| HTTP | Local loopback server with /health and /v1/ocr. | No profile/job/history API. |
| MCP | Stdio adapter with the OCR tool baseline. | No profile, history or document-field tools. |
| WASM | Shared browser-safe binding runs the experimental deterministic recognizer through the application service. | Recognition is not representative-quality production OCR; provider progress/cancel and broader engine decision remain open. |
| Web UI | Responsive shell, bounded local raster queue, experimental worker OCR, session review/edit, TXT/versioned JSON export, offline shell, and selected/range PDF raster intake. | PDF results use raster-pixel geometry; complete PDF mapping/routing, durable OCR history, PWA lifecycle and release acceptance remain open. |
| PDF | Pinned self-hosted PDF.js supports bounded local inspection, embedded-text preview and selected/range raster queueing to OCR. | PDF-point mapping, mixed-page policy, representative coverage and packaged native PDFium remain open. |
| Desktop | Tauri decision/prototype and packaging are P11 work. | No claim that a fully packaged ClearOCR Local product is available. |

## Proposed capability by deployment surface

| Capability | Static Web/WASM | Installed Local | Phase / notes |
|---|---|---|---|
| Manual image/PDF intake | Yes, bounded | Yes | P11 |
| OCR and embedded-text extraction | Yes, provider and browser capability permitting | Yes, provider permitting | P11 |
| Basic result editing and source overlay | Yes | Yes | P11 baseline editor |
| Advanced Review Mode / uncertainty navigator | Yes | Yes | P12; extends APP-010 |
| Source magnifier, review filters, keyboard-first workflow | Yes | Yes | P12 |
| Basic PDF page selection/rendering | Yes, bounded | Yes, adapter permitting | P11 |
| Page reorder/rotate/delete, split/merge | Yes, bounded and foreground | Yes | P12; builds on P11 page contract |
| Blank-page/duplicate suggestions | Yes, bounded | Yes | P12/P13 conditional on diagnostics |
| Text normalization/cleanup | Yes, preview and undo | Yes | P12 |
| Export TXT/Markdown/JSON/searchable PDF | Download | Arbitrary output path | P11 baseline then extensions |
| Export profiles and filename templates | Import/export portable profile JSON | Persistent profile files | P12 |
| Sequential workflow/profile execution | Foreground, bounded, cancellable | Foreground/headless | P12 |
| Folder watch and scheduled processing | No | Optional, explicit configuration | P13 only |
| Current-job search | Yes | Yes | P11/P12 depending current UI |
| Persistent full-text history search | Opt-in, IndexedDB/quota-bound | Opt-in local index | P12 |
| Structured document IR | Shared contract | Shared contract | P13; schema ADR/migration required |
| Tables/figures/formulas as typed content | Conditional provider | Conditional provider | P13 |
| Field templates and deterministic validation | Yes for supported result structure | Yes | P13 |
| Source-linked structured data review | Yes | Yes | P13 |
| CSV/JSON table/field export | Download | File output | P13 |
| CLI profile execution | No | Yes | P13; extends existing CLI |
| Local job/profile HTTP API | No hosted API; no automatic localhost probing | Optional loopback service | P13; additive API |
| MCP document/profile tools | Not directly in static browser | Optional stdio tools | P13; extends existing MCP |
| Folder automation | No | Optional | P13 |
| MinerU/Docling external parser adapter | Not default; likely unsuitable runtime | Optional subprocess/service only after review | P13 spike; no mandatory dependency |
| OpenCodifier decision policy | No mandatory dependency | Optional future integration | P13 optional spike |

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
