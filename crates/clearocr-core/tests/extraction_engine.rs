#![allow(clippy::unwrap_used)]
//! Extraction engine tests for P13-006.
//!
//! Verifies that every extracted value carries a source locator,
//! extraction method, validation state and correction state, and that
//! each extraction strategy (region text, regex, label/value geometry,
//! table cell) behaves deterministically.

use clearocr_core::contract::{BoundingBox, PageSource, Provenance};
use clearocr_core::extraction::{
    ExtractionMethod, ExtractionStrategy, ExtractionTemplate, FieldDefinition, FieldType,
    Normalization, ReviewState, ValidationPolicy, ValidationRule, ValidationState, ValuePlacement,
};
use clearocr_core::extraction_engine::{extract_field, run_template, ExtractionError};
use clearocr_core::ir::{
    Block, BlockKind, Document, DocumentMetadata, Page, Span, SpanStyle, TableRow,
    IR_SCHEMA_VERSION,
};

fn text_block(id: &str, text: &str, bounds: Option<BoundingBox>) -> Block {
    Block {
        block_id: id.to_owned(),
        kind: BlockKind::Text {
            style: SpanStyle::default(),
        },
        bounds,
        source_bounds: None,
        origin: clearocr_core::ir::ContentOrigin::Ocr,
        confidence: None,
        acceptance: None,
        raw_text: Some(text.to_owned()),
        edited_text: None,
        spans: vec![Span::Text {
            text: text.to_owned(),
            style: SpanStyle::default(),
            confidence: None,
            acceptance: None,
            bounds: None,
            abstention_reason: None,
        }],
    }
}

fn table_block(id: &str, rows: Vec<Vec<&str>>) -> Block {
    Block {
        block_id: id.to_owned(),
        kind: BlockKind::Table {
            rows: rows
                .into_iter()
                .enumerate()
                .map(|(row_idx, cells)| TableRow {
                    cells: cells
                        .into_iter()
                        .enumerate()
                        .map(|(col_idx, text)| clearocr_core::ir::TableCell {
                            row: row_idx as u32,
                            column: col_idx as u32,
                            row_span: 1,
                            col_span: 1,
                            spans: vec![Span::Text {
                                text: text.to_owned(),
                                style: SpanStyle::default(),
                                confidence: None,
                                acceptance: None,
                                bounds: None,
                                abstention_reason: None,
                            }],
                            bounds: None,
                            origin: clearocr_core::ir::ContentOrigin::Ocr,
                        })
                        .collect(),
                    header: row_idx == 0,
                })
                .collect(),
        },
        bounds: None,
        source_bounds: None,
        origin: clearocr_core::ir::ContentOrigin::Ocr,
        confidence: None,
        acceptance: None,
        raw_text: None,
        edited_text: None,
        spans: vec![],
    }
}

fn sample_document() -> Document {
    Document {
        schema_version: IR_SCHEMA_VERSION,
        document_id: "test-doc".to_owned(),
        metadata: DocumentMetadata::default(),
        source: None,
        pages: vec![Page {
            id: "page-1".to_owned(),
            index: 0,
            width: 640,
            height: 480,
            source: PageSource::raster(640, 480),
            reading_order: vec!["label".to_owned(), "value".to_owned(), "table".to_owned()],
            diagnostics: None,
            routing: None,
            blocks: vec![
                text_block(
                    "label",
                    "Invoice Number:",
                    Some(BoundingBox {
                        x: 10,
                        y: 20,
                        width: 120,
                        height: 15,
                    }),
                ),
                text_block(
                    "value",
                    "INV-2026-0042",
                    Some(BoundingBox {
                        x: 140,
                        y: 20,
                        width: 110,
                        height: 15,
                    }),
                ),
                table_block("table", vec![vec!["Item", "Qty"], vec!["Widget", "3"]]),
            ],
        }],
        provenance: Provenance::default(),
        warnings: vec![],
    }
}

