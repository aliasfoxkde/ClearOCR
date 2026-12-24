# ClearOCR Productivity Workbench — Product Plan

**Status:** Proposed product expansion; documentation/research only.  
**Date:** 2026-12-24  
**Depends on:** P11 OCR application productization and release acceptance.  
**Authority:** This document defines post-P11 product direction. P11 remains the active release plan and is not re-scoped by this proposal.

## 1. Product direction

ClearOCR should evolve from an OCR application into a **local-first document and OCR productivity workbench**.

The product's job is not complete when characters are recognized. It is complete when users can inspect, correct, structure, organize, find, reuse and export the information.

### Product statement

> ClearOCR turns images and documents into accurate, reviewable, searchable and reusable content—with a free client-side Web/WASM experience and an optional installed toolkit for local automation.

### Core value

- Extract text from images and documents.
- Reconstruct useful document structure instead of returning undifferentiated text.
- Let users rapidly verify and correct uncertain output against its source.
- Manipulate pages and split/merge document sets.
- Export clean text, searchable PDFs and structured data.
- Repeat work through reusable profiles.
- Search documents processed on the current device.
- Automate filesystem and business workflows through installed CLI/API/MCP tools.

### Product boundaries

ClearOCR is not intended to become a full enterprise document-management platform, collaborative cloud archive, hosted OCR service, chatbot, or general-purpose workflow automation platform. It should remain focused on document intake, processing, review, extraction and delivery.

## 2. Product architecture: two deployment experiences

The deployment boundary is a core product decision, not an afterthought.

### ClearOCR Web — default and free

A static website/app, served from GitHub Pages or another static host. The application runs entirely in the user's browser.

- No SSR, server-side document processing, account, hosted OCR endpoint or required backend.
- Rust/WASM owns shared document semantics and supported processing.
- TypeScript is the thin UI/platform adapter.
- Files remain in the browser; no document bytes or OCR text are sent to ClearOCR servers.
- No per-document compute cost for the project.
- Browser APIs and user permission determine access to local files and output locations.
- Explicitly selected model assets may be downloaded and cached; downloads are visible, versioned, checksum-verified and separately licensed.
- Local browser history is opt-in and subject to browser storage/quota/eviction behavior.
- The default should work without installation and without persistent storage.

The web version supports the complete useful single-session workflow for its supported inputs: import, inspect, prepare, recognize, review, correct, structure, copy and download/export. It must not be presented as a crippled trial of the installed product.

### ClearOCR Local — optional installed capabilities

An optional Windows/Linux desktop and headless/tooling tier, reusing the same Rust application services and versioned contracts.

- Desktop GUI, likely Tauri 2 after an explicit host decision, reusing the web UI.
- Native CLI for scripts, repeatable jobs, folder processing and output-path control.
- Optional loopback-only HTTP API for local integrations.
- Optional MCP stdio server for AI agent/tool hosts.
- Explicitly configured filesystem roots, recursive input, output destinations and naming rules.
- Folder watch and scheduled processing only when deliberately configured by the user or their OS scheduler.
- Persistent local index/history when enabled.
- Optional native parser/model providers that are not viable in browser/WASM.
- No background service by default. serve or watch mode must be explicitly started and configured.

The installed tier adds operating-system integration and automation; it does not create a different OCR implementation.

### Capability boundary

| Capability | Static Web/WASM | Installed Local |
|---|---|---|
| Manual file selection, drag/drop, paste | Yes | Yes |
| Bounded multi-file batch selected by user | Yes | Yes |
| PDF page navigation and page selection | Yes, within browser resource limits | Yes |
| OCR and supported preprocessing | Yes, when a compatible browser engine/model is available | Yes |
| Review, correction and text cleanup | Yes | Yes |
| Profiles and export presets | Browser-local, portable import/export | Persistent files and shared config |
| TXT, Markdown, JSON and supported PDF export | Download | Arbitrary output paths |
| Search within current job | Yes | Yes |
| Search saved local history | Opt-in browser-local, quota bound | Optional persistent index |
| Directory import | Explicit user-selected directory where supported; bounded and foreground | Recursive paths and configured roots |
| Continuous folder monitoring | No | Optional |
| Scheduled jobs | No | OS scheduler / optional local runner |
| Headless processing | No | CLI |
| Programmatic integration | No hosted API; optional user-configured local endpoint is a later enhancement | Local API |
| MCP | No | Optional stdio server |
| Background processing after tab closes | No | Optional local worker |
| Multiple users/shared hosted archive | Not a goal | Not a goal |

