# Structured Document Representation and Extraction Plan

**Status:** Proposed design for P13; groundwork may be prepared during P12.  
**Date:** 2026-12-24  
**Primary references:** MinerU Middle JSON / Structured Content and DoclingDocument.  
**Implementation target:** Rust domain types, serde contracts, native + WASM adapters.

## 1. Why this exists

OCR text alone loses information that matters to users and downstream tools: page boundaries, reading order, columns, headings, tables, cells, forms, formulas, figures, source coordinates and the distinction between embedded text, OCR output and user corrections.

MinerU and Docling demonstrate the value of a unified document representation between parsing and export. ClearOCR should implement its own stable, Rust-native IR rather than adopting either Python project's schema as its internal contract.

## 2. Design inspirations

### MinerU

Current repository documentation describes:
- a strict, versioned MiddleJson with page-level ordered blocks and typed inline spans;
- a separate ModelJson analysis representation;
- consumer-facing Structured Content that removes some intermediate detail;
- derived Markdown, HTML, LaTeX, DOCX, EPUB, PDF and JSON outputs;
- table, figure and equation blocks; captions and footnotes;
- normalized page bounding boxes and PDF layout/source transforms;
- source page references, images and structured output packaging;
- local parsing, CLI, API tasks, document library, cached reads and full-text search.

Useful lessons:
1. Keep an explicit intermediate contract and derive presentation formats from it.
2. Treat page and block geometry as first-class data.
3. Use typed block/span variants instead of loosely interpreted HTML strings.
4. Preserve source-page mapping when processing page ranges or corrected/rotated page images.
5. Make image assets explicit package members and refer to them by stable IDs/paths.
6. Keep command/task status responses distinct from document-content JSON.
7. Separate one-shot parsing from an optional indexed document-library workflow.

Reference: https://github.com/opendatalab/MinerU  
Output contract: https://github.com/opendatalab/MinerU/blob/master/docs/en/reference/output_files.md  
Middle JSON implementation contract: https://github.com/opendatalab/MinerU/tree/master/docs/next/middle-json  
CLI and Doclib skill: https://github.com/opendatalab/MinerU/blob/master/skills/mineru/SKILL.md

### Docling

Docling documents a DoclingDocument with:
- text, table, picture and key/value content items;
- a body hierarchy and a separate furniture hierarchy for headers/footers;
- groups for lists, chapters and other containers;
- parent/child relationships and reading order;
- bounding boxes and provenance on items;
- a unified representation exported as Markdown, HTML, JSON, DocTags, text, chunks and other formats;
- format-specific backends and configurable pipeline stages;
- local/offline use with explicit remote-service opt-in;
- chunking and integrations for downstream retrieval systems.

Useful lessons:
1. Keep content entities separate from the tree/order that arranges them.
2. Model headers/footers as furniture rather than flattening them into body text.
3. Use explicit relationships for tables, figures, captions, nested lists and groups.
4. Preserve provenance on each item, not only on the document.
5. Derive multiple export projections from one representation.
6. Use modular parsers/pipeline options, but keep the core document model independent of a specific parser.
7. Chunking should preserve source references and document structure.

Reference: https://github.com/docling-project/docling  
Document model: https://github.com/docling-project/docling/blob/main/docs/concepts/docling_document.md  
Supported formats: https://github.com/docling-project/docling/blob/main/docs/usage/supported_formats.md  
Advanced pipeline options: https://github.com/docling-project/docling/blob/main/docs/usage/advanced_options.md

These are architecture and product references. ClearOCR must not copy their implementation or depend on their Python frameworks in its default browser build.

## 3. Relationship to current ClearOCR contract

ClearOCR already has a versioned OcrDocument contract (currently schema v2 in the reviewed branch), page/source geometry, stable region identity, text origin/provenance, edit state, warnings and transform validation.

Do not replace this contract or make an incompatible schema change casually.

First:
1. Map existing OcrDocument, PageResult, TextLine and GlyphRegion to this proposal.
2. Identify missing semantics and whether they can be represented additively.
3. Create a schema evolution ADR before any breaking change.
4. Add v2 fixtures and migration tests before consumers change.
5. Keep CLI/HTTP/MCP/WASM round-trip compatibility.

The existing source-coordinate geometry remains authoritative. New normalized/display coordinates must be explicit derived values, never a competing source of truth.

## 3.1 Proposed extraction data contract (separate from OCR output)

Do not overload OCR region fields with business/document extraction concepts. The OCR/document IR describes what was read and where; extraction records describe a user's question/template and the candidate answer.

Proposed entities for design review:
- ExtractionTemplate: stable ID, schema version, name, description, target document type (optional), field definitions and validation policy.
- FieldDefinition: stable field ID, label, value type, required/optional, repeatability, extraction strategy, optional anchor/region, normalization and validators.
- ExtractionRun: document ID/revision, template ID/version, provider/rule versions, start/end status, warnings and per-field candidates.
- FieldCandidate: raw value, normalized value, typed value when parsing succeeds, source locator(s), extraction method, validation results, review state and optional confidence metadata.
- ValidationResult: validator ID/version, pass/fail/warning/unknown state and a safe explanation.

