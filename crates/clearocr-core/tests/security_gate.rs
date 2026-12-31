#![allow(clippy::unwrap_used)]
#![allow(clippy::panic)]
//! Security regression tests for the structured IR boundary.
//!
//! These tests pin the security-relevant contracts of the export and
//! normalization layers:
//!
//! - malformed JSON input is rejected with typed errors, never panics;
//! - dangerous URL schemes never reach an `href` attribute;
//! - hostile asset IDs cannot escape the `assets/` package directory;
//! - malformed table provider results are rejected, not silently coerced;
//! - spreadsheet formula triggers in CSV values are neutralized;
//! - document geometry and provenance survive a JSON round-trip.

use clearocr_core::contract::{AcceptanceState, BoundingBox, PageSource, Provenance};
use clearocr_core::export::{asset_package_manifest, to_html, to_json, AssetPackageManifest};
use clearocr_core::extraction::{
    ExtractionMethod, ExtractionRun, FieldCandidate, FieldDefinition, RunStatus, SourceLocator,
};
use clearocr_core::extraction_review::export_csv;
use clearocr_core::ir::{
    read_document_ir_json, AssetRef, Block, BlockKind, Document, DocumentMetadata, Page, Span,
    SpanStyle, TableCell, TableRow, IR_SCHEMA_VERSION,
};
use clearocr_core::table_provider::{
    normalize_table_result, TableCellBounds, TableCellDto, TableExtractionResult,
    TableNormalizationError, TableRowDto, TABLE_PROVIDER_SCHEMA_VERSION,
};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn sample_document() -> Document {
    Document {
        schema_version: IR_SCHEMA_VERSION,
        document_id: "security-doc".to_owned(),
        metadata: DocumentMetadata::default(),
        source: None,
        pages: vec![Page {
            id: "page-1".to_owned(),
            index: 0,
            width: 640,
            height: 480,
            source: PageSource::raster(640, 480),
            reading_order: vec!["block-1".to_owned()],
            blocks: vec![Block {
                block_id: "block-1".to_owned(),
                kind: BlockKind::Text {
                    style: SpanStyle::default(),
                },
                bounds: Some(BoundingBox {
                    x: 10,
                    y: 20,
                    width: 100,
                    height: 15,
                }),
                source_bounds: None,
                origin: clearocr_core::ir::ContentOrigin::Ocr,
                confidence: None,
                acceptance: None,
                raw_text: Some("Hello".to_owned()),
                edited_text: None,
                spans: vec![Span::Text {
                    text: "Hello".to_owned(),
                    style: SpanStyle::default(),
                    confidence: Some(0.9),
                    acceptance: Some(AcceptanceState::Accepted),
                    bounds: None,
                    abstention_reason: None,
                }],
            }],
            diagnostics: None,
            routing: None,
        }],
        provenance: Provenance::default(),
        warnings: vec![],
    }
}

fn doc_with_hyperlink(url: &str) -> Document {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].spans[0] = Span::Hyperlink {
        url: url.to_owned(),
        text: Some("Click".to_owned()),
    };
    doc
}

fn doc_with_figure(asset_id: &str) -> Document {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::Figure {
        asset: AssetRef {
            asset_id: asset_id.to_owned(),
            media_type: "image/png".to_owned(),
            byte_size: Some(10),
            sha256: None,
        },
        caption: None,
    };
    doc
}

fn sample_table_result() -> TableExtractionResult {
    TableExtractionResult {
        schema_version: TABLE_PROVIDER_SCHEMA_VERSION,
        provider_id: "test-provider".to_owned(),
        provider_version: "1.0.0".to_owned(),
        rows: vec![TableRowDto {
            cells: vec![TableCellDto {
                row: 0,
                column: 0,
                row_span: 1,
                col_span: 1,
                text: "cell".to_owned(),
                bounds: Some(TableCellBounds {
                    x: 1.0,
                    y: 2.0,
                    width: 3.0,
                    height: 4.0,
                }),
                confidence: Some(0.9),
            }],
            header: false,
        }],
        warnings: vec![],
        partial: false,
    }
}

fn sample_run(value: &str) -> ExtractionRun {
    ExtractionRun {
        schema_version: 1,
        run_id: "run-1".to_owned(),
        template_id: "template-1".to_owned(),
        template_version: None,
        document_id: "doc-1".to_owned(),
        document_revision: None,
        status: RunStatus::Completed,
        candidates: vec![FieldCandidate {
            field_id: "total".to_owned(),
            raw_value: value.to_owned(),
            normalized_value: None,
            typed_value: None,
            source_locators: vec![SourceLocator {
                page: 0,
                block_id: Some("block-1".to_owned()),
                bounds: None,
                cell: None,
            }],
            method: ExtractionMethod::RegionText,
            validation: vec![],
            review_state: clearocr_core::extraction::ReviewState::Unreviewed,
            confidence: None,
        }],
        warnings: vec![],
    }
}

