# Schema v2 compatibility audit for P13

**Status:** P13-001 complete; no contract change authorized by this audit.  
**Audit date:** 2026-12-28  
**Scope:** `clearocr-core` JSON contract and its current CLI, HTTP, MCP, WASM and native application consumers.

## Current contract inventory

`SCHEMA_VERSION` is `2`. `OcrDocument` is the shared result envelope with `document_id`, ordered `pages`, document `provenance`, and `warnings`. `PageResult` carries stable page identity/index, recognition-raster dimensions, typed source metadata and reversible raster-to-source mapping, ordered `TextLine` values, optional diagnostics and optional routing provenance. `TextLine` carries stable ID/order/text/bounds, origin, and glyphs. `GlyphRegion` carries character, raw score, raster bounds, acceptance and abstention reason. `Provenance` currently records engine descriptor, schema version and transform labels.

The contract already supplies useful IR foundations: source-linked page/line/glyph geometry, stable local IDs, reading order for OCR lines, explicit embedded-text versus OCR origin, acceptance/abstention, warnings, and ordered engine attempts. It does not currently represent a document tree, relationships, semantic block kinds, general inline spans, tables/cells, figures/assets, furniture, language/metadata, or structured extraction runs and fields.

## Compatibility and migration behavior

- `read_document_json` accepts current v2 and migrates v1 raster documents to v2.
- V1 migration preserves raster dimensions and pixel-coordinate meaning by adding an identity transform. Missing page source metadata on legacy v2 deserializes to a 1×1 raster default; this is compatibility behavior, not sufficient provenance for newly produced pages.
- Optional `PageResult.diagnostics` and `routing`, `TextLine.origin`, and `PageResult.source` use serde defaults. `GlyphRegion`, `TextLine`, `PageResult`, `Provenance`, and `OcrDocument` otherwise have required serialized fields; adding required fields would break old readers and/or deserialization.
- `OcrDocument::validate` checks top-level/provenance version equality, source mapping validity and the embedded-text/no-OCR-glyph invariant. It does not validate IDs for uniqueness, reading-order continuity, polygon topology, relationship references, asset paths, or structured block graphs because those concepts are not in v2.
- Schema version is included in the document and provenance. The current reader rejects versions other than v1 and v2; this is a strict major-shape gate rather than a general forward-compatible unknown-field policy.

## Consumer and adapter impact

The shared Rust service returns `OcrDocument`; CLI, server `/v1/ocr`, MCP and WASM expose or serialize that result rather than defining parallel OCR result types. The browser app also reads/writes schema-v2 result JSON and has additional UI-only edit/history state. This is a strong compatibility seam: keep OCR result and task/job envelopes separate, and add structured document behavior in the shared Rust domain/application path before exposing adapters.

Before a schema bump, inventory the app's JSON persistence/export/import path and every adapter fixture, including MCP response-size behavior and server OpenAPI output. The CLI and app may have presentation-specific projections, but must not reinterpret canonical geometry or raw OCR text.

## Proposed migration direction (decision required in P13-002)

Prefer a new canonical document representation that can contain the existing OCR result as a lossless source layer or migrate every v2 page/line/glyph into equivalent typed nodes. Keep `OcrDocument` available for v2 reads and v1→v2 behavior. Introduce an explicit v2→new-version migration with fixtures and a documented policy for identity, ordering, provenance, missing values and unknown fields. Do not silently relabel v2 JSON as a newer version.

The model decision must settle whether the next contract is additive to `OcrDocument` or a distinct `Document` type; whether reading order is an explicit ordered reference list; how source geometry and transforms are attached to blocks/spans; how assets use safe stable references; and how user edits/derived normalization remain separate from raw recognition. New fields need serde defaults only when a meaningful safe default exists. Required semantics should be introduced through a new version and validated migration, not fabricated defaults.

No block, span, table, extraction or export schema was added in this task. P13-002 must produce the ADR and migration fixture plan before implementation.

## Evidence and open checks

Source reviewed: `crates/clearocr-core/src/contract.rs`, shared service and adapter references to `OcrDocument`, `docs/ARCHITECTURE.md`, and `docs/planning/DOCUMENT_IR_AND_EXTRACTION.md`. The core test module contains v1 migration, current round-trip and geometry/provenance checks. P13-002 should add explicit frozen v1 and v2 JSON fixture files and adapter-level byte/semantic compatibility tests before any schema bump; current inline tests are not a substitute for those migration fixtures.

This audit is a compatibility report, not a claim that P13-002 or any P13 implementation is complete. P11 release gates remain authoritative.
