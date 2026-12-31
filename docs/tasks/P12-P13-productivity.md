# P12/P13 — Productivity Workbench and Structured Extraction

**Status:** Proposed; planning only.  
**Entry condition:** P11 release acceptance, or an explicitly approved parallel task that does not delay P11.  
**Authority:** [Productivity workbench plan](../planning/PRODUCTIVITY_WORKBENCH.md), [Document IR plan](../planning/DOCUMENT_IR_AND_EXTRACTION.md), [Web/Local architecture](../planning/WEB_AND_LOCAL_AUTOMATION.md), [Capability matrix](../planning/PRODUCTIVITY_CAPABILITY_MATRIX.md), [Validation protocol](../planning/PRODUCTIVITY_VALIDATION.md), [Research](../knowledge/PRODUCTIVITY_RESEARCH.md).

## Program rules

- P11 remains the active release-critical plan. P12/P13 are additive and do not silently change P11 acceptance.
- Priority labels in this document are phase-local; P12/P13 P0 does not make the work a P11/v1 blocker.
- Do not duplicate APP-010 editor, APP-011 baseline export, APP-012 opt-in history, APP-009 worker lifecycle or APP-016/017 desktop packaging. Extend those foundations.
- APP_CAPABILITY_MATRIX.md remains the frozen v1 evidence contract. Use PRODUCTIVITY_CAPABILITY_MATRIX.md for proposed post-v1 surfaces.
- All tasks use existing shared Rust application/service boundaries.
- Keep Web/WASM useful without native installation.
- Local filesystem automation is opt-in and installed-only.
- Feature status changes require tests/evidence and capability-matrix updates.
- No MinerU/Docling runtime is added to default Web/WASM.
- OpenCodifier remains optional; patterns may be adapted without introducing a runtime dependency.

## P12 — Productivity Workbench

### P12-001 — Product behavior and capability matrix — DONE
- Priority: P0 · Size: M · Dependencies: P11 contract.
- Reconcile proposed features against the frozen v1 APP_CAPABILITY_MATRIX.md without editing that contract.
- Maintain PRODUCTIVITY_CAPABILITY_MATRIX.md with Web/Local/CLI/API/MCP distinctions and explicit current evidence.
- Separate baseline, P11-in-progress, proposed P12/P13, conditional and not-a-goal states.
- Acceptance: no UI affordance or website claim promises an unavailable feature.
- **2026-12-30:** `docs/planning/PRODUCTIVITY_CAPABILITY_MATRIX.md` reconciled with implemented state: P12-002/003/004 rows marked Implemented with file-level evidence, new "Implemented P12 evidence (Web)" section added, and the frozen v1 `APP_CAPABILITY_MATRIX.md` left untouched. No UI affordance or site claim promises an unavailable feature.

### P12-002 — Review Mode state and navigation — DONE
- Priority: P0 · Size: L · Dependencies: APP-010.
- Extend APP-010's basic editor; do not rebuild source/text synchronization.
- Define issue list model; status filters; next/previous uncertain region; selection-to-canvas synchronization; per-page review completion.
- Distinguish low score, engine abstention, warnings and user-created review flags; do not treat every low score as an error.
- Keep issue ordering deterministic and source-linked.
- Tests: multi-page, empty/partial result, filtered list, keyboard/touch navigation.
- Acceptance: users can move through all reviewable issues without manually searching pages.
- **2026-12-30:** Implemented in `web/app/features/local-queue.ts` (commit 576e052): deterministic issue model (`low-score`/`abstention`/`warning`/`user-flag`), status filter toolbar, next/previous uncertain-region navigation, selection-to-canvas synchronization via the source-region overlay, and per-page completion summary. Covered by Playwright tests in `web/app/tests/review-mode.spec.ts`; full web suite green.

### P12-003 — Magnified crop and source-linked editing — DONE
- Priority: P0 · Size: L · Dependencies: P12-002/APP-010.
- Add selected-region crop/magnifier; map crop pixels through stored transforms; edit raw/current text separately.
- Tests: rotated/cropped/deskewed sources; polygon mapping; Unicode; long text; rerun conflict.
- Acceptance: every edit remains tied to source geometry and original OCR result.
- **2026-12-30:** Implemented in `web/app/features/local-queue.ts`: a per-document magnifier panel (`.review-magnifier`) renders a nearest-neighbor zoom of the active line's source region on a 320×160 canvas, with the exact line bounds outlined in lime. The crop rect is derived from the line's source-space bounds plus padding, clamped to the image; line bounds are already mapped back through any preparation transform (`mapBoundsToSource`), so the magnifier always shows the original source geometry. Raw vs. current text remain separate (editor + "Original OCR text" restore). Covered by four Playwright tests in `web/app/tests/review-mode.spec.ts` (crop follows navigation, crop fits source bounds, rotated sources, rerun conflict replaces stale geometry); full web suite green.

