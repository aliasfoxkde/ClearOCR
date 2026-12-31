//! P13-007: structured data review and export.
//!
//! This module implements the review and export layer on top of an
//! [`ExtractionRun`](crate::extraction::ExtractionRun):
//!
//! - review mutations (accept / correct / reject) that never mutate the
//!   canonical run — every mutation returns a new run;
//! - a validation summary across all candidates;
//! - structured JSON and CSV exports that include field definitions, values,
//!   source references, validation outcomes and provenance (acceptance).
//!
//! All functions are deterministic and side-effect free. CSV is a derived,
//! lossy view: merged-cell and geometry information is preserved in the JSON
//! export, not here (IR plan §Tables).

use crate::extraction::{
    ExtractionRun, FieldCandidate, FieldDefinition, ReviewState, ValidationState,
};
use serde::Serialize;
use std::fmt::Write as _;

/// Summary of validation outcomes across all candidates in a run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ValidationSummary {
    /// Total number of validation results across all candidates.
    pub total: usize,
    /// Number of results in the `pass` state.
    pub passed: usize,
    /// Number of results in the `fail` state.
    pub failed: usize,
    /// Number of results in the `warning` state.
    pub warnings: usize,
    /// Number of results in the `unknown` state.
    pub unknown: usize,
    /// Field IDs that have at least one failed validation result.
    pub fields_with_failures: Vec<String>,
}

/// Summarizes validation outcomes across all candidates.
pub fn summarize_validation(run: &ExtractionRun) -> ValidationSummary {
    let mut summary = ValidationSummary {
        total: 0,
        passed: 0,
        failed: 0,
        warnings: 0,
        unknown: 0,
        fields_with_failures: Vec::new(),
    };
    for candidate in &run.candidates {
        for result in &candidate.validation {
            summary.total += 1;
            match result.state {
                ValidationState::Pass => summary.passed += 1,
                ValidationState::Fail => {
                    summary.failed += 1;
                    if !summary.fields_with_failures.contains(&candidate.field_id) {
                        summary
                            .fields_with_failures
                            .push(candidate.field_id.clone());
                    }
                }
                ValidationState::Warning => summary.warnings += 1,
                ValidationState::Unknown => summary.unknown += 1,
            }
        }
    }
    summary
}

/// Returns a new run with the candidate for `field_id` marked accepted.
///
/// The original run is never mutated. If no candidate matches `field_id`,
/// the run is returned unchanged.
pub fn accept_candidate(run: &ExtractionRun, field_id: &str) -> ExtractionRun {
    map_candidate(run, field_id, |candidate| {
        candidate.review_state = ReviewState::Accepted;
    })
}

/// Returns a new run with the candidate for `field_id` corrected to `value`.
///
/// The raw value is preserved; the corrected value replaces the normalized
/// value and the review state becomes [`ReviewState::Corrected`].
pub fn correct_candidate(run: &ExtractionRun, field_id: &str, value: &str) -> ExtractionRun {
    map_candidate(run, field_id, |candidate| {
        candidate.normalized_value = Some(value.to_owned());
        candidate.review_state = ReviewState::Corrected;
    })
}

/// Returns a new run with the candidate for `field_id` rejected.
pub fn reject_candidate(run: &ExtractionRun, field_id: &str) -> ExtractionRun {
    map_candidate(run, field_id, |candidate| {
        candidate.review_state = ReviewState::Rejected;
    })
}

fn map_candidate(
    run: &ExtractionRun,
    field_id: &str,
    mutate: impl FnOnce(&mut FieldCandidate),
) -> ExtractionRun {
    let mut updated = run.clone();
    for candidate in &mut updated.candidates {
        if candidate.field_id == field_id {
            mutate(candidate);
            break;
        }
    }
    updated
}

/// One field row in the structured JSON export.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct JsonExportField {
    /// Identifier of the field.
    pub field_id: String,
    /// Human-readable label from the template definition.
    pub label: String,
    /// Data type name (`text`, `number`, `date`, `boolean`, `list`).
    pub data_type: String,
    /// Whether the field is required.
    pub required: bool,
    /// The effective value (normalized when present, else raw).
    pub value: String,
    /// The raw extracted value, preserved for provenance.
    pub raw_value: String,
    /// Review state name (`unreviewed`, `accepted`, `corrected`, `rejected`).
    pub review_state: String,
    /// Extraction method name (`region_text`, `regex`, `label_value`, `table_cell`, `manual`).
    pub method: String,
    /// Source locator(s) describing where the value came from.
    pub source_locators: Vec<crate::extraction::SourceLocator>,
    /// Validation results from the field's validators.
    pub validation: Vec<crate::extraction::ValidationResult>,
    /// Optional confidence metadata.
    pub confidence: Option<f32>,
}

