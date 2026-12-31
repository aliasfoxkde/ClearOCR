# OCR Productivity Research and Competitive Patterns

**Checked:** 2026-12-24  
**Purpose:** Product research for ClearOCR's productivity and automation roadmap.  
**Scope:** Document review, manipulation, batch processing, extraction, organization, search and local automation. This is not OCR-engine ranking.

## 1. Executive findings

OCR productivity products compete on the work surrounding recognition:

1. Get many documents and pages into a job safely.
2. Find and correct recognition mistakes quickly.
3. Turn mixed scans into separate, useful documents.
4. Produce clean, searchable, correctly named outputs.
5. Repeat the same workflow without reconfiguring every job.
6. Find information in previously processed material.
7. Integrate with local scripts and existing processes.
8. Convert unstructured pages into structured, source-linked data.

ClearOCR should not attempt to become a full enterprise document-management system. Its strongest position is a local-first OCR and document workbench, with the browser product as the zero-install entry point and installed tooling for deeper filesystem automation.

## 2. Product references

These products demonstrate distinct productivity patterns. They are references for workflow and UX, not automatic dependencies.

| Product | Relevant productivity capabilities | ClearOCR takeaway |
|---|---|---|
| ABBYY FineReader PDF | Low-confidence text verification, source-image synchronization, magnified word inspection, editable text, comparison and PDF manipulation. | Dedicated Review Mode should take users directly to uncertain regions. |
| NAPS2 | Batch scanning, reusable profiles, auto-save, command-line processing, OCR of existing PDFs and image-to-PDF workflows. | Reusable profiles and CLI automation belong in the product architecture. |
| Stirling PDF | Saved ordered automation pipelines, reusable JSON definitions, folder-scanning pipelines, REST API and local deployment. | A portable workflow definition can be shared between GUI, CLI and API. |
| Paperless-ngx | Full-text search, tags, document types, custom fields and document organization. | Local searchable history is useful, but ClearOCR should not force files into a managed archive. |
| OCRmyPDF | Scriptable searchable-PDF creation, text-layer skip/redo behavior and CLI processing. | Keep a reliable one-command searchable-PDF path. |
| MinerU | Multi-stage document parsing; reading order; page-aware block structure; tables, formulas, figures and images; Markdown and structured JSON; local CLI/API and document-library search. | Treat document understanding as a layer above OCR; use a strict intermediate representation and derived output formats. |
| Docling | Unified DoclingDocument; content hierarchy and groups; separate body/furniture; layout/provenance; configurable conversion pipelines; many input/output formats; chunking, integrations, CLI/API/MCP. | Keep content entities and reading order/relationships explicit; derive exports and retrieval chunks from one source model. |

## 3. MinerU — document intelligence and local library

Repository: https://github.com/opendatalab/MinerU  
Current repository documentation checked: 2026-12-24.

### Relevant productivity ideas

- Convert complex PDFs, images and office documents into Markdown and structured data.
- Preserve page layout, reading order, tables, formulas, figures, captions and image assets.
- Versioned Middle JSON is an intermediate document representation; Structured Content and Markdown are consumer-facing projections.
- Separate page/block data from task/status responses.
- Use locators to revisit specific pages and blocks.
- Offer a one-shot parse path separate from an optional local document library with caching, reading and full-text search.
- Support CLI, API tasks, WebUI and agent skill workflows.
- Provide processing tiers with visible speed/quality/resource trade-offs.
- Preserve source geometry and transforms when rectifying pages.

### ClearOCR implications

1. Build a ClearOCR-owned document IR with explicit schema identity and version.
2. Distinguish intermediate structured output from simplified Markdown/text projections.
3. Use page/block locators in review, search and API results.
4. Keep one-shot processing lightweight; history/search is opt-in.
5. Consider local indexing only in ClearOCR Local initially.
6. Do not make users run a document-library server for basic OCR.

### Important deployment and license notes

MinerU's main implementation is Python-oriented and can require large model/runtime assets. It is not appropriate as a default dependency in the browser/WASM product.

The current MinerU license is a custom MinerU Open Source License based on Apache 2.0 with additional conditions: commercial thresholds and an attribution obligation for online services based on MinerU. Re-check the exact revision and model licenses before any code, model, service or runtime reuse. This plan uses MinerU as a feature/architecture reference, not a code dependency.

