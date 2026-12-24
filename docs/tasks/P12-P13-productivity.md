# P12/P13 — Productivity Workbench and Structured Extraction

**Status:** Proposed; planning only.  
**Entry condition:** P11 release acceptance, or an explicitly approved parallel task that does not delay P11.  
**Authority:** [Productivity workbench plan](../planning/PRODUCTIVITY_WORKBENCH.md), [Document IR plan](../planning/DOCUMENT_IR_AND_EXTRACTION.md), [Web/Local architecture](../planning/WEB_AND_LOCAL_AUTOMATION.md), [Research](../knowledge/PRODUCTIVITY_RESEARCH.md).

## Program rules

- P11 remains the active release-critical plan. P12/P13 are additive and do not silently change P11 acceptance.
- All tasks use existing shared Rust application/service boundaries.
- Keep Web/WASM useful without native installation.
- Local filesystem automation is opt-in and installed-only.
- Feature status changes require tests/evidence and capability-matrix updates.
- No MinerU/Docling runtime is added to default Web/WASM.
- OpenCodifier remains optional; patterns may be adapted without introducing a runtime dependency.

## P12 — Productivity Workbench

### P12-001 — Product behavior and capability matrix
- Priority: P0 · Size: M · Dependencies: P11 contract.
- Map every proposed feature to Web, Local, CLI, API and MCP availability.
- Separate implemented, experimental, planned and unsupported states.
- Acceptance: no UI affordance or website claim promises an unavailable feature.

### P12-002 — Review Mode state and navigation
- Priority: P0 · Size: L · Dependencies: APP-010.
- Define issue list model; status filters; next/previous uncertain region; selection-to-canvas synchronization; per-page review completion.
- Keep issue ordering deterministic and source-linked.
- Tests: multi-page, empty/partial result, filtered list, keyboard/touch navigation.
- Acceptance: users can move through all reviewable issues without manually searching pages.

### P12-003 — Magnified crop and source-linked editing
- Priority: P0 · Size: L · Dependencies: P12-002/APP-010.
- Add selected-region crop/magnifier; map crop pixels through stored transforms; edit raw/current text separately.
- Tests: rotated/cropped/deskewed sources; polygon mapping; Unicode; long text; rerun conflict.
- Acceptance: every edit remains tied to source geometry and original OCR result.

### P12-004 — Keyboard shortcuts and bulk review
- Priority: P1 · Size: M · Dependencies: P12-002/003.
- Define shortcut map/help; accept/reject/next/previous/undo/redo; explicit bulk selection.
- Tests: focus safety, text-input conflicts, browser reserved shortcuts, assistive technology.
- Acceptance: no destructive action without explicit scope and undo.

### P12-005 — Text normalization and correction dictionary
- Priority: P1 · Size: L · Dependencies: APP-010/011.
- Separate raw, edited and normalized projections; preview each cleanup; maintain user dictionary opt-in.
- Define stable transformation/version metadata.
- Tests: Unicode normalization, line endings, whitespace, punctuation, language-safe non-destructive rules.
- Acceptance: no cleanup silently changes raw OCR or user-edited content.

### P12-006 — Page manager productivity
- Priority: P1 · Size: L · Dependencies: APP-005/006/020.
- Page thumbnails; multi-select; rotate/reorder/delete/duplicate; split/merge into new outputs; page labels/status.
- Tests: mixed page sizes, source identity/order, undo, cancellation and output integrity.
- Acceptance: original source remains immutable; exported document reflects selected working order.

### P12-007 — Blank-page and duplicate-page suggestions
- Priority: P1/P2 · Size: M · Dependencies: P12-006.
- Deterministic image diagnostics first; duplicate candidates via hashes/perceptual feature only after benchmark.
- Suggest, don't auto-delete.
- Tests: near-blank, low contrast, intentional blank backs, duplicate scans with small rotations.
- Acceptance: false positives measured and user confirms removals.

### P12-008 — Export profiles and filename templates
- Priority: P1 · Size: L · Dependencies: APP-011.
- Define portable versioned JSON profile with export target, scope, cleanup, naming and collision behavior.
- Allow web import/export; local persistent profile store later.
- Tests: schema validation, unsafe filename tokens, collision, path traversal, unsupported version migration.
- Acceptance: same profile semantics across Web/WASM and native CLI where capabilities overlap.

### P12-009 — Local history and retrieval
- Priority: P1 · Size: XL · Dependencies: APP-012.
- Opt-in history; search index; result locators; filters; export/delete/clear; browser and native storage capability separation.
- Benchmark IndexedDB search and SQLite FTS5 for native.
- Tests: quota/eviction, migration, cascade deletion, source-file retention, partial index.
- Acceptance: search results locate original page/block and deletion removes ClearOCR-derived records without deleting external originals.

### P12-010 — Workflow/profile execution baseline
- Priority: P1 · Size: XL · Dependencies: P12-008, core app service.
- Implement validated sequential step definitions; capability checks; progress/cancel; bounded per-file/page execution; retry/resume.
- No user-authored scripts and no arbitrary filesystem operations.
- Tests: invalid step, unsupported provider, cancellation, partial success, determinism and output collision.
- Acceptance: one portable profile runs from web and native adapter for common supported steps.

### P12-011 — P12 accessibility and performance
- Priority: P0 · Size: M · Dependencies: P12-002 through P12-010.
- Review 320px mobile, keyboard-only, screen reader, 200% zoom, large document virtualization and low-memory browsers.
- Acceptance: no feature blocks main thread or hides keyboard actions; P12 performance budgets documented.