Do not imply that a browser can watch arbitrary folders or continue work after a tab closes. The File System Access API may improve explicit file/directory selection and saving in supported browsers, but it is permission-based and not a substitute for an installed watcher. Always provide a standard file-picker/download fallback.

## 3. Product principles

1. **Local-first, not cloud-dependent.** Default processing remains on-device.
2. **Browser-first, not browser-only.** Web is a complete zero-install workflow; native adds OS automation.
3. **One Rust domain contract.** GUI, WASM, CLI, HTTP, MCP and desktop are adapters over shared application services.
4. **Structure before semantics.** Preserve page, region, reading order, table, form and provenance data before building semantic extraction.
5. **Review before trust.** Expose uncertainty and provenance; never silently present unverified output as fact.
6. **Originals are immutable.** Transforms and corrections are reversible; exports are new artifacts.
7. **Profiles are data.** Workflows are versioned, validated and portable, not arbitrary scripts.
8. **Progressive capability.** Clearly distinguish available, experimental, planned and unsupported capabilities on each runtime.
9. **Deterministic where possible.** Prefer parsing, geometry, rules and explicit templates before optional model inference.
10. **No hidden network behavior.** Model acquisition and any external provider are separately disclosed and user-authorized.

## 4. Users and primary jobs

| User | Job to be done | Product response |
|---|---|---|
| Individual / student | Extract text from screenshots, photos, scans or PDFs quickly. | Zero-install web app, copy/export, basic review. |
| Office worker | Process multi-page scans, correct mistakes and produce searchable PDFs. | Page manager, review mode, export profiles. |
| Operations / finance | Extract invoice/form fields repeatedly and validate results. | Reusable extraction templates and structured exports. |
| Researcher | Preserve headings, tables, formulas, figures and page references. | Structured document output, page-aware citations, Markdown/HTML/JSON. |
| Records / archive operator | Process many files with consistent naming and searchable output. | Installed CLI, profiles, batch processing and local indexing. |
| Developer / agent builder | Integrate document extraction into scripts or agent workflows. | CLI, loopback API, MCP and stable JSON contracts. |
| Privacy-conscious user | Process sensitive documents without uploading them. | Local browser or installed execution with visible storage controls. |

## 5. Feature roadmap

Priorities:
- **P0:** required to make the current product workflow coherent or remove an important productivity bottleneck.
- **P1:** high-value next-stage feature.
- **P2:** strategic enhancement after foundations prove useful.
- **Later:** defer unless validation reveals strong demand.

### 5.1 Review and correction workbench

**Goal:** Make verification much faster than reading every recognized line sequentially.

| Feature | Scope | Priority |
|---|---|---|
| Review Mode | Dedicated view that moves through OCR results needing attention. | P0 |
| Uncertainty navigator | Ordered list of uncertain, rejected, low-quality or conflicting regions; jump to each source location. | P0 |
| Source-linked editor | Selecting a text line/word selects its geometry on the source canvas and vice versa. | P0 |
| Magnified source crop | Show a high-resolution crop of selected content while editing. | P0 |
| Keyboard-first review | Next/previous issue, accept, reject, edit, undo/redo, save and export shortcuts. | P0 |
| Status filters | All / needs review / accepted / rejected / edited / user-created. | P0 |
| Edit history | Preserve raw OCR, current edited text and reversible change events. | P0 |
| Find and replace | Search within a document and optionally across selected pages; preview replacements. | P1 |
| Personal correction dictionary | User-managed names, abbreviations, jargon and preferred spellings; suggestions only until accepted. | P1 |
| Bulk accept/reject | Apply only to explicitly selected compatible regions; show counts and support undo. | P1 |
| Review completion summary | Show remaining uncertain regions and unresolved warnings; do not use a misleading accuracy percentage. | P1 |