fn field(field_id: &str, strategy: Option<ExtractionStrategy>) -> FieldDefinition {
    FieldDefinition {
        field_id: field_id.to_owned(),
        label: field_id.to_owned(),
        data_type: FieldType::Text,
        required: false,
        repeatable: false,
        description: None,
        strategy,
        normalization: vec![],
        validators: vec![],
    }
}

#[test]
fn region_text_extracts_block_text_with_locator() {
    let doc = sample_document();
    let f = field(
        "title",
        Some(ExtractionStrategy::RegionText {
            region: clearocr_core::extraction::SourceRegion {
                page: 0,
                block_id: Some("value".to_owned()),
                bounds: None,
            },
        }),
    );
    let candidate = extract_field(&doc, &f).unwrap();
    assert_eq!(candidate.raw_value, "INV-2026-0042");
    assert_eq!(candidate.method, ExtractionMethod::RegionText);
    assert_eq!(candidate.review_state, ReviewState::Unreviewed);
    assert_eq!(candidate.source_locators.len(), 1);
    assert_eq!(
        candidate.source_locators[0].block_id.as_deref(),
        Some("value")
    );
    assert_eq!(candidate.source_locators[0].page, 0);
}

#[test]
fn region_text_missing_page_is_typed_error() {
    let doc = sample_document();
    let f = field(
        "x",
        Some(ExtractionStrategy::RegionText {
            region: clearocr_core::extraction::SourceRegion {
                page: 7,
                block_id: None,
                bounds: None,
            },
        }),
    );
    let err = extract_field(&doc, &f).unwrap_err();
    assert!(matches!(err, ExtractionError::PageNotFound { page: 7, .. }));
}

#[test]
fn regex_extracts_capture_group_with_locator() {
    let doc = sample_document();
    let f = field(
        "invoice",
        Some(ExtractionStrategy::Regex {
            pattern: r"Invoice Number:\s*(INV-\d{4}-\d{4})".to_owned(),
            region: None,
            group: Some(1),
        }),
    );
    let candidate = extract_field(&doc, &f).unwrap();
    assert_eq!(candidate.raw_value, "INV-2026-0042");
    assert_eq!(candidate.method, ExtractionMethod::Regex);
    assert!(
        !candidate.source_locators.is_empty(),
        "expected at least one locator"
    );
}

#[test]
fn regex_invalid_pattern_is_typed_error() {
    let doc = sample_document();
    let f = field(
        "x",
        Some(ExtractionStrategy::Regex {
            pattern: r"([unclosed".to_owned(),
            region: None,
            group: None,
        }),
    );
    let err = extract_field(&doc, &f).unwrap_err();
    assert!(matches!(err, ExtractionError::InvalidRegex { .. }));
}

#[test]
fn regex_missing_group_is_typed_error() {
    let doc = sample_document();
    let f = field(
        "x",
        Some(ExtractionStrategy::Regex {
            pattern: r"Invoice".to_owned(),
            region: None,
            group: Some(3),
        }),
    );
    let err = extract_field(&doc, &f).unwrap_err();
    assert!(matches!(
        err,
        ExtractionError::MissingCaptureGroup { group: 3 }
    ));
}

#[test]
fn label_value_right_placement_uses_geometry() {
    let doc = sample_document();
    let f = field(
        "invoice_number",
        Some(ExtractionStrategy::LabelValue {
            label: "Invoice Number:".to_owned(),
            placement: ValuePlacement::Right,
            region: None,
        }),
    );
    let candidate = extract_field(&doc, &f).unwrap();
    assert_eq!(candidate.raw_value, "INV-2026-0042");
    assert_eq!(candidate.method, ExtractionMethod::LabelValue);
    assert_eq!(
        candidate.source_locators[0].block_id.as_deref(),
        Some("value")
    );
}

