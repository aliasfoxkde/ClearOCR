#![allow(clippy::unwrap_used)]
#![allow(clippy::panic)]
//! v2→v3 IR migration and round-trip tests.
//!
//! These tests verify the explicit migration path from schema v2 OCR
//! documents to the v3 structured IR, including geometry preservation,
//! provenance mapping, and round-trip serialization.

use clearocr_core::contract::{read_document_json, OcrDocument};
use clearocr_core::ir::{
    migrate_v2_to_v3, read_document_ir_json, ContentOrigin, Span, IR_SCHEMA_VERSION,
};

const V2_RASTER: &str = include_str!("fixtures/v2_raster_document.json");
const V2_PDF: &str = include_str!("fixtures/v2_pdf_document.json");
const V2_EMBEDDED: &str = include_str!("fixtures/v2_embedded_text_document.json");
const V2_ROUTING: &str = include_str!("fixtures/v2_routing_document.json");

#[test]
fn v2_raster_migrates_to_v3_with_geometry_preserved() {
    let v2 = read_document_json(V2_RASTER).unwrap();
    let v3 = migrate_v2_to_v3(&v2).unwrap();

    assert_eq!(v3.schema_version, IR_SCHEMA_VERSION);
    assert_eq!(v3.document_id, "fixture-v2-raster");
    assert_eq!(v3.pages.len(), 1);

    let page = &v3.pages[0];
    assert_eq!(page.id, "page-1");
    assert_eq!(page.width, 640);
    assert_eq!(page.height, 480);
    assert_eq!(page.reading_order, vec!["line-1"]);
    assert_eq!(page.blocks.len(), 1);

    let block = &page.blocks[0];
    assert_eq!(block.block_id, "line-1");
    assert_eq!(block.origin, ContentOrigin::Ocr);
    assert_eq!(block.raw_text.as_deref(), Some("AB"));
    assert_eq!(block.bounds.unwrap().x, 3);
    assert_eq!(block.bounds.unwrap().y, 4);

    // Source bounds computed from identity transform.
    let source_bounds = block.source_bounds.unwrap();
    assert_eq!(source_bounds.x, 3.0);
    assert_eq!(source_bounds.y, 4.0);
    assert_eq!(source_bounds.width, 20.0);
    assert_eq!(source_bounds.height, 10.0);

    // Glyphs become spans with confidence and acceptance preserved.
    assert_eq!(block.spans.len(), 2);
    match &block.spans[0] {
        Span::Text {
            text,
            confidence,
            acceptance,
            bounds,
            abstention_reason,
            ..
        } => {
            assert_eq!(text, "A");
            assert_eq!(confidence.unwrap(), 0.9);
            assert_eq!(
                acceptance.unwrap(),
                clearocr_core::contract::AcceptanceState::Accepted
            );
            assert_eq!(bounds.unwrap().x, 3);
            assert_eq!(abstention_reason.as_deref(), None);
        }
        _ => panic!("expected Text span"),
    }
    match &block.spans[1] {
        Span::Text {
            text,
            confidence,
            acceptance,
            abstention_reason,
            ..
        } => {
            assert_eq!(text, "B");
            assert_eq!(confidence.unwrap(), 0.4);
            assert_eq!(
                acceptance.unwrap(),
                clearocr_core::contract::AcceptanceState::Uncertain
            );
            assert_eq!(abstention_reason.as_deref(), Some("low similarity"));
        }
        _ => panic!("expected Text span"),
    }
}

#[test]
fn v2_pdf_migrates_with_source_bounds_computed() {
    let v2 = read_document_json(V2_PDF).unwrap();
    let v3 = migrate_v2_to_v3(&v2).unwrap();

    let page = &v3.pages[0];
    let block = &page.blocks[0];

    // Raster bounds preserved exactly.
    assert_eq!(block.bounds.unwrap().x, 100);
    assert_eq!(block.bounds.unwrap().y, 200);

    // Source bounds computed via 90° rotation transform.
    // Transform: x' = 0*x + (-0.5)*y + 590, y' = 0.5*x + 0*y + 20
    // Corners: (100,200), (160,200), (100,220), (160,220)
    // Mapped: (490,70), (490,100), (480,70), (480,100)
    // AABB: x=480, y=70, width=10, height=30
    let source_bounds = block.source_bounds.unwrap();
    assert!((source_bounds.x - 480.0).abs() < 0.01);
    assert!((source_bounds.y - 70.0).abs() < 0.01);
    assert!((source_bounds.width - 10.0).abs() < 0.01);
    assert!((source_bounds.height - 30.0).abs() < 0.01);
}