### P12-004 — Keyboard shortcuts and bulk review — DONE
- Priority: P1 · Size: M · Dependencies: P12-002/003.
- Define shortcut map/help; accept/reject/next/previous/undo/redo; explicit bulk selection.
- Tests: focus safety, text-input conflicts, browser reserved shortcuts, assistive technology.
- Acceptance: no destructive action without explicit scope and undo.
- **2026-12-29:** Implemented the keyboard-shortcut, undo/redo and help-dialog slice in `web/app/features/local-queue.ts`: global shortcut map (`n`/`p` navigate, `a`/`r`/`f` act on the active line, `Ctrl/Cmd+Z` undo, `Ctrl/Cmd+Shift+Z`/`Ctrl+Y` redo, `?` help), a focus-safe keydown listener that never fires inside text fields, snapshot-based undo/redo for every discrete review action (accept/reject/flag/split/merge/delete/reorder/restore) capped at 50 steps, an initial active-line highlight, and a `?` help dialog. Covered by seven Playwright tests in `web/app/tests/review-mode.spec.ts` (help dialog, `?` toggle, `n`/`p` navigation, `a`/`r` actions, `f` flag, undo/redo, text-input suppression); full web suite green (79 tests).
- **2026-12-30:** Completed the bulk-selection slice. Added "Accept selected (N)" / "Reject selected (N)" toolbar buttons that act on the per-line export checkboxes in the active document, each pushing one undo snapshot before mutating and re-rendering via the shared stack. The checkbox `change` handler now re-renders the toolbar so the bulk counts and enabled state track the selection live. Narrowed the shortcut focus-safety guard (`isTextEditingTarget`) to exclude checkboxes, radios, buttons and other non-text inputs so undo/redo and review shortcuts keep working while a selection checkbox or button has focus. Added three Playwright tests (bulk accept/reject over selection, disabled state with no selection, bulk undo); full web suite green (82 tests), typecheck and lint clean.

### P12-005 — Text normalization and correction dictionary — DONE
- Priority: P1 · Size: L · Dependencies: APP-010/011.
- Separate raw, edited and normalized projections; preview each cleanup; maintain user dictionary opt-in.
- Define stable transformation/version metadata.
- Tests: Unicode normalization, line endings, whitespace, punctuation, language-safe non-destructive rules.
- Acceptance: no cleanup silently changes raw OCR or user-edited content.
- **2026-12-30:** Implemented in `web/app/features/text-normalization.ts` (pure, versioned ruleset: NFKC compatibility folding, CRLF/CR→LF, whitespace collapse/trim, zero-width removal — ZWNJ/ZWJ preserved as script-meaningful) plus an opt-in user dictionary (`from -> to` per line, whole-word bounded, persisted in localStorage). Wired into the review line in `web/app/features/local-queue.ts` as a "Normalize…" panel with a live per-rule before/after preview; nothing is written until the user clicks Apply, and raw OCR text is never mutated. Applied normalizations record `{rulesetVersion, rules, dictionaryApplied, appliedAt}` and render a badge. Covered by three Playwright tests (preview+apply without touching raw text, cancel is non-destructive, dictionary is opt-in); full web suite 76/76 green.

### P12-006 — Page manager productivity — DONE (Web slice)
- Priority: P1 · Size: L · Dependencies: APP-005/006/020.
- Extend APP-005/006/020 and the P11 page contract; do not rebuild import, page selection or PDF rendering.
- Page thumbnails; multi-select; rotate/reorder/delete/duplicate; split/merge into new outputs; page labels/status.
- Tests: mixed page sizes, source identity/order, undo, cancellation and output integrity.
- Acceptance: original source remains immutable; exported document reflects selected working order.
- **2026-12-30:** Implemented the page manager over the working set in `web/app/features/local-queue.ts`: a thumbnail strip with per-page labels, multi-select, reorder (move up/down), delete, and duplicate. The working set is the `reviewedDocuments` array; export iterates it in order, so reordering the array directly controls export order (acceptance criterion 2). Delete/duplicate operate on the working set only; `pdfSource.source.bytes` is never mutated, preserving source immutability (acceptance criterion 1). Covered by five Playwright tests (thumbnail visibility, reorder, delete, duplicate, multi-select bulk actions); full web suite green (88 tests); typecheck/lint/build clean. **Deferred (recorded, not stubbed):** rotation (requires re-deriving the geometry transform chain across overlay/magnifier/source-region mapping; the existing `mapBoundsToSource` path is preparation-time only and does not support post-recognition rotation without a new transform layer) and split/merge-into-new-outputs (architectural mismatch — each PDF page is already a separate single-page `ReviewedDocument`; splitting/merging pages would require a new document model that groups pages, which is out of scope for the working-set page manager). Both are recorded as follow-ups for a future page-grouping model.