Use stable field IDs that do not depend on display labels. Keep localized labels outside identity. A field can have multiple source locations (for example, a value and a label, or a value assembled from multiple table cells). A repeated field can produce an ordered collection instead of silently concatenating values.

The extraction result is a derived, versioned artifact linked to a document revision. Changing the document, OCR corrections or template must make staleness explicit. Never mutate the canonical source document as a side effect of extraction.

## 3.2 Format and capability scope

Do not interpret Docling's broad input-format list as a ClearOCR format commitment.

Initial focus:
1. Raster images and PDF as P11 sources.
2. Structured output/export from those sources in P12/P13.
3. Text-based formats (such as HTML/Markdown/Office) only as separately scoped later adapters after demand and license/resource review.

Audio, video, email, calendar, EPUB, Apple iWork and enterprise-specific formats are not implied by this roadmap. Unsupported types must fail with an explicit capability result, not a lossy generic parser.


## 4. Proposed conceptual model

This is a domain model proposal, not a final frozen JSON schema.

### Document

- stable document ID;
- schema version;
- source identity (hash, original filename when safe, media type, byte size);
- document metadata (title, author, created date, language when known);
- source type and processing history;
- ordered page references;
- body root and furniture root;
- tags/annotations in separate user-owned records;
- provider/runtime/model identities and warnings.

### Page

- stable page ID and original source page index;
- page dimensions and coordinate space;
- PDF page boxes/rotation when applicable;
- ordered block IDs / structural root;
- source raster reference and optional preview asset;
- reversible transforms between rendered page and original source;
- page-level extraction status and errors.

### Block

Use a typed enum/discriminated union. Initial or reserved variants:
- Title, Heading, Paragraph, TextLine;
- List, ListItem;
- Table, TableRow, TableCell;
- Figure, Image, Chart;
- Equation, Code;
- Form, FormField, KeyValue;
- Header, Footer, Footnote, Caption, Reference;
- PageNumber, Unknown.

Each block may carry:
- stable ID;
- parent and child references or typed nested content;
- page and reading-order position;
- source-space polygon / bounding geometry;
- content payload;
- semantic annotations (layout label, role, language);
- provenance and warnings.

Do not implement every reserved variant in P13. Implement only what an active provider and representative fixtures can validate.

### Inline spans

Represent inline content without parsing HTML:
- text;
- code;
- inline equation/LaTeX;
- hyperlink;
- style annotations (bold, italic, underline, superscript, subscript, etc.).

Validate URLs and sanitize any renderer output. Literal less-than/greater-than/ampersand in OCR text remain text.

### Tables

A table is not just an HTML string. Model:
- table ID and page/source region;
- rows and columns;
- cells with row/column index and optional row/column span;
- cell text/inline content;
- header role;
- cell geometry and provenance;
- optional confidence/uncertainty records.

CSV export is a derived view and may be lossy. Preserve merged-cell and geometry information in the IR/JSON even when CSV cannot represent it.

### Figures, charts and formulas

- Image/figure assets are separate binary resources referenced by stable asset IDs.
- Captions and footnotes are linked blocks, not concatenated strings.
- Equations keep LaTeX/source representation plus optional rendered preview reference.
- Charts may later carry chart/table structure, but don't claim chart understanding until validated.

### Furniture

Headers, footers, page numbers and marginal notes should be distinguishable from main body content. Export profiles can include/exclude furniture without deleting it from the source representation.

## 5. Provenance and confidence

Every text/content item should distinguish:
- EmbeddedText — existing PDF/Office/native text;
- Ocr — recognized from pixels;
- NativeParser — structure extracted by a format parser;
- Derived — generated by cleanup or normalization;
- User — manually entered or corrected.

OCR confidence belongs only to OCR-originated content. Embedded text must not receive an OCR score.

For derived content record source item IDs, transformation ID/version, options hash and provider/version. Keep timestamps only when needed for audit/history, not deterministic identity.

Preserve raw recognition text separately from edited text. For field extraction, retain raw candidate, current value, validation state and user decision.

## 6. Geometry and reading order

- Preserve source pixel or PDF-point coordinates according to each page's declared source space.
- Store transformations explicitly and validate invertibility where required.
- Use polygons where skew/perspective correction or non-rectangular text regions require them.
- Keep reading order separate from geometric position; multi-column documents cannot be reconstructed reliably by a simple top-to-bottom sort.
- Page index is stable and refers to the original source; user page reorder is a document-view ordering, not a mutation of source page identity.
- UI zoom/pan is never persisted as document geometry.
- Every extracted field/table cell links back to source page and region where available.

## 7. Parser/provider boundary

Define capability-driven providers:
- embedded-text extraction provider;
- OCR provider;
- layout/structure provider;
- format-specific parser provider;
- optional table/form extraction provider.