fn sample_fields() -> Vec<FieldDefinition> {
    vec![FieldDefinition {
        field_id: "total".to_owned(),
        label: "Total".to_owned(),
        data_type: clearocr_core::extraction::FieldType::Text,
        required: false,
        repeatable: false,
        description: None,
        strategy: None,
        normalization: vec![],
        validators: vec![],
    }]
}

// ---------------------------------------------------------------------------
// 1. Malformed JSON input is rejected, never panics
// ---------------------------------------------------------------------------

#[test]
fn truncated_json_is_rejected() {
    let doc = sample_document();
    let json = to_json(&doc).unwrap();
    let truncated = &json[..json.len() / 2];
    assert!(read_document_ir_json(truncated).is_err());
}

#[test]
fn empty_json_is_rejected() {
    assert!(read_document_ir_json("").is_err());
}

#[test]
fn wrong_field_types_are_rejected() {
    // schema_version as a string.
    assert!(read_document_ir_json(
        r#"{"schema_version":"3","document_id":"d","pages":[],"provenance":{}}"#
    )
    .is_err());
    // pages as an object instead of an array.
    assert!(read_document_ir_json(
        r#"{"schema_version":3,"document_id":"d","pages":{},"provenance":{}}"#
    )
    .is_err());
}

#[test]
fn wrong_schema_version_is_rejected() {
    let json = r#"{
        "schema_version": 999,
        "document_id": "d",
        "pages": [],
        "provenance": {
            "engine": {
                "id": "e",
                "version": "1",
                "scripts": [],
                "abstention": false,
                "calibrated": false
            },
            "schema_version": 1,
            "transforms": []
        }
    }"#;
    let err = read_document_ir_json(json).unwrap_err();
    assert!(
        err.to_string().contains("IR schema version"),
        "unexpected error: {err}"
    );
}

#[test]
fn unknown_top_level_fields_are_ignored() {
    // Forward compatibility: unknown fields must not break parsing.
    let json = r#"{
        "schema_version": 3,
        "document_id": "d",
        "pages": [],
        "provenance": {
            "engine": {
                "id": "e",
                "version": "1",
                "scripts": [],
                "abstention": false,
                "calibrated": false
            },
            "schema_version": 1,
            "transforms": []
        },
        "future_field": {"nested": [1, 2, 3]}
    }"#;
    assert!(read_document_ir_json(json).is_ok());
}