/// The structured JSON export document.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StructuredJsonExport {
    /// Schema identifier (`clearocr.extraction-export`).
    pub schema: String,
    /// Schema version.
    pub version: u32,
    /// Identifier of the extraction run.
    pub run_id: String,
    /// Identifier of the template that was applied.
    pub template_id: String,
    /// Version of the template, when known.
    pub template_version: Option<String>,
    /// Identifier of the document that was processed.
    pub document_id: String,
    /// Revision of the document, when known.
    pub document_revision: Option<String>,
    /// Per-field export rows.
    pub fields: Vec<JsonExportField>,
    /// Validation outcome summary across all candidates.
    pub validation_summary: ValidationSummary,
    /// Warnings from the extraction run.
    pub warnings: Vec<String>,
}

/// Schema identifier for the structured extraction export.
pub const EXTRACTION_EXPORT_SCHEMA: &str = "clearocr.extraction-export";
/// Version of the structured extraction export schema.
pub const EXTRACTION_EXPORT_VERSION: u32 = 1;

fn field_data_type_name(field: &FieldDefinition) -> &'static str {
    match field.data_type {
        crate::extraction::FieldType::Text => "text",
        crate::extraction::FieldType::Number => "number",
        crate::extraction::FieldType::Date => "date",
        crate::extraction::FieldType::Boolean => "boolean",
        crate::extraction::FieldType::List => "list",
    }
}

fn review_state_name(state: ReviewState) -> &'static str {
    match state {
        ReviewState::Unreviewed => "unreviewed",
        ReviewState::Accepted => "accepted",
        ReviewState::Corrected => "corrected",
        ReviewState::Rejected => "rejected",
    }
}

fn method_name(method: crate::extraction::ExtractionMethod) -> &'static str {
    match method {
        crate::extraction::ExtractionMethod::RegionText => "region_text",
        crate::extraction::ExtractionMethod::Regex => "regex",
        crate::extraction::ExtractionMethod::LabelValue => "label_value",
        crate::extraction::ExtractionMethod::TableCell => "table_cell",
        crate::extraction::ExtractionMethod::Manual => "manual",
    }
}

/// Exports the run as structured JSON including field definitions, values,
/// source references, validation outcomes and provenance (acceptance).
///
/// The JSON is deterministic for fixed input: field order follows the run's
/// candidate order, and no timestamps or environment-dependent values are
/// embedded.
pub fn export_structured_json(run: &ExtractionRun, fields: &[FieldDefinition]) -> String {
    let export = StructuredJsonExport {
        schema: EXTRACTION_EXPORT_SCHEMA.to_owned(),
        version: EXTRACTION_EXPORT_VERSION,
        run_id: run.run_id.clone(),
        template_id: run.template_id.clone(),
        template_version: run.template_version.clone(),
        document_id: run.document_id.clone(),
        document_revision: run.document_revision.clone(),
        fields: run
            .candidates
            .iter()
            .map(|candidate| {
                let definition = fields.iter().find(|f| f.field_id == candidate.field_id);
                JsonExportField {
                    field_id: candidate.field_id.clone(),
                    label: definition
                        .map_or_else(|| candidate.field_id.clone(), |f| f.label.clone()),
                    data_type: definition.map_or("text", field_data_type_name).to_owned(),
                    required: definition.is_some_and(|f| f.required),
                    value: candidate
                        .normalized_value
                        .clone()
                        .unwrap_or_else(|| candidate.raw_value.clone()),
                    raw_value: candidate.raw_value.clone(),
                    review_state: review_state_name(candidate.review_state).to_owned(),
                    method: method_name(candidate.method).to_owned(),
                    source_locators: candidate.source_locators.clone(),
                    validation: candidate.validation.clone(),
                    confidence: candidate.confidence,
                }
            })
            .collect(),
        validation_summary: summarize_validation(run),
        warnings: run.warnings.clone(),
    };
    serde_json::to_string_pretty(&export).unwrap_or_else(|_| String::from("{}"))
}

/// Escapes a value for CSV (RFC 4180): quotes when it contains a comma,
/// double quote, CR or LF; doubles embedded quotes.
fn csv_escape(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        let mut escaped = String::with_capacity(value.len() + 2);
        escaped.push('"');
        for ch in value.chars() {
            if ch == '"' {
                escaped.push('"');
            }
            escaped.push(ch);
        }
        escaped.push('"');
        escaped
    } else {
        value.to_owned()
    }
}

/// Prefixes spreadsheet formula triggers with a single quote.
///
/// A CSV value beginning with `=`, `+`, `-`, `@` or a tab can be
/// interpreted as a formula by spreadsheet applications (CSV injection).
/// A leading `'` forces text interpretation and is not displayed by
/// spreadsheet apps. Applied to document-derived values only; the
/// trade-off is that legitimate negative numbers become text.
fn guard_formula(value: &str) -> String {
    match value.chars().next() {
        Some('=' | '+' | '-' | '@' | '\t') => format!("'{value}"),
        _ => value.to_owned(),
    }
}

