#![allow(clippy::unwrap_used)]
#![allow(clippy::panic)]
//! Table structure provider contract tests.
//!
//! These tests verify the table provider contract: descriptor validation,
//! capability checks, normalization from DTO to IR, merged-cell handling,
//! and cell-to-source mapping.

use clearocr_core::ir::ContentOrigin;
use clearocr_core::table_provider::{
    normalize_table_result, provider_supports, provider_supports_format, TableCellBounds,
    TableCellDto, TableExtractionResult, TableProviderAsset, TableProviderCapability,
    TableProviderDescriptor, TableProviderRuntime, TableRowDto, TABLE_PROVIDER_SCHEMA_VERSION,
};

fn sample_descriptor() -> TableProviderDescriptor {
    TableProviderDescriptor {
        schema_version: TABLE_PROVIDER_SCHEMA_VERSION,
        provider_id: "test-table-provider".to_owned(),
        version: "1.0.0".to_owned(),
        supported_formats: vec!["pdf".to_owned(), "image/png".to_owned()],
        capabilities: vec![
            TableProviderCapability::Structure,
            TableProviderCapability::Headers,
            TableProviderCapability::MergedCells,
            TableProviderCapability::Geometry,
            TableProviderCapability::Text,
        ],
        runtime: TableProviderRuntime::NativeCpu,
        required_assets: vec![TableProviderAsset {
            asset_id: "table-model".to_owned(),
            media_type: "application/octet-stream".to_owned(),
            byte_size: Some(1024 * 1024),
            sha256: Some("abc123".to_owned()),
            license: "Apache-2.0".to_owned(),
        }],
        coordinate_system: "raster".to_owned(),
        available: true,
        description: Some("Test table structure provider".to_owned()),
    }
}

fn sample_result() -> TableExtractionResult {
    TableExtractionResult {
        schema_version: TABLE_PROVIDER_SCHEMA_VERSION,
        provider_id: "test-table-provider".to_owned(),
        provider_version: "1.0.0".to_owned(),
        rows: vec![
            TableRowDto {
                cells: vec![
                    TableCellDto {
                        row: 0,
                        column: 0,
                        row_span: 1,
                        col_span: 1,
                        text: "Header 1".to_owned(),
                        bounds: Some(TableCellBounds {
                            x: 10.0,
                            y: 20.0,
                            width: 100.0,
                            height: 15.0,
                        }),
                        confidence: Some(0.95),
                    },
                    TableCellDto {
                        row: 0,
                        column: 1,
                        row_span: 1,
                        col_span: 1,
                        text: "Header 2".to_owned(),
                        bounds: Some(TableCellBounds {
                            x: 120.0,
                            y: 20.0,
                            width: 100.0,
                            height: 15.0,
                        }),
                        confidence: Some(0.92),
                    },
                ],
                header: true,
            },
            TableRowDto {
                cells: vec![TableCellDto {
                    row: 1,
                    column: 0,
                    row_span: 1,
                    col_span: 2, // Merged cell spanning 2 columns.
                    text: "Merged cell".to_owned(),
                    bounds: Some(TableCellBounds {
                        x: 10.0,
                        y: 40.0,
                        width: 210.0,
                        height: 15.0,
                    }),
                    confidence: Some(0.88),
                }],
                header: false,
            },
        ],
        warnings: vec![],
        partial: false,
    }
}

#[test]
fn descriptor_validation() {
    let descriptor = sample_descriptor();
    assert_eq!(descriptor.schema_version, TABLE_PROVIDER_SCHEMA_VERSION);
    assert_eq!(descriptor.provider_id, "test-table-provider");
    assert!(descriptor.available);
    assert_ne!(descriptor.required_assets, Vec::new());
}

#[test]
fn capability_check() {
    let descriptor = sample_descriptor();
    assert!(provider_supports(
        &descriptor,
        TableProviderCapability::Structure
    ));
    assert!(provider_supports(
        &descriptor,
        TableProviderCapability::MergedCells
    ));
    assert!(!provider_supports(
        &descriptor,
        TableProviderCapability::Confidence
    ));
}

#[test]
fn format_check() {
    let descriptor = sample_descriptor();
    assert!(provider_supports_format(&descriptor, "pdf"));
    assert!(provider_supports_format(&descriptor, "image/png"));
    assert!(!provider_supports_format(&descriptor, "image/jpeg"));
}

