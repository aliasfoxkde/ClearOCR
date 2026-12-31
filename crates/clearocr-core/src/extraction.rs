//! Extraction contract types (schema v3 companion).
//!
//! This module defines the extraction template/run schema, which is
//! separate from the OCR contract (ADR-0008 §7). Extraction templates
//! describe how to extract structured fields from documents; extraction
//! runs record the results of applying a template to a document.
//!
//! These types are schema-only in the first implementation; behavior
//! (template matching, field extraction, validation) is implemented in
//! P13-006.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Schema version for extraction contracts.
pub const EXTRACTION_SCHEMA_VERSION: u32 = 1;

/// A field definition within an extraction template.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct FieldDefinition {
    /// Stable identifier for this field within the template.
    pub field_id: String,
    /// Human-readable label for the field.
    pub label: String,
    /// Data type of the extracted value.
    #[serde(default)]
    pub data_type: FieldType,
    /// Whether this field is required.
    #[serde(default)]
    pub required: bool,
    /// Optional description or hint for extraction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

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
    /// Field definitions to extract.
    pub fields: Vec<FieldDefinition>,
}

/// A single extracted field value from a run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ExtractedValue {
    /// Identifier of the field this value belongs to.
    pub field_id: String,
    /// The extracted value as a string (type coercion happens at validation).
    pub value: String,
    /// Confidence score for this extraction, when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f32>,
    /// Optional reason the field was not extracted or is uncertain.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub abstention_reason: Option<String>,
}

/// The result of applying an extraction template to a document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ExtractionRun {
    /// Schema version of this run.
    pub schema_version: u32,
    /// Stable identifier for this run.
    pub run_id: String,
    /// Identifier of the template that was applied.
    pub template_id: String,
    /// Identifier of the document that was processed.
    pub document_id: String,
    /// Extracted values, one per field (or fewer if some fields were skipped).
    pub values: Vec<ExtractedValue>,
    /// Optional warnings or notes from the extraction process.
    #[serde(default)]
    pub warnings: Vec<String>,
}