### P12-007 — Blank-page and duplicate-page suggestions — DONE (Web slice)
- Priority: P1/P2 · Size: M · Dependencies: P12-006.
- Deterministic image diagnostics first; duplicate candidates via hashes/perceptual feature only after benchmark.
- Suggest, don't auto-delete.
- Tests: near-blank, low contrast, intentional blank backs, duplicate scans with small rotations.
- Acceptance: false positives measured and user confirms removals.
- **2026-12-30:** Implemented in `web/app/features/page-diagnostics.ts` (pure, deterministic): modal-background content-coverage + luminance-stddev blank/low-contrast analysis, and a 64-bit dHash perceptual fingerprint with Hamming-distance duplicate pairing. Wired into the page manager in `web/app/features/local-queue.ts`: per-page advisory badges ("blank?", "low contrast", "duplicate of page N"), a suggestion banner, and a "Select suggested" button that selects suggested pages for review. Suggestions are advisory only — pages are removed only when the user explicitly confirms via Delete (acceptance: user confirms removals). **Benchmark (dHash, 64×64 structured page):** identical=0 bits, 3° rotation=8 bits (within the ≤10 duplicate threshold), different content=25 bits (clearly separated) — recorded in `web/app/tests/review-mode.spec.ts` ("dHash benchmark" test). False-positive check: a normal two-line text page produces no badge and no suggestion banner. Covered by six Playwright tests (near-blank, low-contrast, false-positive, identical duplicate, select-suggested, dHash benchmark); full web suite green (94 tests); typecheck/lint/build clean.

### P12-008 — Export profiles and filename templates — DONE (Web slice)
- Priority: P1 · Size: L · Dependencies: APP-011.
- Define portable versioned JSON profile with export target, scope, cleanup, naming and collision behavior.
- Allow web import/export; local persistent profile store later.
- Tests: schema validation, unsafe filename tokens, collision, path traversal, unsupported version migration.
- Acceptance: same profile semantics across Web/WASM and native CLI where capabilities overlap.
- **2026-12-30:** Implemented the portable profile schema and Web import/export in `web/app/features/export-profile.ts` (pure, versioned: `clearocr.export-profile` v1 with `target`, `scope`, `filename.template`, `collision`; strict boundary validation with typed error envelopes; filename templating `{name}/{date}/{time}/{engine}/{scope}/{count}`; sanitization that collapses path separators/control characters, strips leading dots so `..` cannot survive, and length-caps with a safe fallback). Wired into the export row in `web/app/features/local-queue.ts`: a profile selector plus Save/Load controls; downloads now derive their filename from the active profile's template. Covered by four Playwright tests (save/reload round trip, unsupported-version rejection, malformed-JSON rejection, templated filename drives the download name). Full web suite green (83 tests); typecheck/lint/build clean. **Deferred (recorded, not stubbed):** the local persistent profile store (explicitly "later" in the task) and native CLI profile consumption (P12-010/P13-008 depend on the shared application service); the schema is versioned so those consumers can adopt it without a format change. Collision behavior is captured in the schema but the Web download path relies on browser `download` attribute semantics; deterministic collision handling lands with the persistent store and CLI.

### P12-009 — Local history and retrieval — DONE (Web slice)
- Priority: P1 · Size: XL · Dependencies: APP-012.
- Extend APP-012 opt-in history; do not introduce required archive ownership or move source files.
- Search index; result locators; filters; export/delete/clear; browser and native storage capability separation.
- Web uses quota-bound IndexedDB; native storage choice is benchmarked before SQLite/FTS5 is committed.
- Benchmark IndexedDB search and SQLite FTS5 for native.
- Tests: quota/eviction, migration, cascade deletion, source-file retention, partial index.
- Acceptance: search results locate original page/block and deletion removes ClearOCR-derived records without deleting external originals.
- **2026-12-30:** Implemented the Web slice. `web/app/features/history-search.ts` (pure, deterministic): inverted index over saved document revisions with token AND queries, category/tag/date filters, 1-based line/column locators with snippets, and a versioned JSON export (`clearocr.history-search` v1). Wired into the History view in `web/app/features/document-manager.ts`: search toolbar, result rows with excerpts and locators, storage-estimate readout, and an index cache rebuilt once per library refresh (benchmark: ~1s build on 2962 entries, so keystroke reuse matters). `web/app/features/document-library.ts`: `deleteRevision` (single-revision removal, document and siblings untouched), `storageEstimate`, `LibraryQuotaError` with QuotaExceededError/TimeoutError detection on save and revision delete, and a data-preserving v1→v2 schema migration. Source files are never copied into the library, so deletion cannot touch external originals (structural retention). Benchmark `experiments/history-search-benchmark/` (1500 docs / 2962 entries, Node 24, linux): in-memory index median 11.7ms single-token vs SQLite FTS5 39.5ms; FTS5 wins build time (97ms vs 978ms) — recorded for the native storage decision, no native commitment made. Tests in `web/app/tests/storage.spec.ts`: search+locators, filters, versioned export, single-revision delete, v1→v2 migration without data loss, quota-exceeded friendly message (transaction aborted with QuotaExceededError, matching real IndexedDB behavior); cascade deletion and 1MB/revision-cap limits already covered. Full web suite green (113 tests); typecheck/lint/build/verify-web-build clean. **Deferred (recorded, not stubbed):** native SQLite/FTS5 storage (benchmark recorded; commitment awaits the native adapter task) and page/block-level locators for OCR-sourced entries (history currently indexes Studio Markdown revisions; OCR result history is a separate APP-012 surface).

