# ADR-0008 — Structured Document IR and Schema Migration

- **Status:** Accepted (decision); implementation pending P13-003
- **Date:** 2026-12-30
- **Related:** P13-001/002/003; [ADR-0002 Rust core](ADR-0002-rust-core.md); [Schema v2 compatibility audit](../planning/SCHEMA_V2_COMPATIBILITY_AUDIT.md); [Document IR plan](../planning/DOCUMENT_IR_AND_EXTRACTION.md)

## Context

ClearOCR's current contract (schema v2) is an OCR result envelope: pages, lines, glyphs, scores, geometry, provenance. P13 requires a structured document representation (blocks, spans, tables, figures, furniture, reading order, extraction) that goes beyond OCR output. The v2 compatibility audit (P13-001) identified the gaps and migration constraints.

The existing contract already supplies useful IR foundations: source-linked page/line/glyph geometry, stable local IDs, reading order for OCR lines, explicit embedded-text versus OCR origin, acceptance/abstention, warnings, and ordered engine attempts. It does not currently represent a document tree, relationships, semantic block kinds, general inline spans, tables/cells, figures/assets, furniture, language/metadata, or structured extraction runs and fields.

## Decision

### 1. Distinct `Document` type, not additive to `OcrDocument`

The IR is a document tree with typed blocks and inline spans. `OcrDocument` remains the OCR result envelope. The IR embeds the OCR result as a lossless source layer (or migrates every v2 node into equivalent typed nodes). This avoids overloading OCR region fields with document structure concepts.

**Rationale:** The audit confirmed that `OcrDocument` is a strong compatibility seam: CLI, server `/v1/ocr`, MCP and WASM expose or serialize that result rather than defining parallel OCR result types. Adding structured document behavior to the same type would break existing consumers. A distinct `Document` type allows the IR to evolve independently while preserving v2 reads and v1→v2 behavior.

### 2. Schema v3 introduced through the new `Document` type

Strict major-shape gate retained: the reader accepts v1, v2, and v3; v3 is the IR. Migration v2→v3 is explicit and tested.

**Rationale:** The current reader rejects versions other than v1 and v2; this is a strict major-shape gate rather than a general forward-compatible unknown-field policy. Introducing v3 through a new type allows the IR to add required semantics (block kinds, relationships, asset references) without fabricating defaults for v2 fields.

### 3. Reading order is an explicit ordered reference list

Page-level ordered block IDs in reading order, separate from geometric position. Multi-column documents cannot be reconstructed reliably by a simple top-to-bottom sort.

**Rationale:** The IR plan (§6) requires reading order separate from geometric position. The current contract's `TextLine.order` is page-local; the IR generalizes this to blocks.

### 4. Source geometry: blocks/spans carry source-space polygons/bboxes

Page-level transforms (`raster_to_source`, `raster_to_pdf`) remain authoritative. Normalized/display coordinates are derived values, never a competing source of truth.

**Rationale:** The IR plan (§3) states: "The existing source-coordinate geometry remains authoritative. New normalized/display coordinates must be explicit derived values, never a competing source of truth."

### 5. Assets: stable asset IDs, bytes out of domain contract

Image/figure assets are separate binary resources referenced by stable asset IDs. Asset bytes are out of the domain contract.

**Rationale:** The IR plan (§4, Figures) requires asset bytes to be separate binary resources. This keeps the IR transport-agnostic and avoids embedding large payloads in JSON.

### 6. Provenance: every content item distinguishes origin

EmbeddedText, Ocr, NativeParser, Derived, User. OCR confidence belongs only to OCR-originated content.

**Rationale:** The IR plan (§5) requires this distinction. The current contract's `TextOrigin` enum already distinguishes Ocr and EmbeddedText; the IR extends this to NativeParser, Derived, and User.

### 7. User edits/derived normalization: separate from raw recognition

Raw recognition text preserved; edited text in a separate field or layer.

**Rationale:** The IR plan (§5) requires preserving raw recognition text separately from edited text. The current contract's `AcceptanceState::Edited` already signals user edits; the IR will add an explicit `edited_text` field or a separate edit layer.

### 8. Migration policy: v2→v3 maps every v2 node into equivalent typed nodes

Identity, ordering, provenance, missing values, and unknown fields documented. No silent relabeling.

**Rationale:** The audit (§Proposed migration direction) requires: "Prefer a new canonical document representation that can contain the existing OCR result as a lossless source layer or migrate every v2 page/line/glyph into equivalent typed nodes." The migration must be explicit and tested.

### 9. Extraction contract separate

ExtractionTemplate, FieldDefinition, ExtractionRun, FieldCandidate, ValidationResult are a separate derived artifact linked to a document revision. Never mutate the canonical source document.

**Rationale:** The IR plan (§3.1) requires: "Do not overload OCR region fields with business/document extraction concepts." Extraction is a derived, versioned artifact.

## Consequences

- P13-003 implements the typed block/span model.
- P13-004 implements export projections.
- CLI/HTTP/MCP/WASM parity retained: the Document type is in clearocr-core, adapters serialize it.
- v2 fixtures continue to round-trip or migrate according to the documented contract.
- The frozen v1/v2 fixtures in `crates/clearocr-core/tests/fixtures/` pin the current serialized shape and verify the v1→v2 migration path.

## Evidence

- Schema v2 compatibility audit: `docs/planning/SCHEMA_V2_COMPATIBILITY_AUDIT.md` (P13-001, complete).
- Frozen fixtures: `crates/clearocr-core/tests/fixtures/v1_raster_document.json`, `v2_raster_document.json`, `v2_pdf_document.json`, `v2_embedded_text_document.json`, `v2_routing_document.json`.
- Migration tests: `crates/clearocr-core/tests/schema_migration.rs` (10 tests, all passing).
- Current contract: `crates/clearocr-core/src/contract.rs` (SCHEMA_VERSION = 2).

## Open items for P13-003

- Define the exact `Document`, `Page`, `Block`, `Span` type hierarchy.
- Implement the v2→v3 migration function with fixtures.
- Add block/span round-trip tests.
- Define asset reference schema.
- Define extraction template/run schema (separate from OCR contract).
