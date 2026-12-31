//! Extraction contract types (schema v3 companion).
//!
//! This module defines the extraction template/run schema, which is
//! separate from the OCR contract (ADR-0008 §7). Extraction templates
//! describe how to extract structured fields from documents; extraction
//! runs record the results of applying a template to a document.
//!
//! Design principles (IR plan §3.1):
//! - Do not overload OCR region fields with business/document extraction
//!   concepts. The OCR/document IR describes what was read and where;
//!   extraction records describe a user's question/template and the
//!   candidate answer.
//! - Use stable field IDs that do not depend on display labels. Keep
//!   localized labels outside identity.
//! - A field can have multiple source locations. A repeated field can
//!   produce an ordered collection instead of silently concatenating values.
//! - The extraction result is a derived, versioned artifact linked to a
//!   document revision. Never mutate the canonical source document.
//!
//! Behavior (template matching, field extraction, validation) lives in
//! [`crate::extraction_engine`].

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::contract::BoundingBox;

/// Schema version for extraction contracts.
pub const EXTRACTION_SCHEMA_VERSION: u32 = 1;

/// Data type of an extracted field value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FieldType {
    /// Plain text.
    #[default]
    Text,
    /// A number (integer or float).
    Number,
    /// A date in ISO 8601 format.
    Date,
    /// A boolean value.
    Boolean,
    /// A list of values.
    List,
}

/// Where to look for a field's value in the document.
///
/// A region identifies a page and optionally narrows to a specific block
/// (by stable ID) or a geometric bounding box. When both are absent the
/// whole page is the search region.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct SourceRegion {
    /// Zero-based page index.
    pub page: u32,
    /// Optional stable block ID to restrict the search to one block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// Optional bounding box (raster coordinates) to restrict the search.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<BoundingBox>,
}

/// Where the value sits relative to its label (for label/value extraction).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ValuePlacement {
    /// The value is to the right of the label on the same line.
    #[default]
    Right,
    /// The value is below the label.
    Below,
    /// The value follows the label text on the same line.
    SameLine,
}

/// How a field's value is extracted from the document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ExtractionStrategy {
    /// Extract text from a source region.
    RegionText {
        /// The region to search.
        region: SourceRegion,
    },
    /// Apply a regular expression to region (or whole-document) text.
    Regex {
        /// The regex pattern. Capture group 0 is the whole match.
        pattern: String,
        /// Optional region to restrict the search; whole document when absent.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        region: Option<SourceRegion>,
        /// Optional capture group index (default 0 = whole match).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        group: Option<u32>,
    },
    /// Find a label and extract the value near it by geometry.
    LabelValue {
        /// The label text to locate (case-insensitive substring match).
        label: String,
        /// Where the value sits relative to the label.
        placement: ValuePlacement,
        /// Optional region to restrict the search.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        region: Option<SourceRegion>,
    },
    /// Reference a specific table cell by block ID and grid position.
    TableCell {
        /// Stable ID of the table block.
        table_block_id: String,
        /// Zero-based row index.
        row: u32,
        /// Zero-based column index.
        column: u32,
    },
}

/// A normalization step applied to a raw extracted value.
///
/// Steps are applied in order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Normalization {
    /// No normalization (identity).
    #[default]
    None,
    /// Trim leading/trailing whitespace.
    Trim,
    /// Collapse internal whitespace runs to a single space.
    CollapseWhitespace,
    /// Lowercase the value.
    Lowercase,
    /// Uppercase the value.
    Uppercase,
}

/// A validation rule applied to an extracted candidate value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ValidationRule {
    /// The value must be non-empty after normalization.
    NonEmpty,
    /// The value must match a regex pattern.
    Pattern {
        /// The regex pattern the value must match.
        pattern: String,
    },
    /// The value must parse as the field's declared data type.
    TypeMatch,
    /// A numeric value must lie within an inclusive range.
    Range {
        /// Optional inclusive minimum.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<f64>,
        /// Optional inclusive maximum.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<f64>,
    },
    /// The value must be a valid ISO 8601 date (YYYY-MM-DD).
    ValidDate,
    /// A named custom validator (resolved by the adapter layer).
    Custom {
        /// Stable validator identifier.
        validator_id: String,
    },
}

/// A field definition within an extraction template.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct FieldDefinition {
    /// Stable identifier for this field within the template.
    ///
    /// Field identity does not depend on the display label.
    pub field_id: String,
    /// Human-readable label for the field (localized; not identity).
    pub label: String,
    /// Data type of the extracted value.
    #[serde(default)]
    pub data_type: FieldType,
    /// Whether this field is required.
    #[serde(default)]
    pub required: bool,
    /// Whether this field may repeat, producing an ordered collection.
    #[serde(default)]
    pub repeatable: bool,
    /// Optional description or hint for extraction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// How the value is extracted. `None` means manual entry only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strategy: Option<ExtractionStrategy>,
    /// Normalization steps applied to the raw value, in order.
    #[serde(default)]
    pub normalization: Vec<Normalization>,
    /// Validation rules applied to the candidate value.
    #[serde(default)]
    pub validators: Vec<ValidationRule>,
}