### P12-010 — Workflow/profile execution baseline — DONE (shared service + Web slice)
- Priority: P1 · Size: XL · Dependencies: P12-008, core app service.
- Implement validated sequential step definitions in the shared application service; compose existing job operations rather than creating a parallel runner.
- Capability checks; progress/cancel; bounded per-file/page execution; retry/resume.
- Web executes only bounded foreground work in the active tab; native execution may add explicit paths and headless operation.
- No user-authored scripts and no arbitrary filesystem operations.
- Tests: invalid step, unsupported provider, cancellation, partial success, determinism and output collision.
- Acceptance: one portable profile runs from web and native adapter for common supported steps.
- **2026-12-30:** Implemented the shared-service runner and the Web slice. `crates/clearocr-app/src/workflow.rs`: versioned `clearocr.workflow` v1 profile (ordered recognize/normalize/export steps plus bounded limits), strict validation with typed errors, pre-execution capability checks, cooperative cancellation between files, bounded per-file/page execution, resume that re-runs only failed/cancelled inputs, and determinism (same inputs produce the same report). `OcrService` gained `recognize_document_as` (explicit engine dispatch through the same decode/contract/diagnostics path) and `is_engine_available` (registry capability probe). 20 unit tests cover invalid schema/version/steps/limits, unsupported engine, cancellation mid-batch, partial success with a malformed image, too-many-files, duplicate document ids, page-limit enforcement, determinism, and normalize/export steps skipped with honest reasons. Web: `web/app/features/workflow-runner.ts` (pure module mirroring the Rust validation, injected recognition executor) wired into the export row in `web/app/features/local-queue.ts` as Load/Run workflow controls; the Web adapter runs recognize steps through the existing OCR worker and reports normalize/export as skipped with reasons rather than silently dropping them. Covered by 7 Playwright tests (disabled-until-loaded, valid load, invalid schema/step/limits rejection, end-to-end run, normalize-skip reporting). Native CLI exposure completed 2026-12-30: `clearocr workflow --profile <profile.json> <inputs...> [--json]` executes the shared-service runner headlessly (neural engine dispatch when a step names it; normalize/export reported as adapter-executed). 5 CLI integration tests cover valid run + JSON report, invalid profile, missing inputs, duplicate document ids, and normalize-skip reporting.

### P12-011 — P12 accessibility and performance — DONE
- Priority: P0 · Size: M · Dependencies: P12-002 through P12-010.
- Review 320px mobile, keyboard-only, screen reader, 200% zoom, large document virtualization and low-memory browsers.
- Acceptance: no feature blocks main thread or hides keyboard actions; P12 performance budgets documented.
- **2026-12-30:** Audited and hardened the adopted P12 Web surfaces. Fixed a real accessibility inconsistency: the side-rail and mobile-nav workspace buttons lacked `aria-current="page"` in the initial markup (only the desktop nav had it), so assistive technology could not track the active view until the first click; both now carry it (`web/app/index.html`). Made the normalization panel keyboard-operable: focus moves to its first control on open, `Escape` closes it from anywhere inside (including the dictionary textarea) and returns focus to the trigger, and Cancel reuses the same close path — it is never a keyboard trap (`web/app/features/local-queue.ts`). Added Playwright coverage: normalization-panel keyboard operability and Escape-close (`review-mode.spec.ts`), and a 200%-zoom (640px effective width) no-horizontal-overflow check (`accessibility.spec.ts`). Documented the binding budget in `docs/planning/P12_PERFORMANCE_BUDGET.md` (threading model, enforced intake limits, per-feature budgets, accessibility budget, and an explicit no-virtualization-yet posture tied to the bounded intake). Full web suite green (79 tests); typecheck/lint/build clean. Large-document virtualization is intentionally deferred behind the bounded intake limits and is recorded as a precondition for any future limit increase.