Review rules:
- OCR output and user edits are separate values with explicit provenance.
- Rerunning recognition never silently overwrites edits.
- A source selection must map through crop/rotate/deskew transforms to original-source coordinates.
- Scores retain their semantics and calibration status. Uncalibrated scores are not called probabilities.
- A text correction may preserve original geometry, but split/merge operations must update geometry relationships or mark geometry approximate.
- OCR text is untrusted content; render as text, not executable HTML.

### 5.2 Page and document workbench

**Goal:** Turn raw scans and mixed page batches into well-formed documents.

| Feature | Scope | Priority |
|---|---|---|
| Visual page manager | Page thumbnails, multi-select, page status, dimensions and source document. | P0 |
| Batch page actions | Rotate, reorder, delete, duplicate and export selected pages. | P1 |
| Split document | Split a multi-page scan into separate documents at user-selected boundaries. | P1 |
| Merge documents | Combine selected pages/documents into a new output without modifying sources. | P1 |
| Blank-page detection | Deterministic diagnostics with user-confirmed removal; preserve original. | P1 |
| Auto-orientation | Detect probable rotation and offer reversible correction. | P1 |
| Duplicate-page detection | Similarity-based candidates with user confirmation. | P2 |
| Separator detection | Detect configured separator sheets, barcodes or blank-page boundaries. | P2 |
| Document boundary suggestions | Suggest likely document starts based on page features; never silently split. | P2 |

Boundary detection can start with explicit user markers, blank-page heuristics and configurable page metadata. Learned classification is optional and must pass a separate corpus gate.

### 5.3 Text cleanup and export

**Goal:** Convert recognized text into usable output without corrupting source evidence.

| Feature | Scope | Priority |
|---|---|---|
| Export profiles | Saved target formats, scope, naming and cleanup options. | P1 |
| Searchable PDF | Preserve original visual page, add reviewed selectable text using source geometry. | P0 / existing P11 task |
| Markdown export | Preserve headings, paragraphs, lists, tables, code and formula notation when represented. | P0 |
| Structured JSON | Versioned lossless document representation with geometry and provenance. | P0 |
| Plain text / sidecar | Text file per document/page, optionally alongside source. | P1 |
| Filename templates | Explicit tokens such as original name, page range, date, document title and user-supplied fields. | P1 |
| Text normalization | Whitespace, Unicode normalization, repeated spaces and punctuation spacing; preview and undo. | P1 |
| Reading-order cleanup | Reconstruct paragraphs and multi-column order from structural data. | P1 |
| Header/footer handling | Detect recurring page furniture; include/exclude it in derived exports. | P2 |
| HTML export | Structured HTML with safe content and optional image assets. | P2 |
| CSV/TSV export | Only for tables with explicit row/column structure. | P2 |
| DOCX/ODT export | Defer until structure and layout fidelity are measured. | Later |

Cleanup must be a separate, versioned transformation layer. Do not overwrite raw OCR. Each transform records input/output revision, options and warnings. No generative rewrite is permitted by default.

### 5.4 Profiles and workflow automation

**Goal:** Make recurring document jobs repeatable across GUI, CLI, API and MCP.

| Feature | Scope | Priority |
|---|---|---|
| Built-in profiles | Quick Text, Searchable PDF, Archive Prep, Screenshot Extraction, Table Export where supported. | P1 |
| Custom profiles | User-configurable preprocessing, recognition, review policy and output settings. | P1 |
| Portable profile format | Versioned JSON profile that can be exported/imported and shared. | P1 |
| Batch profile execution | Apply one profile to a bounded job. | P1 |
| Resume/retry | Retry failed pages/files only; retain successful outputs. | P1 |
| Pipeline preview | Show steps, inputs, outputs and expected file naming before run. | P1 |
| Declarative workflow steps | Validated data-defined steps, no embedded scripting initially. | P1 |
| Profile version/migration | Explicit schema version and safe migration/unsupported-version errors. | P1 |
| Conditional routing | Later rules based on metadata, detected pages, output state or user selection. | P2 |
| Folder watch | Installed Local only; explicit roots, filters, output root and failure behavior. | P2 |
| Scheduled jobs | Installed Local; OS scheduler or explicit local runner. | P2 |