#[test]
fn label_value_same_line_extracts_trailing_text() {
    let doc = sample_document();
    let f = field(
        "inline",
        Some(ExtractionStrategy::LabelValue {
            label: "Invoice Number:".to_owned(),
            placement: ValuePlacement::SameLine,
            region: None,
        }),
    );
    let candidate = extract_field(&doc, &f).unwrap();
    // The label block contains only the label; trailing text is empty.
    assert_eq!(candidate.raw_value, "");
    assert_eq!(candidate.method, ExtractionMethod::LabelValue);
}

#[test]
fn label_value_missing_label_is_typed_error() {
    let doc = sample_document();
    let f = field(
        "x",
        Some(ExtractionStrategy::LabelValue {
            label: "Nonexistent:".to_owned(),
            placement: ValuePlacement::Right,
            region: None,
        }),
    );
    let err = extract_field(&doc, &f).unwrap_err();
    assert!(matches!(err, ExtractionError::LabelNotFound { .. }));
}

#[test]
fn table_cell_extracts_cell_with_locator() {
    let doc = sample_document();
    let f = field(
        "qty",
        Some(ExtractionStrategy::TableCell {
            table_block_id: "table".to_owned(),
            row: 1,
            column: 1,
        }),
    );
    let candidate = extract_field(&doc, &f).unwrap();
    assert_eq!(candidate.raw_value, "3");
    assert_eq!(candidate.method, ExtractionMethod::TableCell);
    let cell = candidate.source_locators[0].cell.as_ref().unwrap();
    assert_eq!(cell.table_block_id, "table");
    assert_eq!(cell.row, 1);
    assert_eq!(cell.column, 1);
}

#[test]
fn table_cell_out_of_range_is_typed_error() {
    let doc = sample_document();
    let f = field(
        "x",
        Some(ExtractionStrategy::TableCell {
            table_block_id: "table".to_owned(),
            row: 9,
            column: 0,
        }),
    );
    let err = extract_field(&doc, &f).unwrap_err();
    assert!(matches!(err, ExtractionError::TableCellOutOfRange { .. }));
}

#[test]
fn table_cell_missing_block_is_typed_error() {
    let doc = sample_document();
    let f = field(
        "x",
        Some(ExtractionStrategy::TableCell {
            table_block_id: "nope".to_owned(),
            row: 0,
            column: 0,
        }),
    );
    let err = extract_field(&doc, &f).unwrap_err();
    assert!(matches!(err, ExtractionError::TableBlockNotFound { .. }));
}

#[test]
fn no_strategy_produces_manual_candidate_with_locator() {
    let doc = sample_document();
    let f = field("manual", None);
    let candidate = extract_field(&doc, &f).unwrap();
    assert_eq!(candidate.raw_value, "");
    assert_eq!(candidate.method, ExtractionMethod::Manual);
    assert_eq!(candidate.review_state, ReviewState::Unreviewed);
    assert_eq!(candidate.source_locators.len(), 1);
    assert_eq!(candidate.source_locators[0].page, 0);
}

#[test]
fn normalization_applies_in_order() {
    // A block whose text differs from its normalized form.
    let mut doc = sample_document();
    doc.pages[0].blocks[1].spans[0] = Span::Text {
        text: "  inv-2026-0042  ".to_owned(),
        style: SpanStyle::default(),
        confidence: None,
        acceptance: None,
        bounds: None,
        abstention_reason: None,
    };
    let mut f = field(
        "title",
        Some(ExtractionStrategy::RegionText {
            region: clearocr_core::extraction::SourceRegion {
                page: 0,
                block_id: Some("value".to_owned()),
                bounds: None,
            },
        }),
    );
    f.normalization = vec![Normalization::Trim, Normalization::Uppercase];
    let candidate = extract_field(&doc, &f).unwrap();
    assert_eq!(candidate.raw_value, "  inv-2026-0042  ");
    assert_eq!(candidate.normalized_value.as_deref(), Some("INV-2026-0042"));
}