fn source_locator_text(locator: &crate::extraction::SourceLocator) -> String {
    // A cell reference is the most specific locator; it subsumes the block.
    if let Some(cell) = &locator.cell {
        return format!(
            "p{}:{}[{},{}]",
            locator.page, cell.table_block_id, cell.row, cell.column
        );
    }
    let mut text = format!("p{}", locator.page);
    if let Some(block_id) = &locator.block_id {
        let _ = write!(text, ":{block_id}");
    }
    text
}

/// Exports the run as CSV. One row per field with: `field_id`, `label`,
/// `value`, `review_state`, `method`, validation summary and source reference.
///
/// CSV is a derived, lossy view: merged-cell and geometry information is
/// preserved in the JSON export, not here.
pub fn export_csv(run: &ExtractionRun, fields: &[FieldDefinition]) -> String {
    let header = [
        "field_id",
        "label",
        "value",
        "review_state",
        "method",
        "validation",
        "source",
    ];
    let mut output = String::new();
    let _ = writeln!(output, "{}", header.map(csv_escape).join(","));
    for candidate in &run.candidates {
        let definition = fields.iter().find(|f| f.field_id == candidate.field_id);
        let validation = candidate
            .validation
            .iter()
            .map(|v| format!("{}:{}", v.validator_id, validation_state_name(v.state)))
            .collect::<Vec<_>>()
            .join(";");
        let source = candidate
            .source_locators
            .iter()
            .map(source_locator_text)
            .collect::<Vec<_>>()
            .join(";");
        let row = [
            candidate.field_id.clone(),
            definition.map_or_else(|| candidate.field_id.clone(), |f| f.label.clone()),
            guard_formula(
                candidate
                    .normalized_value
                    .as_deref()
                    .unwrap_or(candidate.raw_value.as_str()),
            ),
            review_state_name(candidate.review_state).to_owned(),
            method_name(candidate.method).to_owned(),
            validation,
            source,
        ];
        let escaped: Vec<String> = row.iter().map(|v| csv_escape(v)).collect();
        let _ = writeln!(output, "{}", escaped.join(","));
    }
    output
}