/// Global validation policy for an extraction template.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ValidationPolicy {
    /// Record validation results but never block the run.
    #[default]
    Permissive,
    /// Require every required field to pass its validators.
    Strict,
}

/// An extraction template describing how to extract fields from documents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ExtractionTemplate {
    /// Schema version of this template.
    pub schema_version: u32,
    /// Stable identifier for this template.
    pub template_id: String,
    /// Human-readable name for the template.
    pub name: String,
    /// Optional description of the template's purpose.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional target document type this template applies to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_document_type: Option<String>,
    /// Field definitions to extract.
    pub fields: Vec<FieldDefinition>,
    /// Global validation policy.
    #[serde(default)]
    pub validation_policy: ValidationPolicy,
}

/// A reference to a specific table cell in the source document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TableCellRef {
    /// Stable ID of the table block containing the cell.
    pub table_block_id: String,
    /// Zero-based row index.
    pub row: u32,
    /// Zero-based column index.
    pub column: u32,
}

/// A locator describing where an extracted value came from.
///
/// Every candidate value carries at least one source locator so the value
/// can be traced back to the document (acceptance requirement).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct SourceLocator {
    /// Zero-based page index.
    pub page: u32,
    /// Optional stable block ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// Optional bounding box (raster coordinates).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<BoundingBox>,
    /// Optional table cell reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cell: Option<TableCellRef>,
}

/// The extraction method that produced a candidate value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExtractionMethod {
    /// Text extracted from a source region.
    #[default]
    RegionText,
    /// Value captured by a regular expression.
    Regex,
    /// Value located by label/value geometry.
    LabelValue,
    /// Value read from a specific table cell.
    TableCell,
    /// Value provided or corrected manually by the user.
    Manual,
}

/// A typed value parsed from a raw string.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(untagged)]
pub enum TypedValue {
    /// Plain text.
    Text(String),
    /// A number.
    Number(f64),
    /// A date (ISO 8601 string).
    Date(String),
    /// A boolean.
    Boolean(bool),
    /// An ordered list of values.
    List(Vec<String>),
}

/// The review/correction state of a candidate value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReviewState {
    /// Not yet reviewed by a user.
    #[default]
    Unreviewed,
    /// The user accepted the value as-is.
    Accepted,
    /// The user corrected the value.
    Corrected,
    /// The user rejected the value.
    Rejected,
}

/// The pass/fail state of a single validation rule.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ValidationState {
    /// The value passed the rule.
    Pass,
    /// The value failed the rule.
    Fail,
    /// The value triggered a warning (non-blocking).
    Warning,
    /// The rule could not be evaluated (e.g. unknown custom validator).
    #[default]
    Unknown,
}

/// The result of applying one validation rule to a candidate value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ValidationResult {
    /// Stable identifier/version of the validator that produced this result.
    pub validator_id: String,
    /// The pass/fail/warning/unknown state.
    pub state: ValidationState,
    /// A safe, user-facing explanation of the result.
    pub explanation: String,
}

/// A single extracted field candidate from a run.
///
/// Every candidate carries its source locator(s), extraction method,
/// validation results and review state (acceptance requirement).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct FieldCandidate {
    /// Identifier of the field this candidate belongs to.
    pub field_id: String,
    /// The raw extracted value (before normalization).
    pub raw_value: String,
    /// The normalized value, when normalization was applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normalized_value: Option<String>,
    /// The typed value, when parsing to the field's data type succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typed_value: Option<TypedValue>,
    /// Source locator(s) describing where the value came from.
    #[serde(default)]
    pub source_locators: Vec<SourceLocator>,
    /// The extraction method that produced this value.
    pub method: ExtractionMethod,
    /// Validation results from the field's validators.
    #[serde(default)]
    pub validation: Vec<ValidationResult>,
    /// The review/correction state.
    #[serde(default)]
    pub review_state: ReviewState,
    /// Optional confidence metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f32>,
}

/// The start/end status of an extraction run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    /// The run has not completed.
    #[default]
    Pending,
    /// The run completed (possibly with warnings or failed fields).
    Completed,
    /// The run failed.
    Failed,
}

/// The result of applying an extraction template to a document.
///
/// An extraction run is a derived, versioned artifact linked to a document
/// revision. It never mutates the canonical source document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ExtractionRun {
    /// Schema version of this run.
    pub schema_version: u32,
    /// Stable identifier for this run.
    pub run_id: String,
    /// Identifier of the template that was applied.
    pub template_id: String,
    /// Version of the template that was applied, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_version: Option<String>,
    /// Identifier of the document that was processed.
    pub document_id: String,
    /// Revision of the document that was processed, when known.
    ///
    /// Changing the document, OCR corrections or the template makes the
    /// run stale; staleness is explicit via this revision link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_revision: Option<String>,
    /// The run's start/end status.
    #[serde(default)]
    pub status: RunStatus,
    /// Per-field candidate values.
    #[serde(default)]
    pub candidates: Vec<FieldCandidate>,
    /// Optional warnings or notes from the extraction process.
    #[serde(default)]
    pub warnings: Vec<String>,
}