Initial workflow should be a validated sequential pipeline rather than a general-purpose DAG editor. Add branching only when real workflows require it.

Example built-in workflows:
- Quick Text: Import → recognize → optional cleanup → TXT/Markdown.
- Searchable PDF: Import → inspect pages → recognize/extract embedded text → review → searchable PDF.
- Archive Prep: Import → diagnose → orient/deskew → recognize → review → searchable PDF + sidecar text.
- Screenshot: Import → recognize → normalize → copy/export.
- Table Extraction: Import → detect structure → review cells → CSV/JSON.
- Document Separation: Import → page analysis → suggested boundaries → confirm → split/export.

### 5.5 Local history and retrieval

**Goal:** Make previously processed information findable without turning ClearOCR into a forced archive.

| Feature | Scope | Priority |
|---|---|---|
| Recent jobs | Opt-in local job history with reopen, export and delete. | P1 |
| Full-text search | Search text from saved OCR/document results. | P1 |
| Search context | Show matched snippet, file, page and region; jump to source. | P1 |
| Filters | Date, format, status, profile, tags and document metadata. | P2 |
| User tags/notes | User-authored metadata stored separately from parser output. | P2 |
| Saved searches | Persist named queries and filters. | P2 |
| Duplicate document detection | Hash exact files, then optionally compare derived fingerprints. | P2 |

Storage direction:
- Web: explicit opt-in IndexedDB; explain quota/eviction and offer export/backup. No guaranteed durable storage.
- Local: optional SQLite-backed index, with FTS5 considered after benchmark and dependency review.
- Keep source files in their original locations unless users explicitly import/copy them into a managed folder.
- Distinguish an index entry from a retained source file. Deleting history must not imply deletion of an external original.
- Deletion must remove ClearOCR-owned derived content, thumbnails and indexes; report any source file that remains untouched.

### 5.6 Structured extraction

**Goal:** Turn document structure and OCR output into validated fields and tables.

| Feature | Scope | Priority |
|---|---|---|
| Structured document IR | Pages, blocks, text spans, reading order, tables, figures, formulas, geometry and provenance. | P0 foundation |
| Table extraction | Rows, columns, cells, merged cells, cell geometry and source mapping. | P2 |
| User-defined extraction templates | Named fields with types, required/optional, source region and validators. | P2 |
| Region-based extraction | Draw a region and map it to a field or table. | P2 |
| Key-value extraction | Associate label/value pairs using layout and deterministic geometry first. | P2 |
| Form-field extraction | Checkbox/radio/text field candidates; review and source linkage. | P2 |
| Validation rules | Date, currency, numeric ranges, regex, required values and cross-field constraints. | P2 |
| Structured JSON/CSV | Export reviewed fields and tables with source provenance. | P2 |
| Document classification | Optional bounded taxonomy to suggest templates or routing; abstain when uncertain. | Later |
| Semantic/LLM extraction | Optional provider, explicit user selection and separate privacy/cost disclosure. | Later |

Begin with user-authored templates and deterministic parsing/validation. A machine-learning or generative extractor is a provider, not the data contract.

Every extracted value retains field ID/label, raw candidate and corrected value, type and validation, page/region/block source, provider/method/version, confidence semantics, accepted/rejected/edited state, and warnings. A validation failure must not silently become a plausible value.

### 5.7 Document comparison

**Goal:** Identify changes and discrepancies without requiring a separate word processor.

- Compare two OCR text revisions or documents.
- Align pages using page metadata and visual/text similarity.
- Highlight added, removed and changed text.
- Compare selected regions or fields.
- Preserve both source documents and OCR histories.
- Export a diff report with page/region references.

