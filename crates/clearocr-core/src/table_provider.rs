//! Table structure provider contract.
//!
//! This module defines the contract for table structure extraction providers.
//! Providers extract table structure (rows, columns, cells, spans, headers)
//! from documents and normalize their output into the `ClearOCR` IR.
//!
//! Design principles (IR plan §7):
//! - Providers return output in an adapter DTO, normalized into IR by a
//!   tested mapper.
//! - Provider-specific objects (Python, tensors, sessions) never enter
//!   clearocr-core.
//! - The contract exposes provider ID/version, supported formats, capabilities,
//!   target/runtime, required models/assets, coordinate system, warnings,
//!   partial results, and typed errors.
//! - Providers can be absent; the document model compiles without them.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use utoipa::ToSchema;

use crate::ir::{TableCell, TableRow};

/// Schema version for the table provider contract.
pub const TABLE_PROVIDER_SCHEMA_VERSION: u32 = 1;

/// Target runtime for a table provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TableProviderRuntime {
    /// Native CPU execution.
    NativeCpu,
    /// WebAssembly execution (browser or native).
    Wasm,
    /// Native GPU execution.
    NativeGpu,
    /// External process (e.g. Python subprocess).
    ExternalProcess,
}

/// Capability of a table provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TableProviderCapability {
    /// Extracts table structure (rows, columns, cells).
    Structure,
    /// Detects header rows.
    Headers,
    /// Detects merged cells (row/column spans).
    MergedCells,
    /// Extracts cell geometry (bounding boxes).
    Geometry,
    /// Extracts cell text content.
    Text,
    /// Provides confidence scores for cells.
    Confidence,
}

/// Required model or asset for a table provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TableProviderAsset {
    /// Stable asset identifier.
    pub asset_id: String,
    /// Media type (e.g. `application/octet-stream` for models).
    pub media_type: String,
    /// Byte size, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub byte_size: Option<u64>,
    /// SHA-256 digest, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// License identifier (e.g. `Apache-2.0`, `MIT`).
    pub license: String,
}

/// Descriptor for a table structure provider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct TableProviderDescriptor {
    /// Schema version of this descriptor.
    pub schema_version: u32,
    /// Stable provider identifier (e.g. `pp-structure-v3`).
    pub provider_id: String,
    /// Provider version string.
    pub version: String,
    /// Supported input formats (e.g. `pdf`, `image/png`, `image/jpeg`).
    pub supported_formats: Vec<String>,
    /// Capabilities this provider offers.
    pub capabilities: Vec<TableProviderCapability>,
    /// Target runtime for this provider.
    pub runtime: TableProviderRuntime,
    /// Required models/assets, when any.
    #[serde(default)]
    pub required_assets: Vec<TableProviderAsset>,
    /// Coordinate system used by this provider (e.g. `raster`, `pdf_points`).
    pub coordinate_system: String,
    /// Whether this provider is available in the current build.
    pub available: bool,
    /// Optional description of limitations or notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// A table structure extraction result from a provider (adapter DTO).
///
/// This is the raw output from a provider before normalization into IR.
/// The mapper converts this into [`crate::ir::BlockKind::Table`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct TableExtractionResult {
    /// Schema version of this result.
    pub schema_version: u32,
    /// Provider identifier that produced this result.
    pub provider_id: String,
    /// Provider version.
    pub provider_version: String,
    /// Extracted rows.
    pub rows: Vec<TableRowDto>,
    /// Warnings from the provider (e.g. partial extraction, low confidence).
    #[serde(default)]
    pub warnings: Vec<String>,
    /// Whether the extraction was partial (e.g. timeout, resource limit).
    #[serde(default)]
    pub partial: bool,
}

/// A row in the table extraction DTO.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct TableRowDto {
    /// Cells in this row.
    pub cells: Vec<TableCellDto>,
    /// Whether this is a header row.
    #[serde(default)]
    pub header: bool,
}

/// A cell in the table extraction DTO.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct TableCellDto {
    /// Zero-based row index.
    pub row: u32,
    /// Zero-based column index.
    pub column: u32,
    /// Number of rows this cell spans (1 = no span).
    #[serde(default = "default_one")]
    pub row_span: u32,
    /// Number of columns this cell spans (1 = no span).
    #[serde(default = "default_one")]
    pub col_span: u32,
    /// Cell text content.
    #[serde(default)]
    pub text: String,
    /// Bounding box in the provider's coordinate system, when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<TableCellBounds>,
    /// Confidence score for this cell, when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f32>,
}

/// Bounding box for a table cell in the provider's coordinate system.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct TableCellBounds {
    /// X coordinate (left edge).
    pub x: f64,
    /// Y coordinate (top edge).
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