## P13 — Structured Document and Local Automation

### P13-001 — Audit existing schema v2 against document IR
- Priority: P0 · Size: M · Dependencies: P11 APP-002/019.
- Map current OcrDocument/PageResult/TextLine/GlyphRegion to proposed Document/Page/Block/Span concepts.
- Identify additive gaps and incompatible changes.
- Acceptance: compatibility report and schema evolution proposal; no implementation change before ADR.

### P13-002 — Structured IR decision and schema migration ADR
- Priority: P0 · Size: L · Dependencies: P13-001.
- Select block/inline model, page/reading-order representation, furniture, tables, assets and provenance.
- Define strict versioning and v2 migration.
- Acceptance: fixtures and migration tests drafted before schema bump; CLI/HTTP/MCP/WASM parity retained.

### P13-003 — Typed block, span and provenance model
- Priority: P1 · Size: XL · Dependencies: P13-002.
- Implement only validated first set: text, heading, list, table, figure/image, formula, code, header/footer and field candidate as provider availability allows.
- Keep asset bytes out of domain contract; use stable asset references.
- Acceptance: schema round-trip and source-linked fixture coverage.

### P13-004 — Export projections from canonical IR
- Priority: P1 · Size: L · Dependencies: P13-003.
- Markdown, safe HTML, text, structured JSON and asset package.
- Keep task/status envelope separate.
- Acceptance: output projection tests; escaping/security tests; no structural data silently lost from canonical JSON.

### P13-005 — Table structure provider contract
- Priority: P1 · Size: XL · Dependencies: P13-003, provider registry.
- Define rows, columns, cells, spans, header roles, geometry, provenance and confidence semantics.
- Integrate provider only after measured dataset and runtime/licence gates.
- Acceptance: round-trip, merged-cell fixtures, cell-to-source mapping, native/WASM capability declaration.

### P13-006 — Extraction templates and deterministic fields
- Priority: P1 · Size: XL · Dependencies: P13-003.
- User-defined field IDs/names/types, required flag, source region, extraction strategy, validation rules.
- Implement region text, regex, label/value geometry and table-cell reference first.
- Acceptance: every value has source locator, method, validation state and correction state.

### P13-007 — Structured data review and export
- Priority: P1 · Size: L · Dependencies: P13-006.
- Field/value table, source jump, edit/accept/reject, JSON/CSV export and validation summary.
- Acceptance: exports include field definitions, values, source references, validation outcomes and provenance.

### P13-008 — Native CLI profile execution
- Priority: P1 · Size: L · Dependencies: P12-010.
- Add inspect/run/profile validate/profile list/export commands aligned with existing CLI.
- Stable exit codes and JSON output.
- Acceptance: CLI invokes same application service and produces equivalent fixture outputs.

### P13-009 — Optional local HTTP job/profile API
- Priority: P2 · Size: L · Dependencies: P13-008.
- Add only endpoints required by a concrete consumer; loopback/auth/origin/size controls mandatory.
- Preserve existing /v1/ocr contract.
- Acceptance: security tests, local-only default and CLI/API parity.

### P13-010 — MCP productivity tools
- Priority: P2 · Size: M · Dependencies: P13-008.
- Inspect, run profile, retrieve job status/result and search history when enabled.
- Page/block locators and bounded responses; stdio local execution.
- Acceptance: MCP tools call shared service; no huge full-document result unless requested.

### P13-011 — Folder watch and scheduler (installed only)
- Priority: P2 · Size: XL · Dependencies: P13-008.
- Watch only configured roots; debounce/partial-write detection; hash dedupe; bounded queue; retry/quarantine; atomic output.
- Prefer OS scheduler rather than a permanent ClearOCR daemon.
- Acceptance: tests for incomplete files, duplicates, permissions, symlinks, output collisions, cancellation and restart.

### P13-012 — Optional document parser adapters
- Priority: P2 · Size: XL · Dependencies: P13-003/004.
- Evaluate native parser components and external MinerU/Docling process adapters only for a demonstrated format/quality gap.
- Never place Python types in core; map adapter DTOs into ClearOCR IR.
- Check project code license, model licenses, runtime footprint, distribution/attribution obligations and coordinate compatibility.
- Acceptance: feature is optional; Web/WASM and base Local remain functional without external parser installed.

### P13-013 — OpenCodifier decision integration spike (optional)
- Priority: P2 · Size: M · Dependencies: P12-010, P13-006.
- Assess whether document route/template selection or review policy benefits from OpenCodifier's typed rules/decision gates.
- Compare independent lightweight rules in ClearOCR against OpenCodifier adapter or extracted generic crate.
- Do not use decision scoring as OCR/text/field extraction.
- Acceptance: documented measured benefit and license/dependency plan; no runtime coupling unless spike passes.

### P13-014 — Structured extraction security, QA and release gate
- Priority: P0 · Size: L · Dependencies: P13-003 through P13-013 as adopted.
- Fuzz structured JSON, validate URLs/assets, resource budgets and malformed tables; verify source geometry and provenance.
- Acceptance: every shipped capability has licensed fixture corpus, tests and explicit status in capability matrix.

## Cross-cutting completion requirements

For every adopted task:
- update TASKS.md, ROADMAP.md, capability matrix and appropriate user docs;
- add testable evidence and link task receipt;
- verify static Web build does not pull native-only dependencies;
- verify Rust/WASM/native adapter parity where capability is shared;
- update privacy/security and model/dependency license inventory;
- do not change public product claims before release evidence exists.