Priority P2. Start with text diff and page mapping; defer semantic comparison.

## 6. Document processing pipeline

A job remains a typed sequence of stages:

1. Intake and safe validation.
2. Source inspection and page enumeration.
3. Optional preprocessing with reversible transforms.
4. Content route selection: embedded text, OCR, native format parser or supported combination.
5. OCR/layout/document-structure provider.
6. Normalize provider output into ClearOCR's document IR.
7. Optional text cleanup/structure normalization as separate transformations.
8. Review and correction.
9. Optional structured-field extraction and validation.
10. Export or index.
11. Cleanup temporary resources and record a minimal job receipt.

Stages need per-page/file progress, cancellation, bounded concurrency, typed errors, partial success and resumable output. Provider failure on one page must not discard completed pages.

### Reuse assessment: OpenCodifier

OpenCodifier may contribute decision and policy primitives around the document pipeline, but it is not an OCR, layout or arbitrary-value extraction engine.

Potentially useful later:
- deterministic rules for selecting among a bounded set of user-defined document/extraction profiles;
- capability- and cost-aware routing between available providers;
- explicit accept / review / abstain policy for structured-field candidates;
- versioned execution traces explaining which workflow steps and rules ran.

Do not use its choice/score/boolean classifier to infer arbitrary text, reconstruct tables or replace OCR/layout providers. Keep ClearOCR's normal workflow independent of OpenCodifier. First implement the smallest ClearOCR-native rule/profile requirements; run P13-013 only if a measurable use case remains. Avoid a direct Git dependency between repositories. If code extraction is justified, isolate the minimal generic component, preserve OpenCodifier's Apache-2.0 notices and review the resulting dependency/license boundary against ClearOCR's MIT distribution.

## 7. Product information architecture

Keep the application compact:
- **Workspace:** intake, page manager, preparation, processing and review.
- **Extract:** structured document, tables and field templates; expose only available capabilities.
- **History:** opt-in recent jobs and search.
- **Profiles:** saved processing/export workflows.
- **Models:** installed/cached model metadata and explicit lifecycle.
- **Settings / Help:** privacy, storage, limits, shortcuts, capabilities and diagnostics.

Do not add a separate top-level screen for every operation. Use contextual inspectors, tabs and progressive disclosure.

Desktop workspace: left document/page rail; center source canvas and overlays; right contextual inspector/text editor; review navigator and issue list; batch/progress panel where relevant.

Mobile: single-column/tabbed source and text views; focused region editor; page strip with touch selection; no drag-only interactions; visible save/export/review actions when valid.

## 8. Delivery sequence

### P11 — Finish usable OCR v1 first

P11 remains authoritative. Finish the end-to-end workflow already scoped: safe intake, first-class PDF, selected production OCR provider, workers, review/editor, copy/export, searchable PDF, local controls, PWA and supported platform packaging.

Do not make P12/P13 features prerequisites for first release unless a concrete dependency is demonstrated.

### P12 — Productivity workbench

1. Review Mode and uncertainty navigator.
2. Source-linked editing and keyboard shortcuts.
3. Page manager improvements, split/merge and blank-page suggestions.
4. Text cleanup and export profiles.
5. Local searchable history.
6. Portable workflow/profile JSON.
7. Better retry/resume and per-file output naming.

Exit: users can process a realistic batch, correct only content needing review, repeat a profile, find a prior result and export clean artifacts without losing provenance.

### P13 — Structured document extraction and automation

1. Stable structured document IR and normalization/migration.
2. Tables, figures, formulas and reading order.
3. Field templates and deterministic validation.
4. Structured JSON/CSV and source-linked review.
5. Installed CLI batch workflows, output destinations and portable profiles.
6. Optional local API and MCP parity for job/profile operations.
7. Folder watch/scheduler as separate opt-in installed features.
8. Optional parser/provider adapters after compatibility, licensing and resource evaluation.

Exit: a recurring workflow can produce validated machine-readable content with traceable source regions through GUI or installed automation tools.