A provider returns output in an adapter DTO, normalized into ClearOCR IR by a tested mapper. Provider-specific Python objects, tensors, sessions and schema types must never enter clearocr-core.

The provider contract exposes provider ID/version, supported formats/page types, capabilities (OCR, layout, tables, formulas, forms, images), target/runtime (WASM, native CPU, native GPU, external process), required model/assets/license/hash, coordinate system/mapping, warnings, partial results and typed errors.

Providers can be absent. The document model and basic export compile without heavyweight model runtimes.

## 8. Export architecture

One canonical representation, multiple derived projections:
- plain text;
- Markdown;
- safe HTML;
- versioned ClearOCR JSON (lossless);
- structured field JSON;
- CSV/TSV for selected validated tables;
- searchable PDF built from reviewed text/coordinates;
- optional packaged ZIP containing JSON, sidecar text and referenced image assets.

Distinguish a lossless interchange format from a convenient consumer format. A consumer projection may flatten layout; it must not be mislabeled as canonical source.

The versioned job/task API response is separate from the document-content schema. Do not put command status, progress or polling tokens inside the document IR.

## 9. Structured extraction workflow

1. User selects a document or page.
2. ClearOCR identifies available structure: text, headings, regions, tables and form candidates.
3. User selects a built-in or custom template.
4. Template defines field ID, display name, type, required flag, optional region anchor, extraction strategy and validation rules.
5. Deterministic extractors run first (region text, label/value geometry, regex, date/currency/number parser, table cell reference).
6. Optional model provider may propose unresolved candidates only when explicitly available and enabled.
7. Results show value, source region, method, validation and uncertainty.
8. User accepts/edits/rejects values.
9. Export reviewed field set to structured JSON/CSV.

Do not begin with a general prompt-to-JSON LLM extractor. Templates provide a testable baseline and reusable productivity.

## 10. Chunking and retrieval

A later optional projection may split documents into chunks for search or downstream RAG, but chunking must:
- respect heading/section boundaries where possible;
- preserve page, block and source locators;
- keep tables/formulas/figures attached to relevant captions or references;
- provide character/token offsets in the chunk's declared text projection;
- never claim full-document coverage if parsing is partial;
- index text/metadata, not inline base64 image payloads.

Chunking is not required for P11/P12 and should not block the structured document representation.

## 11. MinerU and Docling implementation strategy

**Do not embed MinerU or Docling in the default browser/WASM product.** They are Python-centered frameworks with large dependency/model footprints and different runtime assumptions.

Instead:
- Use their schemas, examples and UX as references for ClearOCR IR.
- Build native Rust data types, validation, migrations and exporters.
- Benchmark individual interoperable components only when there is a concrete use case.
- If an installed user explicitly configures an external parser process/service later, integrate through a provider adapter and normalize output to ClearOCR IR.
- Do not make external Python installation a prerequisite for ClearOCR's local baseline.
- Do not treat either project's schema as ClearOCR's public API.

License review:
- Docling repository code is MIT; individual model packages/weights have their own licenses.
- MinerU currently publishes a custom MinerU Open Source License based on Apache 2.0 with additional commercial thresholds and an attribution obligation for online services based on MinerU. Re-check the exact revision before incorporating code, models or service.
- Feature/architecture inspiration alone does not mean code or model reuse. Maintain a dependency and model license inventory for anything actually adopted.

## 12. Proposed acceptance gates

- Existing schema v2 fixtures continue to round-trip or migrate according to a documented contract.
- Provider output normalizes into the same IR across native and WASM where supported.
- Geometry can be traced to source for OCR regions, tables and extracted fields.
- Embedded text and OCR provenance remain distinct.
- Table JSON round-trips merged cells and row/column structure.
- Markdown/HTML exporters escape text safely.
- Search/chunk projections retain page/block locators and partial-result status.
- Export is deterministic for fixed input/schema/provider/options.
- Model and parser availability is explicit and does not silently trigger remote calls.
- Resource limits apply before full page/image allocation.

## 13. Related implementation documents

- [Productivity workbench plan](PRODUCTIVITY_WORKBENCH.md)
- [Productivity capability matrix](PRODUCTIVITY_CAPABILITY_MATRIX.md)
- [Productivity validation protocol](PRODUCTIVITY_VALIDATION.md)
- [Web/Local automation architecture](WEB_AND_LOCAL_AUTOMATION.md)
- [P12/P13 atomic tasks](../tasks/P12-P13-productivity.md)

## 14. References

- MinerU: https://github.com/opendatalab/MinerU
- MinerU output contract: https://github.com/opendatalab/MinerU/blob/master/docs/en/reference/output_files.md
- MinerU current Middle JSON: https://github.com/opendatalab/MinerU/tree/master/docs/next/middle-json
- Docling: https://github.com/docling-project/docling
- DoclingDocument model: https://github.com/docling-project/docling/blob/main/docs/concepts/docling_document.md
- Docling supported formats: https://github.com/docling-project/docling/blob/main/docs/usage/supported_formats.md