#[test]
fn v2_embedded_text_migrates_without_ocr_scores() {
    let v2 = read_document_json(V2_EMBEDDED).unwrap();
    let v3 = migrate_v2_to_v3(&v2).unwrap();

    let block = &v3.pages[0].blocks[0];
    assert_eq!(block.block_id, "line-1");
    assert_eq!(
        block.origin,
        ContentOrigin::EmbeddedText {
            extractor: "pdfjs 6".to_owned()
        }
    );
    assert_eq!(
        block.raw_text.as_deref(),
        Some("Embedded text from PDF layer")
    );

    // Embedded text becomes one span with the full line text, no confidence.
    assert_eq!(block.spans.len(), 1);
    match &block.spans[0] {
        Span::Text {
            text,
            confidence,
            acceptance,
            ..
        } => {
            assert_eq!(text, "Embedded text from PDF layer");
            assert_eq!(confidence, &None);
            assert_eq!(acceptance, &None);
        }
        _ => panic!("expected Text span"),
    }
}

#[test]
fn v2_routing_migrates_with_decisions_preserved() {
    let v2 = read_document_json(V2_ROUTING).unwrap();
    let v3 = migrate_v2_to_v3(&v2).unwrap();

    let page = &v3.pages[0];
    assert_eq!(page.reading_order, vec!["line-1"]);
    assert_eq!(page.blocks.len(), 1);
    assert_eq!(page.blocks[0].block_id, "line-1");

    // Routing decisions preserved; line_id equals block_id.
    let routing = page.routing.as_ref().unwrap();
    assert_eq!(routing.len(), 1);
    assert_eq!(routing[0].line_id, "line-1");
    assert_eq!(routing[0].attempts.len(), 2);
    assert_eq!(
        routing[0].final_state,
        clearocr_core::contract::AcceptanceState::Accepted
    );
}

#[test]
fn v3_document_round_trips() {
    let v2 = read_document_json(V2_RASTER).unwrap();
    let v3 = migrate_v2_to_v3(&v2).unwrap();

    // Serialize and re-read: the document must be identical.
    let json = serde_json::to_string(&v3).unwrap();
    let decoded = read_document_ir_json(&json).unwrap();
    assert_eq!(decoded, v3);
}

#[test]
fn v3_block_kinds_serialize_correctly() {
    // Verify that BlockKind variants serialize with the expected tags.
    let v2 = read_document_json(V2_RASTER).unwrap();
    let v3 = migrate_v2_to_v3(&v2).unwrap();
    let json = serde_json::to_string(&v3).unwrap();

    // The block should have "kind": "text" in the JSON.
    assert!(json.contains("\"kind\":\"text\""));
    assert!(json.contains("\"block_id\":\"line-1\""));
}

#[test]
fn migration_rejects_wrong_schema_version() {
    let mut v2 = read_document_json(V2_RASTER).unwrap();
    v2.schema_version = 99;
    let result = migrate_v2_to_v3(&v2);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("expected schema version 2"));
}

#[test]
fn reading_order_is_sorted_by_order_field() {
    // Create a v2 document with lines out of order.
    let mut v2 = OcrDocument::new("test-order");
    v2.pages.push(clearocr_core::contract::PageResult {
        id: "page-1".to_owned(),
        index: 0,
        width: 100,
        height: 100,
        source: clearocr_core::contract::PageSource::raster(100, 100),
        lines: vec![
            clearocr_core::contract::TextLine {
                id: "line-2".to_owned(),
                order: 1,
                text: "second".to_owned(),
                bounds: clearocr_core::contract::BoundingBox {
                    x: 0,
                    y: 10,
                    width: 50,
                    height: 10,
                },
                origin: clearocr_core::contract::TextOrigin::Ocr,
                glyphs: vec![],
            },
            clearocr_core::contract::TextLine {
                id: "line-1".to_owned(),
                order: 0,
                text: "first".to_owned(),
                bounds: clearocr_core::contract::BoundingBox {
                    x: 0,
                    y: 0,
                    width: 50,
                    height: 10,
                },
                origin: clearocr_core::contract::TextOrigin::Ocr,
                glyphs: vec![],
            },
        ],
        diagnostics: None,
        routing: None,
    });

    let v3 = migrate_v2_to_v3(&v2).unwrap();
    let page = &v3.pages[0];

    // Reading order should be sorted by the order field.
    assert_eq!(page.reading_order, vec!["line-1", "line-2"]);
    assert_eq!(page.blocks[0].block_id, "line-1");
    assert_eq!(page.blocks[1].block_id, "line-2");
}