### P14 — Advanced workflows (research-gated)

- Document classification and template suggestion.
- Advanced table reconstruction and complex forms.
- Document comparison.
- Barcode/separator-sheet workflows.
- Optional semantic extraction provider.
- External document-store integrations only if demand is demonstrated.

## 8.1 P11/P12/P13 boundary — avoid rebuilding shipped foundations

P11 remains the source of truth for the v1 product and implementation state. The capability matrix in APP-001 is a frozen v1 contract; do not repurpose it as a wish list or mark proposed P12/P13 work as available.

| Existing P11 item | P11 responsibility | P12/P13 extension |
|---|---|---|
| APP-010 region overlay/editor | Basic synchronized OCR result viewing and text correction, with raw text/edit state. | P12 adds a focused review queue, uncertainty prioritization, issue filters, keyboard-first navigation, magnifier and review-completion summary. Do not rebuild the editor. |
| APP-011 copy/export | Baseline text, selection and versioned JSON export; searchable PDF remains separately gated by APP-023. | P12 adds repeatable export presets, cleanup transforms and safe filename templates. P13 adds structured/table/field projections only when represented. |
| APP-012 local history | Opt-in retention, inspect/export/delete/clear and quota handling. | P12 adds full-text retrieval, source locators, filters and saved searches; do not introduce mandatory document archiving. |
| APP-009 worker/progress/cancel | Browser worker lifecycle and bounded execution. | P12 workflows compose existing job operations and improve resumability; do not create a second job runner. |
| APP-016/017 desktop and packaging | Decide and package a native shell/CLI/server/MCP baseline. | P13 extends existing installed tools with shared profile/job operations and optional folder integration; it does not create a second desktop architecture. |
| Existing CLI / HTTP / MCP | Current basic image recognition adapters. HTTP currently exposes the narrow local /v1/ocr surface; MCP has the OCR tool baseline. | P13 adds selected document/profile/history tools through the shared application service. Do not imply those richer operations already exist. |
| APP-002 / APP-019 schemas | Versioned OCR result and multi-page source/page geometry contracts (schema v2). | P13 audits additive structured-document semantics and introduces a new schema only via an explicit migration ADR and fixtures. |

P12/P13 priority labels are **phase-local**. A P0 in the P12/P13 task plan does not supersede P11 or become a v1 release blocker.

## 8.2 End-to-end user workflows

### Workflow A — quick extraction (Web)

1. Open the static app; no account or installation prompt.
2. Drop/paste/select an image or a bounded PDF.
3. Inspect the source and choose available processing.
4. Run locally in a worker; show actual capability, progress and warnings.
5. Review only the regions that need attention; edit while retaining raw OCR and source links.
6. Copy text or download TXT/Markdown/JSON/searchable PDF where the feature is available.
7. Close without retaining a history entry unless the user opted in.

### Workflow B — searchable multi-page PDF (Web)

1. Import PDF and inspect metadata/page count.
2. Choose pages/ranges and show embedded text versus scanned pages.
3. Extract embedded text or run OCR per page; never duplicate text silently.
4. Review/correct text against source page regions.
5. Export a new searchable PDF and optional sidecar text.
6. Warn that the generated copy is modified and source digital-signature validity is not retained.

### Workflow C — repeat invoice extraction (Web → Local)

1. User defines an invoice profile/template with field IDs, types, required flags and validation rules.
2. On the Web version, test it against a user-selected sample and save/export the profile JSON.
3. Install ClearOCR Local only when recurring filesystem processing or stronger persistence is needed.
4. Reuse the same profile with the CLI against explicitly selected files/folders.
5. Inspect invalid/missing candidates and source regions; never silently accept ambiguous values.
6. Export reviewed JSON/CSV and a job receipt.

### Workflow D — agent integration (Local)

1. User installs/configures the local CLI and optional MCP host integration.
2. Agent inspects supported capabilities and the input document.
3. Agent runs an explicitly named profile or OCR operation.
4. Result is bounded and page/block-locatable; the agent can request particular pages/fields.
5. User reviews uncertain values and authorizes filesystem writes or destructive actions.