### P12-012 — Task-based usability validation — DONE (functional protocol; usability study open)
- Priority: P0 · Size: M · Dependencies: P12-002 through P12-010 as adopted.
- Run the scenario protocol in docs/planning/PRODUCTIVITY_VALIDATION.md against representative user types and realistic fixtures.
- Record completion, time, errors, correction reversals, profile reuse and accessibility findings; do not publish unsupported quantitative claims.
- Acceptance: P12 release notes link measured evidence and unresolved gaps.
- **2026-12-30:** Executed the §3 minimum prototype test set (8 scenarios) plus §4 privacy checks against the built Web app (vite preview, headless WebKit) and the native CLI (commit `1560e15`). Results: [PRODUCTIVITY_VALIDATION_RESULTS.md](../planning/PRODUCTIVITY_VALIDATION_RESULTS.md). Scenarios A–G pass (quick extraction, review with seeded errors, searchable-PDF + sidecar export, page-manager split, profile export/import, history search, CLI partial-failure report); scenario H (structured field source mapping) is a recorded gap pending P13-006/007. Privacy: zero external network requests during upload/OCR/review/export; local-only default and opt-in storage confirmed. Limitations recorded: agent-driven functional validation only (no participant metrics, no quantitative claims), synthetic fixtures only (no representative accuracy claim). The participant-based usability-study gate in §6 remains open.

## P13 — Structured Document and Local Automation

### P13-001 — Audit existing schema v2 against document IR
- Status: DONE (compatibility audit only; no contract change).
- Priority: P0 · Size: M · Dependencies: P11 APP-002/019.
- Map current OcrDocument/PageResult/TextLine/GlyphRegion to proposed Document/Page/Block/Span concepts.
- Identify additive gaps and incompatible changes.
- Acceptance: compatibility report and schema evolution proposal; no implementation change before ADR.
- Evidence: [Schema v2 compatibility audit](../planning/SCHEMA_V2_COMPATIBILITY_AUDIT.md) maps current fields, v1→v2 migration/default behavior, adapter consumers, missing IR semantics and the required v2 fixture/migration work. P13-002 remains blocked until the P11 release entry condition is accepted; schema v2 is unchanged.

### P13-002 — Structured IR decision and schema migration ADR — DONE
- Priority: P0 · Size: L · Dependencies: P13-001.
- Select block/inline model, page/reading-order representation, furniture, tables, assets and provenance.
- Define strict versioning and v2 migration.
- Acceptance: fixtures and migration tests drafted before schema bump; CLI/HTTP/MCP/WASM parity retained.
- **2026-12-30:** Produced [ADR-0008](../decisions/ADR-0008-structured-document-ir.md) settling the structured IR decision: distinct `Document` type (not additive to `OcrDocument`), schema v3 through the new type, explicit ordered reading-order reference list, source-space geometry authoritative, stable asset IDs with bytes out of domain contract, five-way provenance origin (EmbeddedText/Ocr/NativeParser/Derived/User), raw recognition preserved separately from edits, explicit tested v2→v3 migration, and extraction contract separate from OCR. Added frozen v1/v2 JSON fixtures (`crates/clearocr-core/tests/fixtures/`: raster, PDF, embedded-text, routing) and a 10-test migration integration suite (`crates/clearocr-core/tests/schema_migration.rs`) pinning the current serialized shape and verifying the v1→v2 migration path. Schema v2 unchanged; no implementation change before P13-003.

### P13-003 — Typed block, span and provenance model — DONE
- Priority: P1 · Size: XL · Dependencies: P13-002.
- Implement only validated first set: text, heading, list, table, figure/image, formula, code, header/footer and field candidate as provider availability allows.
- Keep asset bytes out of domain contract; use stable asset references.
- Acceptance: schema round-trip and source-linked fixture coverage.
- **2026-12-30:** Implemented v3 structured IR in `crates/clearocr-core/src/ir.rs`: Document/Page/Block/Span hierarchy with semantic block kinds (text, heading, list, table, figure, equation, code, header, footer), five-way content provenance, explicit reading-order block IDs, source geometry via page transforms, asset references (bytes external), and lossless v2→v3 migration. Added extraction contract types in `extraction.rs` (template/run schema separate from OCR). Tests: 8 IR migration tests covering geometry preservation, source bounds computation, embedded text handling, routing preservation, round-trip serialization, and reading-order sorting. All 112 clearocr-core tests pass.

### P13-004 — Export projections from canonical IR — DONE
- Priority: P1 · Size: L · Dependencies: P13-003.
- Markdown, safe HTML, text, structured JSON and asset package.
- Keep task/status envelope separate.
- Acceptance: output projection tests; escaping/security tests; no structural data silently lost from canonical JSON.
- **2026-12-30:** Implemented export projections in `crates/clearocr-core/src/export.rs`: plain text (concatenates block text in reading order), Markdown (maps block kinds to Markdown syntax with safe escaping), safe HTML (maps block kinds to HTML elements with full escaping and URL sanitization rejecting javascript:/data: schemes), structured JSON (lossless interchange preserving geometry, provenance, raw text, reading order), and asset package manifest (describes ZIP contents with deterministic paths). All projections deterministic for fixed input. Tests: 25 export projection tests (`crates/clearocr-core/tests/export_projections.rs`) covering correctness, escaping/security, structural data preservation, and determinism. All 137 clearocr-core tests pass.