References:
- https://github.com/opendatalab/MinerU
- https://github.com/opendatalab/MinerU/blob/master/docs/en/reference/output_files.md
- https://github.com/opendatalab/MinerU/tree/master/docs/next/middle-json
- https://github.com/opendatalab/MinerU/blob/master/skills/mineru/SKILL.md
- https://github.com/opendatalab/MinerU/blob/master/LICENSE.md

## 4. Docling — document representation and conversion pipelines

Repository: https://github.com/docling-project/docling  
Current repository documentation checked: 2026-12-24.

### Relevant productivity ideas

- A unified DoclingDocument represents text, tables, pictures, key/value items, groups and hierarchy.
- Body and furniture distinguish main content from headers, footers and other page furniture.
- Parent/child relationships and reading order are explicit.
- Bounding boxes and provenance are available per item.
- Parsers for different formats normalize into a unified document model.
- Exporters derive Markdown, HTML, JSON, text, DocTags and chunked JSONL.
- Chunking can support downstream retrieval without discarding source references.
- Pipeline options expose processing stages and model/provider choices.
- Local execution supports sensitive/air-gapped workflows; remote services require explicit opt-in.
- CLI, API server and MCP enable local automation and agent integration.

### ClearOCR implications

1. Separate content items from structural hierarchy/reading order.
2. Keep header/footer/furniture out of the main body by default, without deleting it.
3. Represent tables and fields as typed structures rather than opaque HTML.
4. Keep source geometry and provenance on every extracted item.
5. Build renderers/projections from the canonical IR.
6. Treat parser backends as modular and capability-driven.
7. Treat chunking as a later projection that preserves page/block references.
8. Require explicit opt-in for external processing.

Docling's codebase is MIT; model packages and weights have separate licenses. Its supported-format list is much broader than ClearOCR needs. Do not chase every format (audio, video, mail, calendars, Office, etc.) just because Docling does. Select formats based on ClearOCR users and shared Rust/WASM feasibility.

References:
- https://github.com/docling-project/docling
- https://github.com/docling-project/docling/blob/main/docs/concepts/docling_document.md
- https://github.com/docling-project/docling/blob/main/docs/usage/supported_formats.md
- https://github.com/docling-project/docling/blob/main/docs/usage/advanced_options.md

## 5. OpenCodifier — decision-runtime patterns

Repository: https://github.com/aliasfoxkde/OpenCodifier  
License: Apache-2.0. Current README and architecture checked 2026-12-24.

OpenCodifier is a deterministic-first Rust decision runtime, not a general document parser. Its design patterns may be useful around ClearOCR's workflow orchestration:

- Canonical typed intermediate representation and validated schemas.
- Data-defined deterministic rules rather than embedded scripting.
- Decision graphs and explicit ordered stages.
- Cost-aware progression through cheaper and more expensive stages.
- Calibrated confidence, verify/abstain outcomes and explicit policy gates.
- Versioned deterministic traces and metrics.
- Batch decisions and named runtime lanes/profiles.
- Shared core with CLI, HTTP, MCP and WASM adapters.

### Recommended use

Borrow patterns, not a dependency by default:
- validated declarative workflow/profile definitions;
- typed rules for selecting a document route or extraction template;
- cost/capability-aware provider selection;
- explicit accept / review / abstain decisions;
- deterministic execution receipts and stable error codes.

Potential future optional integration:
- route among a small, user-defined set of extraction templates based on metadata/facts;
- recommend whether a job needs a heavier structure provider;
- gate automatic field acceptance versus manual review.

Do **not** use OpenCodifier's choice/score/boolean decision model as a substitute for recognizing arbitrary text, extracting arbitrary values, or reconstructing page layout. That is not its purpose. Keep ClearOCR usable without OpenCodifier. If code is later reused, preserve Apache-2.0 notices and review dependency boundaries; avoid a brittle direct Git dependency between repositories.