#[test]
fn deep_nesting_is_rejected_not_panicked() {
    // serde_json has a default recursion limit of 128; deeply nested input
    // must fail with an error rather than overflow the stack.
    let depth = 200;
    let mut json =
        String::from(r#"{"schema_version":3,"document_id":"d","pages":[],"provenance":{},"x":"#);
    for _ in 0..depth {
        json.push('[');
    }
    json.push(']');
    for _ in 0..depth {
        json.push(']');
    }
    json.push('"');
    let result = read_document_ir_json(&json);
    assert!(result.is_err());
}

// ---------------------------------------------------------------------------
// 2. URL scheme validation in HTML export
// ---------------------------------------------------------------------------

#[test]
fn javascript_scheme_never_reaches_href() {
    let html = to_html(&doc_with_hyperlink("javascript:alert(1)"));
    assert!(!html.contains("href=\"javascript:"));
    assert!(!html.contains("<a href"));
    assert!(html.contains("Click"));
}

#[test]
fn javascript_scheme_case_insensitive() {
    let html = to_html(&doc_with_hyperlink("JaVaScRiPt:alert(1)"));
    assert!(!html.contains("<a href"));
}

#[test]
fn javascript_scheme_with_leading_whitespace_rejected() {
    // Browsers ignore leading whitespace before scheme detection.
    let html = to_html(&doc_with_hyperlink("  javascript:alert(1)"));
    assert!(!html.contains("<a href"));
    let html = to_html(&doc_with_hyperlink("\tjavascript:alert(1)"));
    assert!(!html.contains("<a href"));
    let html = to_html(&doc_with_hyperlink("\njavascript:alert(1)"));
    assert!(!html.contains("<a href"));
}

#[test]
fn data_and_vbscript_schemes_rejected() {
    let html = to_html(&doc_with_hyperlink(
        "data:text/html,<script>alert(1)</script>",
    ));
    assert!(!html.contains("<a href"));
    let html = to_html(&doc_with_hyperlink("vbscript:msgbox(1)"));
    assert!(!html.contains("<a href"));
}

#[test]
fn safe_schemes_produce_links() {
    for url in [
        "http://example.com",
        "https://example.com",
        "mailto:a@b.c",
        "HTTP://EXAMPLE.COM",
    ] {
        let html = to_html(&doc_with_hyperlink(url));
        assert!(
            html.contains("<a href=\""),
            "expected a link for {url}, got: {html}"
        );
    }
}

#[test]
fn url_with_quotes_is_escaped_in_href() {
    let html = to_html(&doc_with_hyperlink(
        "http://x.com/\" onmouseover=\"alert(1)",
    ));
    // The quote must be escaped so it cannot break out of the attribute.
    assert!(html.contains("&quot;"));
    assert!(!html.contains("\" onmouseover=\""));
}

// ---------------------------------------------------------------------------
// 3. Asset package path traversal
// ---------------------------------------------------------------------------

#[test]
fn traversal_asset_id_stays_inside_assets_dir() {
    let manifest = asset_package_manifest(&doc_with_figure("../../etc/passwd"));
    let path = &manifest.assets[0].package_path;
    assert!(path.starts_with("assets/"), "path escaped assets/: {path}");
    assert!(!path.contains(".."), "traversal survived: {path}");
    // Exactly one path component after the assets/ prefix.
    assert_eq!(path.matches('/').count(), 1, "nested path survived: {path}");
}

#[test]
fn slash_in_asset_id_is_sanitized() {
    let manifest = asset_package_manifest(&doc_with_figure("a/b"));
    let path = &manifest.assets[0].package_path;
    assert!(path.starts_with("assets/"));
    assert!(!path.contains("a/b"), "slash survived: {path}");
}

#[test]
fn empty_asset_id_falls_back() {
    let manifest = asset_package_manifest(&doc_with_figure(""));
    assert_eq!(manifest.assets[0].package_path, "assets/asset.png");
}

#[test]
fn sanitized_collisions_get_distinct_paths() {
    // Two different IDs that sanitize to the same base must not collide.
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::Figure {
        asset: AssetRef {
            asset_id: "fig/one".to_owned(),
            media_type: "image/png".to_owned(),
            byte_size: None,
            sha256: None,
        },
        caption: None,
    };
    doc.pages[0].blocks.push(Block {
        block_id: "block-2".to_owned(),
        kind: BlockKind::Figure {
            asset: AssetRef {
                asset_id: "fig:one".to_owned(),
                media_type: "image/png".to_owned(),
                byte_size: None,
                sha256: None,
            },
            caption: None,
        },
        bounds: None,
        source_bounds: None,
        origin: clearocr_core::ir::ContentOrigin::Ocr,
        confidence: None,
        acceptance: None,
        raw_text: None,
        edited_text: None,
        spans: vec![],
    });
    doc.pages[0].reading_order.push("block-2".to_owned());
    let manifest = asset_package_manifest(&doc);
    assert_eq!(manifest.assets.len(), 2);
    assert_ne!(
        manifest.assets[0].package_path,
        manifest.assets[1].package_path
    );
    for entry in &manifest.assets {
        assert!(entry.package_path.starts_with("assets/"));
        assert!(!entry.package_path.contains(".."));
    }
}

#[test]
fn normal_asset_id_is_unchanged() {
    let manifest = asset_package_manifest(&doc_with_figure("figure-1"));
    assert_eq!(manifest.assets[0].package_path, "assets/figure-1.png");
}

// ---------------------------------------------------------------------------
// 4. Malformed table provider results
// ---------------------------------------------------------------------------

#[test]
fn table_wrong_schema_version_rejected() {
    let mut result = sample_table_result();
    result.schema_version = TABLE_PROVIDER_SCHEMA_VERSION + 1;
    assert_eq!(
        normalize_table_result(&result),
        Err(TableNormalizationError::WrongSchemaVersion(
            TABLE_PROVIDER_SCHEMA_VERSION + 1
        ))
    );
}

#[test]
fn table_zero_row_span_rejected() {
    let mut result = sample_table_result();
    result.rows[0].cells[0].row_span = 0;
    assert!(matches!(
        normalize_table_result(&result),
        Err(TableNormalizationError::InvalidSpan { .. })
    ));
}

#[test]
fn table_zero_col_span_rejected() {
    let mut result = sample_table_result();
    result.rows[0].cells[0].col_span = 0;
    assert!(matches!(
        normalize_table_result(&result),
        Err(TableNormalizationError::InvalidSpan { .. })
    ));
}

#[test]
fn table_negative_bounds_rejected() {
    let mut result = sample_table_result();
    result.rows[0].cells[0].bounds = Some(TableCellBounds {
        x: -1.0,
        y: 0.0,
        width: 10.0,
        height: 10.0,
    });
    assert!(matches!(
        normalize_table_result(&result),
        Err(TableNormalizationError::InvalidBounds { .. })
    ));
}

#[test]
fn table_non_finite_bounds_rejected() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut result = sample_table_result();
        result.rows[0].cells[0].bounds = Some(TableCellBounds {
            x: bad,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        });
        assert!(
            matches!(
                normalize_table_result(&result),
                Err(TableNormalizationError::InvalidBounds { .. })
            ),
            "expected rejection for bound {bad}"
        );
    }
}