fn default_one() -> u32 {
    1
}

/// Errors that can occur while normalizing a table provider result.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum TableNormalizationError {
    /// The result declares an unsupported schema version.
    #[error("unsupported table result schema version {0}, expected {expected}", expected = TABLE_PROVIDER_SCHEMA_VERSION)]
    WrongSchemaVersion(u32),
    /// A cell declares a zero row or column span.
    #[error("cell at row {row}, column {column} declares invalid span {row_span}x{col_span}; spans must be at least 1")]
    InvalidSpan {
        /// Zero-based row index.
        row: u32,
        /// Zero-based column index.
        column: u32,
        /// Declared row span.
        row_span: u32,
        /// Declared column span.
        col_span: u32,
    },
    /// A cell bound is non-finite, negative, or exceeds the coordinate range.
    #[error(
        "cell at row {row}, column {column} declares invalid bounds ({x}, {y}, {width}, {height})"
    )]
    InvalidBounds {
        /// Zero-based row index.
        row: u32,
        /// Zero-based column index.
        column: u32,
        /// X coordinate.
        x: f64,
        /// Y coordinate.
        y: f64,
        /// Width.
        width: f64,
        /// Height.
        height: f64,
    },
}

/// Checks whether a bound coordinate is representable as a raster coordinate.
fn valid_coordinate(value: f64) -> bool {
    value.is_finite() && value >= 0.0 && value <= f64::from(u32::MAX)
}

/// Normalizes a [`TableExtractionResult`] into IR table rows.
///
/// Converts the provider DTO into [`TableRow`] and [`TableCell`] types,
/// mapping bounds and confidence into the IR representation. Malformed
/// input is rejected with typed errors instead of being silently coerced:
/// an unsupported schema version, a zero span, or a non-finite/negative/
/// out-of-range bound fails the whole result.
///
/// # Errors
///
/// Returns [`TableNormalizationError`] when the result declares an
/// unsupported schema version or any cell declares an invalid span or
/// bound.
pub fn normalize_table_result(
    result: &TableExtractionResult,
) -> Result<Vec<TableRow>, TableNormalizationError> {
    if result.schema_version != TABLE_PROVIDER_SCHEMA_VERSION {
        return Err(TableNormalizationError::WrongSchemaVersion(
            result.schema_version,
        ));
    }
    let mut rows = Vec::with_capacity(result.rows.len());
    for row in &result.rows {
        let mut cells = Vec::with_capacity(row.cells.len());
        for cell in &row.cells {
            if cell.row_span == 0 || cell.col_span == 0 {
                return Err(TableNormalizationError::InvalidSpan {
                    row: cell.row,
                    column: cell.column,
                    row_span: cell.row_span,
                    col_span: cell.col_span,
                });
            }
            if let Some(bounds) = cell.bounds {
                if !valid_coordinate(bounds.x)
                    || !valid_coordinate(bounds.y)
                    || !valid_coordinate(bounds.width)
                    || !valid_coordinate(bounds.height)
                {
                    return Err(TableNormalizationError::InvalidBounds {
                        row: cell.row,
                        column: cell.column,
                        x: bounds.x,
                        y: bounds.y,
                        width: bounds.width,
                        height: bounds.height,
                    });
                }
            }
            cells.push(TableCell {
                row: cell.row,
                column: cell.column,
                row_span: cell.row_span,
                col_span: cell.col_span,
                spans: if cell.text.is_empty() {
                    vec![]
                } else {
                    vec![crate::ir::Span::Text {
                        text: cell.text.clone(),
                        style: crate::ir::SpanStyle::default(),
                        confidence: cell.confidence,
                        acceptance: None,
                        bounds: None,
                        abstention_reason: None,
                    }]
                },
                bounds: cell.bounds.map(|b| crate::contract::BoundingBox {
                    x: b.x as u32,
                    y: b.y as u32,
                    width: b.width as u32,
                    height: b.height as u32,
                }),
                origin: crate::ir::ContentOrigin::NativeParser {
                    provider: format!("{}:{}", result.provider_id, result.provider_version),
                },
            });
        }
        rows.push(TableRow {
            cells,
            header: row.header,
        });
    }
    Ok(rows)
}

/// Checks whether a provider descriptor supports a given capability.
pub fn provider_supports(
    descriptor: &TableProviderDescriptor,
    capability: TableProviderCapability,
) -> bool {
    descriptor.available && descriptor.capabilities.contains(&capability)
}

/// Checks whether a provider descriptor supports a given format.
pub fn provider_supports_format(descriptor: &TableProviderDescriptor, format: &str) -> bool {
    descriptor.available && descriptor.supported_formats.iter().any(|f| f == format)
}