References:
- https://github.com/aliasfoxkde/OpenCodifier
- https://github.com/aliasfoxkde/OpenCodifier/blob/main/docs/ARCHITECTURE.md
- https://github.com/aliasfoxkde/OpenCodifier/blob/main/crates/opencodifier-engine/src/rules.rs
- https://github.com/aliasfoxkde/OpenCodifier/blob/main/crates/opencodifier-core/src/trace.rs
- https://github.com/aliasfoxkde/OpenCodifier/blob/main/recipes/README.md

### P13-013 spike result (2026-12-31)

Tested the OpenCodifier MCP server (`codify_decide`, `codify_gate`, `codify_explain`) against four contrasting ClearOCR document-routing states (simple letter, complex form, scanned invoice, handwritten note). Finding: the MCP server's decision cache returns **stale results across distinct states** — identical confidence (0.571), margin (0.143), entropy (0.985) and outcome (`verify`) for all four states despite different cache keys. The `codify_gate` tool shows the same non-discrimination. The underlying `decide` engine computes correct per-state cache keys, but the cached *value* is reused incorrectly across requests.

**Verdict:** No integration. The cache bug makes the decision runtime unreliable for route/template selection or review-policy gating. Revisit after an upstream cache fix. ClearOCR's existing deterministic routing (confidence thresholds, engine registry) remains the correct approach.

## 6. Recurring productivity needs and hypotheses

These are qualitative product signals, not statistically representative demand measurements. Validate with usability tests and issues before treating them as market-wide facts.

| Need | Product implication | Proposed response |
|---|---|---|
| Find text in scanned documents | Extraction should create searchable output and locally searchable history. | Searchable PDF + optional local full-text index. |
| Reduce manual proofreading | Users should not read every word when only some regions are uncertain. | Review Mode and uncertainty navigator. |
| Repeat the same batch process | Re-entering settings is wasteful. | Portable processing/export profiles. |
| Split mixed scans | One scan may contain several logical documents. | Page manager, split/merge and boundary suggestions. |
| Export useful data | A wall of text is insufficient for repeated forms or tables. | Structured document IR, field templates and table export. |
| Keep existing file organization | Users may not want a mandatory archive/import workflow. | Index references to originals; don't force moves/copies. |
| Work privately/offline | Sensitive docs should not require an upload. | Client-side Web/WASM and installed local processing. |
| Automate folders | Browser pages cannot provide reliable continuous filesystem monitoring. | Optional Local CLI/watch/scheduler. |

Community signals reviewed:
- Paperless-ngx discussions/issues about searchable docs, OCR, tagging, notes and archive workflows: https://github.com/paperless-ngx/paperless-ngx/discussions
- Paperless custom-field/zone extraction feature requests: https://github.com/paperless-ngx/paperless-ngx/issues
- NAPS2 CLI/profiles: https://www.naps2.com/doc/command-line
- Stirling PDF pipeline docs: https://docs.stirlingpdf.com/Functionality/Features%20Pipeline/

## 7. Feature recommendations

### Highest-value near-term additions to existing P11
- Review Mode.
- Uncertainty navigator and source-linked magnification.
- Keyboard shortcuts.
- Page operations and split/merge.
- Text normalization/cleanup with preview/undo.
- Export profiles and filename templates.
- Better resume/retry and per-page error isolation.

### Next-stage product features
- Local searchable history.
- Portable declarative profiles.
- Table/form extraction templates.
- Structured field validation and source-linked review.
- Native folder automation and MCP/API parity.

### Deliberate deferrals
- Full document archive/DMS.
- Cloud account/sync.
- LLM document chat as primary interaction.
- Arbitrary workflow scripting.
- Broad Office/audio/video format support.
- Generative extraction as a mandatory dependency.
- Large parser frameworks in the default WASM build.

## 8. Research conclusion

The strongest synthesis is:
- ABBYY: efficient visual verification.
- NAPS2: repeatable batch profiles and CLI.
- Stirling PDF: portable processing pipelines.
- Paperless-ngx: local retrieval and metadata.
- MinerU: strict page-aware structure, locators and document-library workflow.
- Docling: unified document model, hierarchy, provenance and export/chunk projections.
- OpenCodifier: deterministic rules, typed policies, traceability and explicit abstention.

ClearOCR should combine the useful product patterns in a lean Rust architecture, not attempt to reproduce any one project's full stack.