### P13-005 — Table structure provider contract — DONE
- Priority: P1 · Size: XL · Dependencies: P13-003, provider registry.
- Define rows, columns, cells, spans, header roles, geometry, provenance and confidence semantics.
- Integrate provider only after measured dataset and runtime/licence gates.
- Acceptance: round-trip, merged-cell fixtures, cell-to-source mapping, native/WASM capability declaration.
- **2026-12-30:** Defined the table structure provider contract in `crates/clearocr-core/src/table_provider.rs`: `TableProviderDescriptor` (provider ID/version, supported formats, capabilities — structure/headers/merged-cells/geometry/text/confidence, target runtime — native CPU/WASM/GPU/external process, required assets with license/hash, coordinate system, availability), `TableExtractionResult` adapter DTO (rows/cells with grid position, row/col spans, text, bounds, confidence, warnings, partial flag), `normalize_table_result` mapping DTO→IR `TableRow`/`TableCell` with `NativeParser` provenance and raster bounds, and `provider_supports`/`provider_supports_format` capability checks. Providers can be absent; provider-specific objects never enter clearocr-core. Tests: 14 (`crates/clearocr-core/tests/table_provider.rs`) covering descriptor validation, capability/format checks, normalization structure/geometry/confidence/provenance, merged-cell round-trip, cell-to-source mapping, partial results, runtime/asset declaration. Actual provider integration (e.g. PP-StructureV3) remains gated on measured dataset and runtime/licence gates per the task. All 151 clearocr-core tests pass; clippy `--all-targets` clean.

### P13-006 — Extraction templates and deterministic fields — DONE
- Priority: P1 · Size: XL · Dependencies: P13-003.
- User-defined field IDs/names/types, required flag, source region, extraction strategy, validation rules.
- Implement region text, regex, label/value geometry and table-cell reference first.
- Acceptance: every value has source locator, method, validation state and correction state.
- **2026-12-30:** Implemented the extraction contract behavior in `crates/clearocr-core/src/extraction.rs` (schema) and `crates/clearocr-core/src/extraction_engine.rs` (behavior). Schema: `FieldDefinition` extended with `repeatable`, `strategy`, `normalization`, `validators`; new `ExtractionStrategy` (RegionText/Regex/LabelValue/TableCell), `SourceRegion`, `ValuePlacement`, `Normalization`, `ValidationRule` (NonEmpty/Pattern/TypeMatch/Range/ValidDate/Custom), `ValidationPolicy`, `FieldCandidate` (raw/normalized/typed value, source locators, method, validation, review state), `SourceLocator`, `TableCellRef`, `ExtractionMethod`, `TypedValue`, `ReviewState`, `ValidationState`, `ValidationResult`, `RunStatus`; `ExtractionRun` now carries candidates, status, template/document revision links and warnings. Behavior: `extract_field` and `run_template` apply the four strategies deterministically (pages in index order, blocks in document order), trace every value back to source block(s)/cell(s), apply normalization steps in order, parse typed values, and run validators. All failures are typed `ExtractionError` variants (invalid regex, missing capture group, page/table/cell not found, label not found) — no panics. Added `regex` workspace dependency. 17 integration tests (`crates/clearocr-core/tests/extraction_engine.rs`) cover all four strategies, geometry placement, normalization, validators, run assembly, required-field warnings and every typed error path; full crate suite 168 tests green, clippy `-D warnings` clean, fmt clean.

### P13-007 — Structured data review and export — DONE
- Priority: P1 · Size: L · Dependencies: P13-006.
- Field/value table, source jump, edit/accept/reject, JSON/CSV export and validation summary.
- Acceptance: exports include field definitions, values, source references, validation outcomes and provenance.
- **2026-12-30:** Implemented the review/export layer in `crates/clearocr-core/src/extraction_review.rs`: pure review mutations (`accept_candidate`, `correct_candidate`, `reject_candidate` — each returns a new run, never mutates the canonical run; correction preserves the raw value), `summarize_validation` (pass/fail/warning/unknown counts plus failing field IDs), `export_structured_json` (deterministic JSON with schema `clearocr.extraction-export` v1: field definitions, effective + raw values, source locators, validation results, review state, method, confidence, validation summary, warnings) and `export_csv` (RFC 4180 rows: field_id, label, value, review_state, method, validation, source reference; cell locators render as `p{page}:{table}[{row},{col}]`). CSV is a derived lossy view; geometry/merged-cell data stays in the JSON export per IR plan §Tables. 8 unit tests; full clearocr-core suite green; clippy `-D warnings` and fmt clean. Web slice (review UI) deferred: the Web app has no extraction pipeline yet (no WASM `run_template` binding, no OcrDocument→IR conversion); the shared-service layer is the deliverable per the P13-005/006 pattern.