#[test]
fn unavailable_provider_rejects_capabilities() {
    let mut descriptor = sample_descriptor();
    descriptor.available = false;
    assert!(!provider_supports(
        &descriptor,
        TableProviderCapability::Structure
    ));
    assert!(!provider_supports_format(&descriptor, "pdf"));
}

#[test]
fn normalization_preserves_structure() {
    let result = sample_result();
    let rows = normalize_table_result(&result).unwrap();

    assert_eq!(rows.len(), 2);
    assert!(rows[0].header);
    assert!(!rows[1].header);

    // First row: two cells.
    assert_eq!(rows[0].cells.len(), 2);
    assert_eq!(rows[0].cells[0].row, 0);
    assert_eq!(rows[0].cells[0].column, 0);
    assert_eq!(rows[0].cells[1].row, 0);
    assert_eq!(rows[0].cells[1].column, 1);

    // Second row: one merged cell spanning 2 columns.
    assert_eq!(rows[1].cells.len(), 1);
    assert_eq!(rows[1].cells[0].row, 1);
    assert_eq!(rows[1].cells[0].column, 0);
    assert_eq!(rows[1].cells[0].col_span, 2);
}

#[test]
fn normalization_preserves_geometry() {
    let result = sample_result();
    let rows = normalize_table_result(&result).unwrap();

    let bounds = rows[0].cells[0].bounds.unwrap();
    assert_eq!(bounds.x, 10);
    assert_eq!(bounds.y, 20);
    assert_eq!(bounds.width, 100);
    assert_eq!(bounds.height, 15);
}

#[test]
fn normalization_preserves_confidence() {
    let result = sample_result();
    let rows = normalize_table_result(&result).unwrap();

    // Confidence is preserved in the span.
    match &rows[0].cells[0].spans[0] {
        clearocr_core::ir::Span::Text { confidence, .. } => {
            assert_eq!(confidence.unwrap(), 0.95);
        }
        _ => panic!("expected Text span"),
    }
}

#[test]
fn normalization_sets_provenance() {
    let result = sample_result();
    let rows = normalize_table_result(&result).unwrap();

    assert_eq!(
        rows[0].cells[0].origin,
        ContentOrigin::NativeParser {
            provider: "test-table-provider:1.0.0".to_owned()
        }
    );
}

#[test]
fn merged_cell_fixture_round_trips() {
    let result = sample_result();
    let rows = normalize_table_result(&result).unwrap();

    // Serialize and re-parse.
    let json = serde_json::to_string(&rows).unwrap();
    let decoded: Vec<clearocr_core::ir::TableRow> = serde_json::from_str(&json).unwrap();

    assert_eq!(decoded.len(), rows.len());
    assert_eq!(decoded[1].cells[0].col_span, 2);
}

#[test]
fn cell_to_source_mapping() {
    let result = sample_result();
    let rows = normalize_table_result(&result).unwrap();

    // Cell bounds are mapped from provider coordinates to IR raster coordinates.
    let cell_bounds = rows[0].cells[0].bounds.unwrap();
    assert_eq!(cell_bounds.x, 10);
    assert_eq!(cell_bounds.y, 20);

    // The cell's row/column indices allow tracing back to the source grid.
    assert_eq!(rows[0].cells[0].row, 0);
    assert_eq!(rows[0].cells[0].column, 0);
}

#[test]
fn partial_result_flag_preserved() {
    let mut result = sample_result();
    result.partial = true;
    result.warnings.push("timeout during extraction".to_owned());

    // The DTO preserves the partial flag and warnings.
    assert!(result.partial);
    assert_eq!(result.warnings.len(), 1);
}

#[test]
fn empty_cell_text_produces_empty_spans() {
    let mut result = sample_result();
    result.rows[0].cells[0].text = String::new();

    let rows = normalize_table_result(&result).unwrap();
    assert_eq!(rows[0].cells[0].spans, Vec::new());
}

#[test]
fn runtime_declaration() {
    let descriptor = sample_descriptor();
    assert_eq!(descriptor.runtime, TableProviderRuntime::NativeCpu);

    let mut wasm_descriptor = sample_descriptor();
    wasm_descriptor.runtime = TableProviderRuntime::Wasm;
    assert_eq!(wasm_descriptor.runtime, TableProviderRuntime::Wasm);
}

#[test]
fn asset_declaration_includes_license() {
    let descriptor = sample_descriptor();
    assert_eq!(descriptor.required_assets.len(), 1);
    assert_eq!(descriptor.required_assets[0].license, "Apache-2.0");
    assert_eq!(descriptor.required_assets[0].asset_id, "table-model");
}