#[test]
fn validators_produce_results() {
    let doc = sample_document();
    let mut f = field(
        "invoice",
        Some(ExtractionStrategy::Regex {
            pattern: r"Invoice Number:\s*(INV-\d{4}-\d{4})".to_owned(),
            region: None,
            group: Some(1),
        }),
    );
    f.validators = vec![
        ValidationRule::NonEmpty,
        ValidationRule::Pattern {
            pattern: r"^INV-\d{4}-\d{4}$".to_owned(),
        },
        ValidationRule::TypeMatch,
    ];
    let candidate = extract_field(&doc, &f).unwrap();
    assert_eq!(candidate.validation.len(), 3);
    assert_eq!(candidate.validation[0].state, ValidationState::Pass);
    assert_eq!(candidate.validation[1].state, ValidationState::Pass);
    // TypeMatch on Text type always parses.
    assert_eq!(candidate.validation[2].state, ValidationState::Pass);
}

#[test]
fn failing_validator_reports_fail_state() {
    let doc = sample_document();
    let mut f = field(
        "invoice",
        Some(ExtractionStrategy::Regex {
            pattern: r"Invoice Number:\s*(INV-\d{4}-\d{4})".to_owned(),
            region: None,
            group: Some(1),
        }),
    );
    f.validators = vec![ValidationRule::Pattern {
        pattern: r"^\d+$".to_owned(),
    }];
    let candidate = extract_field(&doc, &f).unwrap();
    assert_eq!(candidate.validation[0].state, ValidationState::Fail);
}

#[test]
fn run_template_produces_run_with_candidates() {
    let doc = sample_document();
    let template = ExtractionTemplate {
        schema_version: clearocr_core::extraction::EXTRACTION_SCHEMA_VERSION,
        template_id: "invoice-template".to_owned(),
        name: "Invoice".to_owned(),
        description: None,
        target_document_type: None,
        fields: vec![
            field(
                "invoice_number",
                Some(ExtractionStrategy::LabelValue {
                    label: "Invoice Number:".to_owned(),
                    placement: ValuePlacement::Right,
                    region: None,
                }),
            ),
            field(
                "qty",
                Some(ExtractionStrategy::TableCell {
                    table_block_id: "table".to_owned(),
                    row: 1,
                    column: 1,
                }),
            ),
        ],
        validation_policy: ValidationPolicy::Permissive,
    };
    let run = run_template(&doc, &template, "run-1").unwrap();
    assert_eq!(run.run_id, "run-1");
    assert_eq!(run.template_id, "invoice-template");
    assert_eq!(run.document_id, "test-doc");
    assert_eq!(run.candidates.len(), 2);
    assert_eq!(run.candidates[0].field_id, "invoice_number");
    assert_eq!(run.candidates[0].raw_value, "INV-2026-0042");
    assert_eq!(run.candidates[1].field_id, "qty");
    assert_eq!(run.candidates[1].raw_value, "3");
    // Every candidate carries method, validation state and review state.
    for c in &run.candidates {
        assert!(
            !c.source_locators.is_empty(),
            "expected at least one locator"
        );
        assert_eq!(c.review_state, ReviewState::Unreviewed);
    }
}

#[test]
fn run_template_warns_on_empty_required_field() {
    let doc = sample_document();
    let mut required = field(
        "missing",
        Some(ExtractionStrategy::RegionText {
            region: clearocr_core::extraction::SourceRegion {
                page: 0,
                block_id: Some("nonexistent".to_owned()),
                bounds: None,
            },
        }),
    );
    required.required = true;
    let template = ExtractionTemplate {
        schema_version: clearocr_core::extraction::EXTRACTION_SCHEMA_VERSION,
        template_id: "t".to_owned(),
        name: "T".to_owned(),
        description: None,
        target_document_type: None,
        fields: vec![required],
        validation_policy: ValidationPolicy::Permissive,
    };
    let run = run_template(&doc, &template, "run-2").unwrap();
    assert_eq!(run.warnings.len(), 1);
    assert!(run.warnings[0].contains("missing"));
}