### Workflow E — mixed scan separation

1. Import a combined scan.
2. Run blank-page/separator/boundary suggestions.
3. Present a visual boundary review with page thumbnails.
4. User confirms splits and naming.
5. Export new files; preserve source input and record the split recipe.

## 8.3 Product validation and success measures

Treat research findings as hypotheses until validated with representative users. Use task-based usability sessions with people who process receipts/forms, multi-page scans, research PDFs and recurring batches.

Measure:
- **Review efficiency:** time to reach and resolve uncertain items; correction actions per minute; fraction of flagged regions left unresolved. Do not optimize raw speed at the expense of false acceptance.
- **Review quality:** sampled correction agreement against source; edits later reversed; false-positive/false-negative review flags.
- **Export usefulness:** successful first-open rate in target readers, text/reading-order checks, source/page mapping and table structure preservation.
- **Automation reliability:** completed/partial/failed file counts, retry recovery, duplicate suppression and output collision incidents.
- **Extraction quality:** field-level exact match/normalized match, missing/extra field rates, validation pass rate and source-provenance completeness on a licensed dataset.
- **Web performance:** import/first-preview/first-result latency, peak memory, worker responsiveness, cancellation latency and browser storage failures.
- **Privacy:** verify network logs contain no document bytes/text and no implicit local-service requests.

For each release candidate, record corpus composition, language/script, document types, page counts, device/browser, runtime/provider/model revision, configuration, test sample size and failure cases. Do not publish single aggregate accuracy scores without explaining scope and methodology.

Initial qualitative usability gate: a new user should complete quick extraction without reading documentation; a reviewer should correct a small set of injected OCR errors without scanning every page; a developer should run a documented local profile from CLI without using an undocumented server path. Set numeric performance/quality thresholds only after establishing representative baseline data.


## 9. Acceptance criteria

- Web remains static and requires no server-side application runtime.
- No document or OCR text leaves the browser unless the user explicitly configures an external destination.
- Same fixtures produce equivalent domain results across native and WASM adapters within documented provider tolerances.
- Every result retains stable page/region IDs, source mapping and provenance.
- Edits are reversible and not overwritten by re-recognition.
- Uncertain output is reviewable and never silently auto-accepted.
- Export is deterministic for identical inputs/options/provider version, where provider permits.
- Batch limits, cancellation, partial failure and recovery are tested.
- Browser history is opt-in and clearly described as non-durable browser storage.
- Local filesystem automation is opt-in, bounded and testable.
- No hidden service, account, telemetry, remote OCR or automatic model acquisition.
- No feature is presented as available until implementation and acceptance evidence exist.

## 10. Non-goals and guardrails

- No hosted OCR backend or paid ClearOCR cloud requirement.
- No mandatory user account or sync service.
- No full enterprise DMS / multi-user permissions.
- No arbitrary embedded scripts in workflow profiles.
- No claim that OCR confidence is calibrated unless measured.
- No generative correction by default.
- No silent source modification or destructive cleanup.
- No dependency on MinerU or Docling Python runtime for the default Web/WASM product.
- No reuse of third-party model weights without separate license review.

## 11. Related documentation

- [Current application specification](APP_PRODUCT_SPEC.md)
- [Current UX specification](APP_UX_AND_INTERACTION.md)
- [Web/PWA architecture](PWA_AND_PLATFORM_ARCHITECTURE.md)
- [Structured document IR plan](DOCUMENT_IR_AND_EXTRACTION.md)
- [Web vs Local architecture](WEB_AND_LOCAL_AUTOMATION.md)
- [Proposed capability matrix](PRODUCTIVITY_CAPABILITY_MATRIX.md)
- [Product validation protocol](PRODUCTIVITY_VALIDATION.md)
- [Competitive research](../knowledge/PRODUCTIVITY_RESEARCH.md)
- [P12/P13 atomic tasks](../tasks/P12-P13-productivity.md)
- [P11 current release plan](RELEASE_PREPARATION_PLAN.md)