fn validation_state_name(state: ValidationState) -> &'static str {
    match state {
        ValidationState::Pass => "pass",
        ValidationState::Fail => "fail",
        ValidationState::Warning => "warning",
        ValidationState::Unknown => "unknown",
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::extraction::{
        ExtractionMethod, SourceLocator, TableCellRef, ValidationResult, ValidationState,
    };

    fn sample_run() -> ExtractionRun {
        ExtractionRun {
            schema_version: 1,
            run_id: "run-1".to_owned(),
            template_id: "invoice-template".to_owned(),
            template_version: None,
            document_id: "doc-1".to_owned(),
            document_revision: None,
            status: crate::extraction::RunStatus::Completed,
            candidates: vec![
                FieldCandidate {
                    field_id: "invoice_number".to_owned(),
                    raw_value: "INV-2026-0042".to_owned(),
                    normalized_value: None,
                    typed_value: None,
                    source_locators: vec![SourceLocator {
                        page: 0,
                        block_id: Some("value".to_owned()),
                        bounds: None,
                        cell: None,
                    }],
                    method: ExtractionMethod::LabelValue,
                    validation: vec![
                        ValidationResult {
                            validator_id: "non_empty".to_owned(),
                            state: ValidationState::Pass,
                            explanation: "value is non-empty".to_owned(),
                        },
                        ValidationResult {
                            validator_id: "pattern".to_owned(),
                            state: ValidationState::Pass,
                            explanation: "value matches pattern".to_owned(),
                        },
                    ],
                    review_state: ReviewState::Unreviewed,
                    confidence: None,
                },
                FieldCandidate {
                    field_id: "qty".to_owned(),
                    raw_value: "3".to_owned(),
                    normalized_value: None,
                    typed_value: None,
                    source_locators: vec![SourceLocator {
                        page: 0,
                        block_id: Some("table".to_owned()),
                        bounds: None,
                        cell: Some(TableCellRef {
                            table_block_id: "table".to_owned(),
                            row: 1,
                            column: 1,
                        }),
                    }],
                    method: ExtractionMethod::TableCell,
                    validation: vec![ValidationResult {
                        validator_id: "type_match".to_owned(),
                        state: ValidationState::Fail,
                        explanation: "value does not parse".to_owned(),
                    }],
                    review_state: ReviewState::Unreviewed,
                    confidence: None,
                },
            ],
            warnings: vec![],
        }
    }

    fn sample_fields() -> Vec<FieldDefinition> {
        vec![
            FieldDefinition {
                field_id: "invoice_number".to_owned(),
                label: "Invoice Number".to_owned(),
                data_type: crate::extraction::FieldType::Text,
                required: true,
                repeatable: false,
                description: None,
                strategy: None,
                normalization: vec![],
                validators: vec![],
            },
            FieldDefinition {
                field_id: "qty".to_owned(),
                label: "Quantity".to_owned(),
                data_type: crate::extraction::FieldType::Number,
                required: false,
                repeatable: false,
                description: None,
                strategy: None,
                normalization: vec![],
                validators: vec![],
            },
        ]
    }

    #[test]
    fn accept_marks_candidate_without_mutating_original() {
        let run = sample_run();
        let accepted = accept_candidate(&run, "invoice_number");
        assert_eq!(accepted.candidates[0].review_state, ReviewState::Accepted);
        assert_eq!(run.candidates[0].review_state, ReviewState::Unreviewed);
    }

    #[test]
    fn correct_preserves_raw_and_sets_corrected_state() {
        let run = sample_run();
        let corrected = correct_candidate(&run, "qty", "4");
        assert_eq!(
            corrected.candidates[1].normalized_value.as_deref(),
            Some("4")
        );
        assert_eq!(corrected.candidates[1].review_state, ReviewState::Corrected);
        assert_eq!(corrected.candidates[1].raw_value, "3");
        assert!(run.candidates[1].normalized_value.is_none());
    }

    #[test]
    fn reject_marks_candidate() {
        let run = sample_run();
        let rejected = reject_candidate(&run, "qty");
        assert_eq!(rejected.candidates[1].review_state, ReviewState::Rejected);
    }

    #[test]
    fn mutation_of_unknown_field_is_noop() {
        let run = sample_run();
        let accepted = accept_candidate(&run, "nonexistent");
        assert_eq!(accepted, run);
    }

    #[test]
    fn summarize_counts_states_and_lists_failing_fields() {
        let summary = summarize_validation(&sample_run());
        assert_eq!(summary.total, 3);
        assert_eq!(summary.passed, 2);
        assert_eq!(summary.failed, 1);
        assert_eq!(summary.fields_with_failures, vec!["qty".to_owned()]);
    }

    #[test]
    fn json_export_includes_definitions_values_sources_validation_provenance() {
        let json = export_structured_json(&sample_run(), &sample_fields());
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["schema"], EXTRACTION_EXPORT_SCHEMA);
        assert_eq!(value["run_id"], "run-1");
        assert_eq!(value["document_id"], "doc-1");
        assert_eq!(value["fields"].as_array().unwrap().len(), 2);
        let invoice = &value["fields"][0];
        assert_eq!(invoice["label"], "Invoice Number");
        assert_eq!(invoice["value"], "INV-2026-0042");
        assert_eq!(invoice["raw_value"], "INV-2026-0042");
        assert_eq!(invoice["source_locators"].as_array().unwrap().len(), 1);
        assert_eq!(invoice["validation"].as_array().unwrap().len(), 2);
        assert_eq!(value["validation_summary"]["failed"], 1);
    }

    #[test]
    fn csv_export_produces_rfc4180_rows_with_sources() {
        let csv = export_csv(&sample_run(), &sample_fields());
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(
            lines[0],
            "field_id,label,value,review_state,method,validation,source"
        );
        assert!(lines[1].contains("invoice_number"));
        assert!(lines[1].contains("INV-2026-0042"));
        assert!(lines[1].contains("p0:value"));
        assert!(lines[2].contains("qty"));
        assert!(lines[2].contains("p0:table[1,1]"));
    }

    #[test]
    fn csv_escapes_commas_quotes_and_newlines() {
        let mut run = sample_run();
        run.candidates = vec![FieldCandidate {
            field_id: "note".to_owned(),
            raw_value: "a \"quoted\", multi\nline value".to_owned(),
            normalized_value: None,
            typed_value: None,
            source_locators: vec![SourceLocator {
                page: 0,
                block_id: None,
                bounds: None,
                cell: None,
            }],
            method: ExtractionMethod::Manual,
            validation: vec![],
            review_state: ReviewState::Unreviewed,
            confidence: None,
        }];
        let fields = vec![FieldDefinition {
            field_id: "note".to_owned(),
            label: "Note".to_owned(),
            data_type: crate::extraction::FieldType::Text,
            required: false,
            repeatable: false,
            description: None,
            strategy: None,
            normalization: vec![],
            validators: vec![],
        }];
        let csv = export_csv(&run, &fields);
        assert!(csv.contains("\"a \"\"quoted\"\", multi\nline value\""));
    }
}