#[test]
fn table_out_of_range_bounds_rejected() {
    let mut result = sample_table_result();
    result.rows[0].cells[0].bounds = Some(TableCellBounds {
        x: f64::from(u32::MAX) + 1.0,
        y: 0.0,
        width: 10.0,
        height: 10.0,
    });
    assert!(matches!(
        normalize_table_result(&result),
        Err(TableNormalizationError::InvalidBounds { .. })
    ));
}

#[test]
fn table_valid_result_normalizes() {
    let result = sample_table_result();
    let rows = normalize_table_result(&result).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].cells.len(), 1);
    let bounds = rows[0].cells[0].bounds.unwrap();
    assert_eq!(
        (bounds.x, bounds.y, bounds.width, bounds.height),
        (1, 2, 3, 4)
    );
}

// ---------------------------------------------------------------------------
// 5. CSV formula injection
// ---------------------------------------------------------------------------

#[test]
fn csv_formula_triggers_are_guarded() {
    for value in ["=cmd|'/C calc'!A0", "+1+2", "-2+3", "@SUM(A1)", "\t=evil"] {
        let csv = export_csv(&sample_run(value), &sample_fields());
        // The value column must be guarded with a leading quote.
        assert!(
            csv.contains(&format!("'{value}")),
            "expected guard for {value:?}, got: {csv}"
        );
    }
}

#[test]
fn csv_negative_number_is_guarded() {
    // Documented trade-off: a bare negative number is guarded too, because
    // "-2+3" is indistinguishable from a formula without parsing.
    let csv = export_csv(&sample_run("-5"), &sample_fields());
    assert!(csv.contains("'-5"));
}

#[test]
fn csv_normal_value_unchanged() {
    let csv = export_csv(&sample_run("normal value"), &sample_fields());
    assert!(csv.contains("normal value"));
    assert!(!csv.contains("'normal"));
}

// ---------------------------------------------------------------------------
// 6. Round-trip preserves geometry and provenance
// ---------------------------------------------------------------------------

#[test]
fn document_round_trip_preserves_geometry_and_provenance() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::Figure {
        asset: AssetRef {
            asset_id: "figure-1".to_owned(),
            media_type: "image/png".to_owned(),
            byte_size: Some(1024),
            sha256: Some("abc123".to_owned()),
        },
        caption: Some("A figure".to_owned()),
    };
    doc.pages[0].blocks.push(Block {
        block_id: "block-2".to_owned(),
        kind: BlockKind::Table {
            rows: vec![TableRow {
                cells: vec![TableCell {
                    row: 0,
                    column: 0,
                    row_span: 1,
                    col_span: 1,
                    spans: vec![Span::Text {
                        text: "cell".to_owned(),
                        style: SpanStyle::default(),
                        confidence: None,
                        acceptance: None,
                        bounds: None,
                        abstention_reason: None,
                    }],
                    bounds: Some(BoundingBox {
                        x: 5,
                        y: 6,
                        width: 7,
                        height: 8,
                    }),
                    origin: clearocr_core::ir::ContentOrigin::NativeParser {
                        provider: "p:1".to_owned(),
                    },
                }],
                header: false,
            }],
        },
        bounds: None,
        source_bounds: None,
        origin: clearocr_core::ir::ContentOrigin::NativeParser {
            provider: "p:1".to_owned(),
        },
        confidence: None,
        acceptance: None,
        raw_text: None,
        edited_text: None,
        spans: vec![],
    });
    doc.pages[0].reading_order.push("block-2".to_owned());

    let json = to_json(&doc).unwrap();
    let decoded = read_document_ir_json(&json).unwrap();

    assert_eq!(decoded, doc);
    // Geometry specifically.
    assert_eq!(
        decoded.pages[0].blocks[0].bounds,
        doc.pages[0].blocks[0].bounds
    );
    let table_block = &decoded.pages[0].blocks[1];
    if let BlockKind::Table { rows } = &table_block.kind {
        assert_eq!(
            rows[0].cells[0].bounds,
            Some(BoundingBox {
                x: 5,
                y: 6,
                width: 7,
                height: 8
            })
        );
    } else {
        panic!("expected table block");
    }
    // Provenance specifically.
    assert_eq!(decoded.provenance, doc.provenance);
}

#[test]
fn manifest_schema_is_stable() {
    let manifest: AssetPackageManifest = asset_package_manifest(&doc_with_figure("figure-1"));
    assert_eq!(manifest.schema_version, 1);
    assert_eq!(manifest.json_path, "document.json");
    assert_eq!(manifest.text_path, "document.txt");
}
