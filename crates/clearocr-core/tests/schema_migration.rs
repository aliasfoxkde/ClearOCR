#![allow(clippy::unwrap_used)]
#![allow(clippy::panic)]
//! Frozen-fixture migration and round-trip tests for the shared OCR contract.
//!
//! These tests pin the serialized shape of schema v1 and v2 documents and
//! verify the v1→v2 migration path. They are the compatibility evidence
//! required by P13-002 before any schema bump.
//!
//! Fixture files live in `tests/fixtures/` and are loaded with `include_str!`.
//! Each fixture is a complete, valid document that exercises a specific
//! contract feature (raster, PDF, embedded text, routing).

use clearocr_core::contract::{
    read_document_json, AcceptanceState, ContractMigrationError, OcrDocument, PageSource,
    TextOrigin, SCHEMA_VERSION,
};

const V1_RASTER: &str = include_str!("fixtures/v1_raster_document.json");
const V2_RASTER: &str = include_str!("fixtures/v2_raster_document.json");
const V2_PDF: &str = include_str!("fixtures/v2_pdf_document.json");
const V2_EMBEDDED: &str = include_str!("fixtures/v2_embedded_text_document.json");
const V2_ROUTING: &str = include_str!("fixtures/v2_routing_document.json");

#[test]
fn v1_fixture_migrates_to_v2_with_identity_transform() {
    let doc = read_document_json(V1_RASTER).unwrap();
    assert_eq!(doc.schema_version, SCHEMA_VERSION);
    assert_eq!(doc.provenance.schema_version, SCHEMA_VERSION);
    assert_eq!(doc.document_id, "fixture-v1-raster");
    assert_eq!(doc.pages.len(), 1);

    let page = &doc.pages[0];
    assert_eq!(page.width, 640);
    assert_eq!(page.height, 480);
    // Migration adds an explicit identity raster source.
    assert_eq!(page.source, PageSource::raster(640, 480));
    // Migration adds explicit OCR origin to every line.
    assert_eq!(page.lines[0].origin, TextOrigin::Ocr);
    // Geometry is preserved verbatim.
    assert_eq!(page.lines[0].bounds.x, 3);
    assert_eq!(page.lines[0].bounds.y, 4);
    assert_eq!(page.lines[0].glyphs.len(), 2);
    assert_eq!(page.lines[0].glyphs[0].character, "A");
    assert_eq!(
        page.lines[0].glyphs[1].acceptance,
        AcceptanceState::Uncertain
    );
}

#[test]
fn v2_raster_fixture_round_trips() {
    let doc = read_document_json(V2_RASTER).unwrap();
    assert_eq!(doc.schema_version, SCHEMA_VERSION);
    assert_eq!(doc.document_id, "fixture-v2-raster");

    // Re-serialize and re-read: the document must be identical.
    let json = serde_json::to_string(&doc).unwrap();
    let decoded: OcrDocument = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, doc);
}

#[test]
fn v2_pdf_fixture_validates_transform_and_geometry() {
    let doc = read_document_json(V2_PDF).unwrap();
    assert_eq!(doc.schema_version, SCHEMA_VERSION);
    assert_eq!(doc.document_id, "fixture-v2-pdf");

    let page = &doc.pages[0];
    // The PDF source must validate against the raster dimensions.
    page.source.validate(page.width, page.height).unwrap();
    // The transform is a 90-degree rotation with translation.
    match &page.source {
        PageSource::Pdf {
            rotation_degrees,
            render_dpi,
            ..
        } => {
            assert_eq!(*rotation_degrees, 90);
            assert_eq!(*render_dpi, 144);
        }
        other @ PageSource::Raster { .. } => panic!("expected PDF source, got {other:?}"),
    }
}

#[test]
fn v2_embedded_text_fixture_has_no_ocr_glyphs() {
    let doc = read_document_json(V2_EMBEDDED).unwrap();
    assert_eq!(doc.schema_version, SCHEMA_VERSION);
    assert_eq!(doc.document_id, "fixture-v2-embedded");

    let line = &doc.pages[0].lines[0];
    match &line.origin {
        TextOrigin::EmbeddedText { extractor } => {
            assert_eq!(extractor, "pdfjs 6");
        }
        other @ TextOrigin::Ocr => panic!("expected embedded_text origin, got {other:?}"),
    }
    // Embedded text must not carry OCR glyph scores.
    assert_eq!(line.glyphs, Vec::new());
    // The document validates the embedded-text/no-OCR-glyph invariant.
    doc.validate().unwrap();
}

#[test]
fn v2_routing_fixture_preserves_attempts_and_reason() {
    let doc = read_document_json(V2_ROUTING).unwrap();
    assert_eq!(doc.schema_version, SCHEMA_VERSION);
    assert_eq!(doc.document_id, "fixture-v2-routing");

    let routing = doc.pages[0].routing.as_ref().unwrap();
    assert_eq!(routing.len(), 1);
    let decision = &routing[0];
    assert_eq!(decision.line_id, "line-1");
    assert_eq!(decision.attempts.len(), 2);
    assert_eq!(
        decision.attempts[0].engine_id,
        "classical-template-baseline"
    );
    assert!(!decision.attempts[0].accepted);
    assert_eq!(decision.attempts[1].engine_id, "fallback-engine");
    assert!(decision.attempts[1].accepted);
    assert_eq!(decision.final_state, AcceptanceState::Accepted);
}

#[test]
fn unsupported_version_is_rejected() {
    let json = r#"{"schema_version": 99, "document_id": "x", "pages": [], "provenance": {"engine": {"id": "t", "version": "1", "scripts": [], "abstention": true, "calibrated": false}, "schema_version": 99, "transforms": []}, "warnings": []}"#;
    let error = read_document_json(json).unwrap_err();
    assert!(matches!(
        error,
        ContractMigrationError::UnsupportedVersion(99)
    ));
}

#[test]
fn malformed_json_is_rejected() {
    let error = read_document_json("{ not json }").unwrap_err();
    assert!(matches!(error, ContractMigrationError::Json(_)));
}

#[test]
fn missing_schema_version_is_rejected() {
    let json = r#"{"document_id": "x", "pages": []}"#;
    let error = read_document_json(json).unwrap_err();
    assert!(matches!(error, ContractMigrationError::InvalidDocument));
}

#[test]
fn all_fixtures_validate_against_current_schema() {
    // Every frozen fixture must pass the current contract's validate().
    for fixture in [V1_RASTER, V2_RASTER, V2_PDF, V2_EMBEDDED, V2_ROUTING] {
        let doc = read_document_json(fixture).unwrap();
        doc.validate().unwrap();
    }
}

#[test]
fn schema_version_constant_is_pinned() {
    // P13-002 requires this to remain 2 until the IR schema bump is implemented.
    assert_eq!(SCHEMA_VERSION, 2);
}