### P13-008 — Native CLI profile execution — PARTIAL (validate done; inspect/list/export out of scope)
- Priority: P1 · Size: L · Dependencies: P12-010.
- Extend the existing CLI and shared application service; preserve current image OCR command and exit/wire behavior.
- Add inspect/run/profile validate/profile list/export commands only where the app service exposes stable use cases.
- Stable exit codes and JSON output.
- Acceptance: CLI invokes same application service and produces equivalent fixture outputs.
- **2026-12-30:** `clearocr profile validate <path> [--json]` implemented. Parses through the shared service (`clearocr_app::workflow::parse_profile`); exits 0 valid / 2 invalid; `--json` emits `{valid, name, schema, version, steps, limits}` or `{valid: false, error}`. 5 new CLI integration tests (valid human + JSON, invalid human + JSON, missing file); CLI suite 29/29 green, clippy `-D warnings` clean, fmt clean. `run` already exists as `clearocr workflow` (P12-010). `inspect`, `profile list` and `export` are **out of scope**: the app service exposes no stable use case for them (no profile store, no inspect API beyond recognize, export is adapter-executed with no shared-service filesystem I/O). Per the task's own constraint ("only where the app service exposes stable use cases"), they are not added. P13-008 remains open pending a future app-service profile-store/inspect API.

### P13-009 — Optional local HTTP job/profile API
- Priority: P2 · Size: L · Dependencies: P13-008.
- Extend the existing clearocr-server and /v1 contract only for concrete consumers; retain /v1/ocr compatibility.
- Loopback/auth/origin/size controls mandatory.
- Acceptance: security tests, local-only default and CLI/API parity.
- **2026-12-31:** Implemented workflow endpoints: `POST /v1/workflow/validate`, `POST /v1/workflow/run`, `GET /v1/jobs/{id}`, `GET /v1/jobs/{id}/result`, `POST /v1/jobs/{id}/cancel`. Job store with bounded capacity (MAX_JOBS=64), eviction of oldest terminal job, cancellation tokens, and `include_text` control for bounded reports. 12 new server tests (validate accept/reject, run accept/reject invalid profile/empty files/invalid base64/duplicate id/oversized file, job status/result/cancel, include_text true/false, eviction). Server suite 32/32 green, clippy `-D warnings` clean, fmt clean.

### P13-010 — MCP productivity tools
- Priority: P2 · Size: M · Dependencies: P13-008.
- Extend the existing stdio MCP server and OCR tool surface; call the same shared application service as CLI.
- Inspect, run profile, retrieve job status/result and search history when enabled.
- Page/block locators and bounded responses; stdio local execution.
- Acceptance: MCP tools call shared service; no huge full-document result unless requested.
- **2026-12-31:** Implemented `workflow_validate` and `workflow_run` tools. Both call the shared `clearocr_app::workflow` service (parse_profile, WorkflowRunner, report_to_json). `workflow_run` accepts `include_text` to bound report size. 9 new MCP tests (tool list, validate accept/reject, run complete/reject empty/duplicate/invalid base64, include_text false, unknown tool). MCP suite 34/34 unit + 5/5 stdio green, clippy `-D warnings` clean, fmt clean.

### P13-011 — Folder watch and scheduler (installed only)
- Priority: P2 · Size: XL · Dependencies: P13-008.
- Watch only configured roots; debounce/partial-write detection; hash dedupe; bounded queue; retry/quarantine; atomic output.
- Prefer OS scheduler rather than a permanent ClearOCR daemon.
- Acceptance: tests for incomplete files, duplicates, permissions, symlinks, output collisions, cancellation and restart.
- **2026-12-31:** Implemented `clearocr-app::watch` module and `clearocr watch` CLI subcommand. Scan configured roots (non-recursive default, recursive with symlink protection), SHA-256 content-hash dedupe with persistent JSON state, bounded queue via `--max-files`, atomic output (temp + rename), quarantine with reason files, cooperative `CancellationToken`. OS-scheduler invocation (cron/systemd timer) per spec preference — no permanent daemon. 15 acceptance tests: incomplete files (size limit), duplicates, permissions, symlinks, output collisions, cancellation, restart/state persistence. Clippy `-D warnings` clean.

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
- Priority: P0 · Size: L · Dependencies: P13-003 through P13-013 and P13-015 as adopted.
- Fuzz structured JSON, validate URLs/assets, resource budgets and malformed tables; verify source geometry and provenance.
- Acceptance: every shipped capability has licensed fixture corpus, tests and explicit status in capability matrix.
- **2026-12-31:** Security audit of the structured-IR boundary found and fixed four real defects, with regression tests in `crates/clearocr-core/tests/security_gate.rs` (25 tests):
  1. **XSS via hyperlink URLs** (`export.rs`): `sanitize_url` was a no-op — both branches returned `escape_html(url)`, so `javascript:`/`data:` URLs reached `href` attributes. Replaced with `is_safe_url` (scheme allowlist `http:`/`https:`/`mailto:`, case-folded, leading whitespace/control characters trimmed as browsers do); rejected schemes render the label as plain text, never a link. Two export tests that pinned the vulnerable behavior were updated to assert the safe contract.
  2. **Asset package path traversal** (`export.rs`): `asset_package_manifest` interpolated raw asset IDs into package paths, so `../../etc/passwd` escaped `assets/`. Asset IDs are now sanitized to `[A-Za-z0-9._-]` (64-char cap), dot-only segments are replaced, leading dots stripped, and sanitized collisions get deterministic `-2`, `-3`, … suffixes.
  3. **Silent table coercion** (`table_provider.rs`): `normalize_table_result` cast hostile bounds (`as u32` saturating NaN/∞/negatives) and passed zero spans through. Now returns `Result<Vec<TableRow>, TableNormalizationError>` with typed `WrongSchemaVersion`/`InvalidSpan`/`InvalidBounds` errors; bounds must be finite, non-negative and ≤ `u32::MAX`.
  4. **CSV formula injection** (`extraction_review.rs`): document-derived values beginning with `=`, `+`, `-`, `@` or tab are now prefixed with `'` (OWASP-aligned). Documented trade-off: bare negative numbers become text.
  Also verified: malformed/truncated/deeply-nested JSON is rejected with errors (serde recursion limit, no stack overflow); unknown top-level fields are ignored (forward compatibility); document geometry and provenance survive a JSON round-trip. All 205 clearocr-core tests pass; clippy clean.

### P13-015 — Cross-adapter contract and profile interoperability
- Priority: P1 · Size: L · Dependencies: P12-010, P13-003/004/008 and any adopted API/MCP tasks.
- Run identical versioned fixtures/profiles through supported Web/WASM and native CLI paths.
- Add byte-locked request/result fixtures for JSON/profile contracts; document runtime-specific provider differences.
- Acceptance: shared semantics and deterministic error mapping are demonstrated; no native-only dependency leaks into the WASM build.
- **2026-12-30:** Implemented. Shared fixtures under `fixtures/parity/` (deterministic synthetic PNG + byte-locked compact `OcrDocument` JSON) and `fixtures/profiles/` (versioned valid/invalid `clearocr.workflow` v1 profiles). Recognition parity: `crates/clearocr-wasm/tests/parity.rs` byte-locks the WASM native path against the canonical document and locks exact deterministic error messages; `crates/clearocr-cli/tests/parity.rs` structurally locks the CLI against the same canonical document (normalizing the adapter-specific `document_id`) and locks the typed exit-code/error contract. Both passing demonstrates shared recognition semantics across adapters. Profile contract: `crates/clearocr-app/tests/profile_contract.rs` locks valid/invalid profile parsing and exact validation messages through the shared service (`clearocr_app::workflow::parse_profile`), which both the CLI (`profile validate`) and Web (`workflow-runner.ts`) parse through. Runtime differences documented in `docs/standards/ADAPTER_PARITY.md`. WASM build dependency audit: no native-only dependencies (CI wasm job green).

## Phase exit gates

### P12 exit
- Review Mode measurably improves a seeded-error review task without increasing residual error.
- Users can manipulate selected pages without changing source files.
- Text cleanup is previewable/reversible and preserves raw OCR.
- A portable profile runs in the browser against bounded foreground inputs.
- History/search is opt-in, source-linked and recoverable when browser storage is unavailable.
- Accessibility/performance checks pass for target browsers/devices.

### P13 exit
- Document IR schema and v2 migration contract are approved and tested.
- Tables/fields retain source provenance and survive structured JSON round trips.
- Field review/validation produces correct structured exports on licensed representative fixtures.
- CLI/MCP/API additions reuse shared application services and existing adapter contracts.
- Folder automation is opt-in, bounded, recoverable and restricted to configured roots.
- Provider and model license/resource gates pass; optional parser integrations remain absent from the base product.

## Cross-cutting completion requirements

For every adopted task:
- update TASKS.md, ROADMAP.md, capability matrix and appropriate user docs;
- add testable evidence and link task receipt;
- verify static Web build does not pull native-only dependencies;
- verify Rust/WASM/native adapter parity where capability is shared;
- update privacy/security and model/dependency license inventory;
- do not change public product claims before release evidence exists.
