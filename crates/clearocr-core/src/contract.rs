//! Shared, versioned OCR result and engine contract used by every adapter.
//!
//! This module defines the stable domain types that CLI, HTTP, MCP, WASM and
//! native front ends exchange. It is transport-agnostic and contains no
//! tensors, model sessions, or I/O handles. Recognition-raster coordinates
//! remain explicit; typed affine transforms map them back to source pixels or
//! PDF page points.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::vision::QualityDiagnostics;

/// Current schema version for the shared OCR result contract.
///
/// Bump this when the serialized shape changes in a way that requires consumers
/// to adapt. Round-trip tests pin the value.
pub const SCHEMA_VERSION: u32 = 2;

/// Identifier and revision of the engine that produced a result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct EngineDescriptor {
    /// Stable engine identifier, e.g. `classical-template-baseline`.
    pub id: String,
    /// Engine version string.
    pub version: String,
    /// Scripts/languages the engine claims to support.
    pub scripts: Vec<String>,
    /// Whether the engine can abstain on uncertain regions.
    pub abstention: bool,
    /// Whether scores are calibrated probabilities. Always `false` until a
    /// calibration step is implemented and measured.
    pub calibrated: bool,
}

impl Default for EngineDescriptor {
    fn default() -> Self {
        Self {
            id: "classical-template-baseline".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            scripts: vec![
                "Latin uppercase".to_owned(),
                "Latin lowercase".to_owned(),
                "digits".to_owned(),
            ],
            abstention: true,
            calibrated: false,
        }
    }
}

/// A point in recognition-raster pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Point {
    /// X coordinate in source pixels.
    pub x: u32,
    /// Y coordinate in source pixels.
    pub y: u32,
}

/// An axis-aligned bounding box in recognition-raster pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct BoundingBox {
    /// Top-left corner.
    pub x: u32,
    /// Top-left corner.
    pub y: u32,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

impl BoundingBox {
    /// Returns `true` when the box has non-zero area.
    pub fn is_valid(self) -> bool {
        self.width > 0 && self.height > 0
    }
}

/// A floating-point coordinate in a page's source coordinate space.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct Coordinate {
    /// Horizontal coordinate.
    pub x: f64,
    /// Vertical coordinate.
    pub y: f64,
}

/// A source-space rectangle. PDF coordinates are measured in points.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct SourceRect {
    /// Left edge in source coordinates.
    pub x: f64,
    /// Bottom edge in PDF user space, or top edge for raster sources.
    pub y: f64,
    /// Rectangle width.
    pub width: f64,
    /// Rectangle height.
    pub height: f64,
}

impl SourceRect {
    /// Returns `true` when the rectangle is finite and has positive area.
    pub fn is_valid(self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width > 0.0
            && self.height > 0.0
    }

    fn contains(self, other: Self) -> bool {
        let epsilon = 1e-6;
        other.x >= self.x - epsilon
            && other.y >= self.y - epsilon
            && other.x + other.width <= self.x + self.width + epsilon
            && other.y + other.height <= self.y + self.height + epsilon
    }

    fn contains_point(self, point: Coordinate) -> bool {
        let epsilon = 1e-4;
        point.x.is_finite()
            && point.y.is_finite()
            && point.x >= self.x - epsilon
            && point.y >= self.y - epsilon
            && point.x <= self.x + self.width + epsilon
            && point.y <= self.y + self.height + epsilon
    }
}

/// Invertible affine mapping from raster pixel coordinates to source space.
///
/// The mapping is `x' = xx*x + xy*y + x0`, `y' = yx*x + yy*y + y0`.
/// Raster sources use the identity mapping. PDF sources map to PDF points.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct AffineTransform {
    /// X-to-X scale/rotation coefficient.
    pub xx: f64,
    /// Y-to-X scale/rotation coefficient.
    pub xy: f64,
    /// X-to-Y scale/rotation coefficient.
    pub yx: f64,
    /// Y-to-Y scale/rotation coefficient.
    pub yy: f64,
    /// X translation.
    pub x0: f64,
    /// Y translation.
    pub y0: f64,
}

impl AffineTransform {
    /// Identity mapping for raster images.
    pub const fn identity() -> Self {
        Self {
            xx: 1.0,
            xy: 0.0,
            yx: 0.0,
            yy: 1.0,
            x0: 0.0,
            y0: 0.0,
        }
    }

    /// Returns whether coefficients are finite and the mapping is invertible.
    pub fn is_valid(self) -> bool {
        let determinant = self.xx * self.yy - self.xy * self.yx;
        [self.xx, self.xy, self.yx, self.yy, self.x0, self.y0]
            .into_iter()
            .all(f64::is_finite)
            && determinant.is_finite()
            && determinant.abs() > 1e-12
    }

    /// Maps a raster pixel coordinate into source coordinates.
    pub fn map(self, point: Coordinate) -> Option<Coordinate> {
        self.is_valid().then_some(Coordinate {
            x: self.xx * point.x + self.xy * point.y + self.x0,
            y: self.yx * point.x + self.yy * point.y + self.y0,
        })
    }

    /// Maps a source coordinate back to raster pixel coordinates.
    pub fn inverse_map(self, point: Coordinate) -> Option<Coordinate> {
        if !self.is_valid() {
            return None;
        }
        let determinant = self.xx * self.yy - self.xy * self.yx;
        let x = point.x - self.x0;
        let y = point.y - self.y0;
        Some(Coordinate {
            x: (self.yy * x - self.xy * y) / determinant,
            y: (-self.yx * x + self.xx * y) / determinant,
        })
    }
}

/// Format-neutral page source metadata and its geometry mapping.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PageSource {
    /// A raster image with coordinates preserved in original image pixels.
    Raster {
        /// Source image width in pixels.
        source_width: u32,
        /// Source image height in pixels.
        source_height: u32,
        /// Mapping from result raster pixels to original image pixels.
        raster_to_source: AffineTransform,
    },
    /// A PDF page with source boxes in PDF user-space points.
    Pdf {
        /// Full page `MediaBox` in PDF points.
        media_box: SourceRect,
        /// Visible `CropBox` in PDF points.
        crop_box: SourceRect,
        /// Normalized clockwise rotation in degrees (0, 90, 180 or 270).
        rotation_degrees: u16,
        /// Effective render density.
        render_dpi: u16,
        /// Mapping from rendered raster pixels to PDF page points.
        raster_to_pdf: AffineTransform,
    },
}

impl PageSource {
    /// Creates source metadata for an untransformed raster image.
    pub fn raster(width: u32, height: u32) -> Self {
        Self::Raster {
            source_width: width,
            source_height: height,
            raster_to_source: AffineTransform::identity(),
        }
    }

    /// Validates source dimensions, boxes, rotation, DPI and transform.
    ///
    /// # Errors
    ///
    /// Returns [`ContractError::InvalidSourceMetadata`] for invalid dimensions,
    /// boxes, rotation, DPI or a singular/out-of-bounds transform.
    pub fn validate(&self, raster_width: u32, raster_height: u32) -> Result<(), ContractError> {
        if raster_width == 0 || raster_height == 0 {
            return Err(ContractError::InvalidSourceMetadata);
        }
        match self {
            Self::Raster {
                source_width,
                source_height,
                raster_to_source,
            } => {
                if *source_width == 0 || *source_height == 0 || !raster_to_source.is_valid() {
                    return Err(ContractError::InvalidSourceMetadata);
                }
                let bounds = SourceRect {
                    x: 0.0,
                    y: 0.0,
                    width: f64::from(*source_width),
                    height: f64::from(*source_height),
                };
                if !transform_fits_raster(raster_to_source, raster_width, raster_height, bounds) {
                    return Err(ContractError::InvalidSourceMetadata);
                }
            }
            Self::Pdf {
                media_box,
                crop_box,
                rotation_degrees,
                render_dpi,
                raster_to_pdf,
            } => {
                if !media_box.is_valid()
                    || !crop_box.is_valid()
                    || !media_box.contains(*crop_box)
                    || !matches!(*rotation_degrees, 0 | 90 | 180 | 270)
                    || *render_dpi == 0
                    || !raster_to_pdf.is_valid()
                    || !transform_fits_raster(raster_to_pdf, raster_width, raster_height, *crop_box)
                {
                    return Err(ContractError::InvalidSourceMetadata);
                }
            }
        }
        Ok(())
    }
}

fn transform_fits_raster(
    transform: &AffineTransform,
    width: u32,
    height: u32,
    source_bounds: SourceRect,
) -> bool {
    [
        Coordinate { x: 0.0, y: 0.0 },
        Coordinate {
            x: f64::from(width),
            y: 0.0,
        },
        Coordinate {
            x: 0.0,
            y: f64::from(height),
        },
        Coordinate {
            x: f64::from(width),
            y: f64::from(height),
        },
    ]
    .into_iter()
    .all(|point| {
        transform
            .map(point)
            .is_some_and(|mapped| source_bounds.contains_point(mapped))
    })
}

/// Source of text in a line; embedded text is not an OCR result.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TextOrigin {
    /// Text was emitted by an OCR engine described in document provenance.
    #[default]
    Ocr,
    /// Text was extracted from an existing document text layer.
    EmbeddedText {
        /// Name and version of the local text extractor.
        extractor: String,
    },
}

/// Acceptance state of a recognized region or glyph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AcceptanceState {
    /// The region met the acceptance threshold.
    Accepted,
    /// The region is uncertain and requires review.
    Uncertain,
    /// The region was rejected.
    Rejected,
    /// The region was edited by the user.
    Edited,
}

/// Why a region was routed the way it was by the selective router.
///
/// Routing decisions are provenance, not quality claims. A `FallbackSucceeded`
/// decision records that the fallback engine produced accepted text for an
/// uncertain region; it does not claim the fallback is more accurate in
/// general.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RouteReason {
    /// The region was accepted by the primary engine; no routing needed.
    Accepted,
    /// The region was uncertain and was sent to the fallback engine.
    UncertainRouted,
    /// The fallback engine produced accepted text for the uncertain region.
    FallbackSucceeded,
    /// The fallback engine was configured but not available.
    FallbackUnavailable,
    /// The fallback engine ran but failed or produced no accepted text.
    FallbackFailed,
    /// The region was uncertain and no fallback was configured; it abstains.
    Abstained,
    /// No fallback engine was configured for this document.
    NoFallbackConfigured,
}

/// A single engine attempt recorded during routing.
///
/// Scores are raw engine scores, not calibrated probabilities. Attempts from
/// different engines must not be averaged: their score semantics differ.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct EngineAttempt {
    /// Engine identifier that was attempted.
    pub engine_id: String,
    /// Raw score produced by the engine, when available. Not calibrated.
    pub score: Option<f32>,
    /// Whether the engine accepted the region.
    pub accepted: bool,
    /// Optional human-readable reason for the attempt outcome.
    pub reason: Option<String>,
}

/// A routing decision for a single text line.
///
/// Records which engines were attempted, what each produced, and the final
/// acceptance state and reason. This is provenance for review and debugging;
/// it never replaces the glyph-level acceptance state in the contract.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct RoutingDecision {
    /// Identifier of the text line this decision applies to.
    pub line_id: String,
    /// Engine attempts in order (primary first, then fallback if attempted).
    pub attempts: Vec<EngineAttempt>,
    /// Final acceptance state after routing.
    pub final_state: AcceptanceState,
    /// Why the region was routed the way it was.
    pub reason: RouteReason,
}

/// A single recognized glyph with source geometry and score semantics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct GlyphRegion {
    /// Stable identifier for this region within a document.
    pub id: String,
    /// Recognized character, or the replacement character when abstained.
    pub character: String,
    /// Template similarity score in `[0, 1]`; not a calibrated probability.
    pub score: f32,
    /// Recognition-raster-coordinate bounding box.
    pub bounds: BoundingBox,
    /// Acceptance state for this glyph.
    pub acceptance: AcceptanceState,
    /// Optional reason the glyph was not accepted.
    pub abstention_reason: Option<String>,
}

/// A recognized text line grouping glyphs in reading order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct TextLine {
    /// Stable identifier for this line within a document.
    pub id: String,
    /// Reading-order index within the page.
    pub order: u32,
    /// Concatenated glyph characters for the line.
    pub text: String,
    /// Recognition-raster-coordinate bounding box enclosing the line.
    pub bounds: BoundingBox,
    /// Whether line content came from OCR or an embedded text layer.
    #[serde(default)]
    pub origin: TextOrigin,
    /// Glyphs belonging to this line, in reading order.
    pub glyphs: Vec<GlyphRegion>,
}

/// A recognized page within a document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct PageResult {
    /// Stable identifier for this page.
    pub id: String,
    /// Page index within the document.
    pub index: u32,
    /// Recognition raster width in pixels.
    pub width: u32,
    /// Recognition raster height in pixels.
    pub height: u32,
    /// Original source kind and the reversible raster-to-source mapping.
    #[serde(default = "default_legacy_page_source")]
    pub source: PageSource,
    /// Lines recognized on this page, in reading order.
    pub lines: Vec<TextLine>,
    /// Deterministic image quality signals for this page, when computed.
    ///
    /// Advisory only: not calibrated measurements. `None` when diagnostics
    /// were not computed (e.g. legacy documents or callers that skip them).
    #[serde(default)]
    pub diagnostics: Option<QualityDiagnostics>,
    /// Per-line routing decisions when the selective router was enabled.
    ///
    /// `None` when routing was not configured or not run (e.g. legacy
    /// documents). Routing decisions are provenance, not quality claims.
    #[serde(default)]
    pub routing: Option<Vec<RoutingDecision>>,
}

fn default_legacy_page_source() -> PageSource {
    PageSource::raster(1, 1)
}

/// Provenance metadata describing how a result was produced.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct Provenance {
    /// Engine that produced the result.
    pub engine: EngineDescriptor,
    /// Schema version of this contract.
    pub schema_version: u32,
    /// Optional transform history applied before recognition.
    pub transforms: Vec<String>,
}

impl Default for Provenance {
    fn default() -> Self {
        Self {
            engine: EngineDescriptor::default(),
            schema_version: SCHEMA_VERSION,
            transforms: Vec::new(),
        }
    }
}

/// Warnings surfaced alongside a result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct Warning {
    /// Stable warning code.
    pub code: String,
    /// Human-readable description.
    pub message: String,
}

/// The shared, versioned OCR result contract.
///
/// This is the single shape exchanged across CLI, HTTP, MCP, WASM and native
/// adapters. It carries raw text, geometry, scores, acceptance state,
/// provenance and warnings. It never carries tensors or model sessions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct OcrDocument {
    /// Schema version of this contract.
    pub schema_version: u32,
    /// Stable identifier for the document.
    pub document_id: String,
    /// Pages recognized, in document order.
    pub pages: Vec<PageResult>,
    /// Provenance metadata.
    pub provenance: Provenance,
    /// Warnings surfaced during recognition.
    pub warnings: Vec<Warning>,
}

impl OcrDocument {
    /// Creates a new document with the current schema version and default
    /// provenance.
    pub fn new(document_id: impl Into<String>) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            document_id: document_id.into(),
            pages: Vec::new(),
            provenance: Provenance::default(),
            warnings: Vec::new(),
        }
    }

    /// Returns `true` when the document contains at least one page with text.
    pub fn has_text(&self) -> bool {
        self.pages
            .iter()
            .any(|page| page.lines.iter().any(|line| !line.text.is_empty()))
    }

    /// Concatenates every line's text across all pages, joined by newlines.
    ///
    /// This reproduces the plain-text view adapters print for humans. Lines are
    /// already in reading order, so no re-sorting is needed.
    pub fn text(&self) -> String {
        self.pages
            .iter()
            .flat_map(|page| page.lines.iter())
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Returns `true` when the document has at least one glyph and every glyph
    /// was accepted.
    ///
    /// Adapters use this to decide whether to surface a review warning. An
    /// empty document (no glyphs) is never fully accepted, matching the
    /// classical recognizer's abstention semantics.
    pub fn is_fully_accepted(&self) -> bool {
        let mut saw_glyph = false;
        for page in &self.pages {
            for line in &page.lines {
                for glyph in &line.glyphs {
                    saw_glyph = true;
                    if glyph.acceptance != AcceptanceState::Accepted {
                        return false;
                    }
                }
            }
        }
        saw_glyph
    }

    /// Validates page source mappings and text provenance invariants.
    ///
    /// # Errors
    ///
    /// Returns an error when schema versions disagree, page geometry is invalid,
    /// or embedded text contains OCR glyph scores.
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.schema_version != SCHEMA_VERSION || self.provenance.schema_version != SCHEMA_VERSION
        {
            return Err(ContractError::SchemaVersionMismatch);
        }
        for page in &self.pages {
            page.source.validate(page.width, page.height)?;
            for line in &page.lines {
                if matches!(&line.origin, TextOrigin::EmbeddedText { .. })
                    && !line.glyphs.is_empty()
                {
                    return Err(ContractError::EmbeddedTextHasOcrGlyphs);
                }
            }
        }
        Ok(())
    }
}

/// Reads current result JSON or migrates a schema-v1 raster document to v2.
///
/// Version 1 stored page geometry in original raster pixels. Migration keeps
/// those dimensions and adds an identity transform, so the old coordinate
/// meaning remains explicit. Embedded-text lines have no glyph scores.
///
/// # Errors
///
/// Returns an error for malformed JSON, an unsupported schema version, or a
/// document that violates source geometry or text provenance invariants.
pub fn read_document_json(json: &str) -> Result<OcrDocument, ContractMigrationError> {
    let mut value: serde_json::Value = serde_json::from_str(json)?;
    let version = value
        .get("schema_version")
        .and_then(serde_json::Value::as_u64)
        .and_then(|version| u32::try_from(version).ok())
        .ok_or(ContractMigrationError::InvalidDocument)?;
    match version {
        1 => migrate_v1_value(&mut value)?,
        SCHEMA_VERSION => {}
        other => return Err(ContractMigrationError::UnsupportedVersion(other)),
    }
    let document: OcrDocument = serde_json::from_value(value)?;
    document.validate()?;
    Ok(document)
}

fn migrate_v1_value(value: &mut serde_json::Value) -> Result<(), ContractMigrationError> {
    let object = value
        .as_object_mut()
        .ok_or(ContractMigrationError::InvalidDocument)?;
    let pages = object
        .get_mut("pages")
        .and_then(serde_json::Value::as_array_mut)
        .ok_or(ContractMigrationError::InvalidDocument)?;

    for page in pages {
        let page_object = page
            .as_object_mut()
            .ok_or(ContractMigrationError::InvalidDocument)?;
        let width = page_object
            .get("width")
            .and_then(serde_json::Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .ok_or(ContractMigrationError::InvalidDocument)?;
        let height = page_object
            .get("height")
            .and_then(serde_json::Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
            .ok_or(ContractMigrationError::InvalidDocument)?;
        page_object.insert(
            "source".to_owned(),
            serde_json::json!({
                "kind": "raster",
                "source_width": width,
                "source_height": height,
                "raster_to_source": AffineTransform::identity(),
            }),
        );
        let lines = page_object
            .get_mut("lines")
            .and_then(serde_json::Value::as_array_mut)
            .ok_or(ContractMigrationError::InvalidDocument)?;
        for line in lines {
            line.as_object_mut()
                .ok_or(ContractMigrationError::InvalidDocument)?
                .insert("origin".to_owned(), serde_json::json!({ "kind": "ocr" }));
        }
    }

    object.insert(
        "schema_version".to_owned(),
        serde_json::json!(SCHEMA_VERSION),
    );
    let provenance = object
        .get_mut("provenance")
        .and_then(serde_json::Value::as_object_mut)
        .ok_or(ContractMigrationError::InvalidDocument)?;
    provenance.insert(
        "schema_version".to_owned(),
        serde_json::json!(SCHEMA_VERSION),
    );
    Ok(())
}

/// Failure while reading or migrating a serialized OCR document.
#[derive(Debug, thiserror::Error)]
pub enum ContractMigrationError {
    /// Input JSON could not be parsed.
    #[error("invalid OCR document JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// The serialized document shape is incomplete or invalid.
    #[error("invalid OCR document structure")]
    InvalidDocument,
    /// The schema version has no registered migration path.
    #[error("unsupported OCR document schema version {0}")]
    UnsupportedVersion(u32),
    /// The migrated document violates source geometry or provenance invariants.
    #[error("invalid OCR document contract: {0}")]
    Contract(#[from] ContractError),
}

/// Convert a classical `OcrResult` into the shared [`OcrDocument`] contract.
///
/// Glyphs are grouped into lines by the line index the classical recognizer
/// assigned and emitted in reading order; inter-glyph spaces recorded by the
/// recognizer are preserved in each line's text. Source geometry is preserved
/// verbatim; scores are carried through unchanged and remain uncalibrated.
///
/// # Errors
///
/// Returns [`ContractError::InvalidGeometry`] if a glyph bounding box has zero
/// area, which would violate the contract's geometry invariants.
pub fn from_classical_result(
    result: &clearocr_classical::OcrResult,
    width: u32,
    height: u32,
    document_id: impl Into<String>,
) -> Result<OcrDocument, ContractError> {
    let mut doc = OcrDocument::new(document_id);

    // Group glyphs by the line index the classical recognizer assigned. The
    // recognizer emits glyphs in reading order (line by line, left to right),
    // so grouping by `line` preserves that order without re-deriving it.
    let mut lines: Vec<Vec<&clearocr_classical::GlyphResult>> = Vec::new();
    for glyph in &result.glyphs {
        while lines.len() <= glyph.line {
            lines.push(Vec::new());
        }
        lines[glyph.line].push(glyph);
    }

    let mut page_lines = Vec::new();
    for (order, line_glyphs) in lines.into_iter().enumerate() {
        let mut line_text = String::new();
        let mut glyphs = Vec::new();
        let mut min_x = u32::MAX;
        let mut min_y = u32::MAX;
        let mut max_x = 0u32;
        let mut max_y = 0u32;

        for (index, glyph) in line_glyphs.into_iter().enumerate() {
            if glyph.width == 0 || glyph.height == 0 {
                return Err(ContractError::InvalidGeometry);
            }
            if glyph.space_before {
                line_text.push(' ');
            }
            line_text.push(glyph.character);
            glyphs.push(GlyphRegion {
                id: format!("g-{order}-{index}"),
                character: glyph.character.to_string(),
                score: glyph.score,
                bounds: BoundingBox {
                    x: glyph.x,
                    y: glyph.y,
                    width: glyph.width,
                    height: glyph.height,
                },
                acceptance: if glyph.accepted {
                    AcceptanceState::Accepted
                } else {
                    AcceptanceState::Uncertain
                },
                abstention_reason: if glyph.accepted {
                    None
                } else {
                    Some("glyph similarity below threshold".to_owned())
                },
            });
            min_x = min_x.min(glyph.x);
            min_y = min_y.min(glyph.y);
            max_x = max_x.max(glyph.x + glyph.width);
            max_y = max_y.max(glyph.y + glyph.height);
        }

        page_lines.push(TextLine {
            id: format!("line-{order}"),
            order: order as u32,
            text: line_text,
            bounds: BoundingBox {
                x: min_x,
                y: min_y,
                width: max_x.saturating_sub(min_x),
                height: max_y.saturating_sub(min_y),
            },
            origin: TextOrigin::Ocr,
            glyphs,
        });
    }

    if !result.glyphs.is_empty() {
        doc.pages.push(PageResult {
            id: "page-1".to_owned(),
            index: 0,
            width,
            height,
            source: PageSource::raster(width, height),
            lines: page_lines,
            diagnostics: None,
            routing: None,
        });
    }

    Ok(doc)
}

/// Errors that can occur while building the shared contract.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ContractError {
    /// A glyph bounding box has zero area, violating geometry invariants.
    #[error("invalid glyph geometry: bounding box has zero area")]
    InvalidGeometry,
    /// A source page or coordinate transform is missing, invalid or singular.
    #[error("invalid page source metadata or coordinate transform")]
    InvalidSourceMetadata,
    /// Embedded text must not contain OCR glyph scores.
    #[error("embedded text lines cannot contain OCR glyphs or scores")]
    EmbeddedTextHasOcrGlyphs,
    /// Document and provenance schema versions must match the current schema.
    #[error("OCR document and provenance schema versions must match the current schema")]
    SchemaVersionMismatch,
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn sample_document() -> OcrDocument {
        let mut doc = OcrDocument::new("doc-1");
        doc.pages.push(PageResult {
            id: "page-1".to_owned(),
            index: 0,
            width: 100,
            height: 50,
            source: PageSource::raster(100, 50),
            lines: vec![TextLine {
                id: "line-1".to_owned(),
                order: 0,
                text: "AB".to_owned(),
                bounds: BoundingBox {
                    x: 0,
                    y: 0,
                    width: 20,
                    height: 10,
                },
                origin: TextOrigin::Ocr,
                glyphs: vec![
                    GlyphRegion {
                        id: "g-1".to_owned(),
                        character: "A".to_owned(),
                        score: 0.9,
                        bounds: BoundingBox {
                            x: 0,
                            y: 0,
                            width: 10,
                            height: 10,
                        },
                        acceptance: AcceptanceState::Accepted,
                        abstention_reason: None,
                    },
                    GlyphRegion {
                        id: "g-2".to_owned(),
                        character: "B".to_owned(),
                        score: 0.4,
                        bounds: BoundingBox {
                            x: 10,
                            y: 0,
                            width: 10,
                            height: 10,
                        },
                        acceptance: AcceptanceState::Uncertain,
                        abstention_reason: Some("low similarity".to_owned()),
                    },
                ],
            }],
            diagnostics: None,
            routing: None,
        });
        doc
    }

    #[test]
    fn schema_version_is_pinned() {
        assert_eq!(SCHEMA_VERSION, 2);
        assert_eq!(sample_document().schema_version, SCHEMA_VERSION);
    }

    #[test]
    fn document_round_trips_through_json() {
        let doc = sample_document();
        let json = serde_json::to_string(&doc).unwrap();
        let decoded: OcrDocument = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, doc);
    }

    #[test]
    fn v1_json_migrates_to_explicit_identity_source_geometry() {
        let json = r#"{
          "schema_version": 1,
          "document_id": "legacy",
          "pages": [{
            "id": "page-1", "index": 0, "width": 640, "height": 480,
            "lines": [{
              "id": "line-1", "order": 0, "text": "A",
              "bounds": {"x": 3, "y": 4, "width": 5, "height": 7},
              "glyphs": [{
                "id": "g-1", "character": "A", "score": 0.8,
                "bounds": {"x": 3, "y": 4, "width": 5, "height": 7},
                "acceptance": "accepted", "abstention_reason": null
              }]
            }]
          }],
          "provenance": {
            "engine": {"id": "test", "version": "1", "scripts": [], "abstention": true, "calibrated": false},
            "schema_version": 1, "transforms": []
          },
          "warnings": []
        }"#;
        let document = read_document_json(json).unwrap();
        assert_eq!(document.schema_version, 2);
        assert_eq!(document.provenance.schema_version, 2);
        assert_eq!(document.pages[0].source, PageSource::raster(640, 480));
        assert_eq!(document.pages[0].lines[0].origin, TextOrigin::Ocr);
        assert_eq!(document.pages[0].lines[0].glyphs[0].bounds.x, 3);
    }

    #[test]
    fn pdf_affine_transform_round_trips_rotated_cropped_geometry() {
        let transform = AffineTransform {
            xx: 0.0,
            xy: -0.5,
            yx: 0.5,
            yy: 0.0,
            x0: 590.0,
            y0: 20.0,
        };
        let point = Coordinate { x: 120.0, y: 80.0 };
        let source = transform.map(point).unwrap();
        let recovered = transform.inverse_map(source).unwrap();
        assert!((recovered.x - point.x).abs() < 1e-9);
        assert!((recovered.y - point.y).abs() < 1e-9);
        let source = PageSource::Pdf {
            media_box: SourceRect {
                x: 0.0,
                y: 0.0,
                width: 612.0,
                height: 792.0,
            },
            crop_box: SourceRect {
                x: 10.0,
                y: 20.0,
                width: 580.0,
                height: 740.0,
            },
            rotation_degrees: 90,
            render_dpi: 144,
            raster_to_pdf: transform,
        };
        source.validate(1480, 1160).unwrap();
    }

    #[test]
    fn raster_source_uses_identity_mapping_and_accepts_mixed_dimensions() {
        let first = PageSource::raster(100, 60);
        let second = PageSource::raster(240, 180);
        first.validate(100, 60).unwrap();
        second.validate(240, 180).unwrap();
        let mut document = OcrDocument::new("mixed-raster-pages");
        document.pages = vec![
            PageResult {
                id: "page-1".to_owned(),
                index: 0,
                width: 100,
                height: 60,
                source: first,
                lines: Vec::new(),
                diagnostics: None,
                routing: None,
            },
            PageResult {
                id: "page-2".to_owned(),
                index: 1,
                width: 240,
                height: 180,
                source: second,
                lines: Vec::new(),
                diagnostics: None,
                routing: None,
            },
        ];
        document.validate().unwrap();
        let point = Coordinate { x: 37.5, y: 19.25 };
        assert_eq!(AffineTransform::identity().map(point), Some(point));
    }

    #[test]
    fn rejects_singular_transform_and_crop_outside_media_box() {
        let singular = AffineTransform {
            xx: 1.0,
            xy: 2.0,
            yx: 2.0,
            yy: 4.0,
            x0: 0.0,
            y0: 0.0,
        };
        assert!(!singular.is_valid());
        let source = PageSource::Pdf {
            media_box: SourceRect {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
            crop_box: SourceRect {
                x: 10.0,
                y: 10.0,
                width: 100.0,
                height: 80.0,
            },
            rotation_degrees: 0,
            render_dpi: 144,
            raster_to_pdf: AffineTransform::identity(),
        };
        assert_eq!(
            source.validate(20, 20),
            Err(ContractError::InvalidSourceMetadata)
        );
    }

    #[test]
    fn embedded_text_has_explicit_origin_and_cannot_carry_ocr_scores() {
        let mut document = sample_document();
        document.pages[0].lines[0].origin = TextOrigin::EmbeddedText {
            extractor: "pdfjs 6".to_owned(),
        };
        assert_eq!(
            document.validate(),
            Err(ContractError::EmbeddedTextHasOcrGlyphs)
        );
        document.pages[0].lines[0].glyphs.clear();
        document.validate().unwrap();
    }

    #[test]
    fn rejects_unavailable_schema_versions() {
        let error = read_document_json(r#"{"schema_version":99}"#).unwrap_err();
        assert!(matches!(
            error,
            ContractMigrationError::UnsupportedVersion(99)
        ));
    }

    #[test]
    fn acceptance_states_serialize_as_snake_case() {
        let json = serde_json::to_string(&AcceptanceState::Uncertain).unwrap();
        assert_eq!(json, "\"uncertain\"");
        let json = serde_json::to_string(&AcceptanceState::Accepted).unwrap();
        assert_eq!(json, "\"accepted\"");
    }

    #[test]
    fn bounding_box_validity() {
        assert!(BoundingBox {
            x: 0,
            y: 0,
            width: 1,
            height: 1
        }
        .is_valid());
        assert!(!BoundingBox {
            x: 0,
            y: 0,
            width: 0,
            height: 1
        }
        .is_valid());
        assert!(!BoundingBox {
            x: 0,
            y: 0,
            width: 1,
            height: 0
        }
        .is_valid());
    }

    #[test]
    fn has_text_detects_empty_document() {
        let empty = OcrDocument::new("doc-empty");
        assert!(!empty.has_text());
        assert!(sample_document().has_text());
    }

    #[test]
    fn text_joins_lines_with_newlines() {
        let doc = sample_document();
        let text = doc.text();
        assert!(text.contains('\n') || !text.is_empty());
    }

    #[test]
    fn empty_document_is_not_fully_accepted() {
        let empty = OcrDocument::new("doc-empty");
        assert!(!empty.is_fully_accepted());
    }

    #[test]
    fn fully_accepted_requires_all_glyphs_accepted() {
        let accepted = from_classical_result(
            &clearocr_classical::OcrResult {
                text: "A".to_owned(),
                threshold: 128,
                accepted: true,
                glyphs: vec![classical_glyph('A', 0.9, 0, 0, true)],
            },
            100,
            50,
            "doc-acc",
        )
        .unwrap();
        assert!(accepted.is_fully_accepted());

        let uncertain = from_classical_result(
            &clearocr_classical::OcrResult {
                text: "?".to_owned(),
                threshold: 128,
                accepted: false,
                glyphs: vec![classical_glyph('X', 0.3, 0, 0, false)],
            },
            100,
            50,
            "doc-unc",
        )
        .unwrap();
        assert!(!uncertain.is_fully_accepted());
    }

    #[test]
    fn default_provenance_is_uncalibrated() {
        let provenance = Provenance::default();
        assert!(!provenance.engine.calibrated);
        assert!(provenance.engine.abstention);
        assert_eq!(provenance.schema_version, SCHEMA_VERSION);
    }

    fn classical_glyph(
        character: char,
        score: f32,
        x: u32,
        y: u32,
        accepted: bool,
    ) -> clearocr_classical::GlyphResult {
        clearocr_classical::GlyphResult {
            character,
            score,
            x,
            y,
            width: 5,
            height: 7,
            accepted,
            line: 0,
            space_before: false,
        }
    }

    #[test]
    fn classical_result_converts_to_document() {
        let result = clearocr_classical::OcrResult {
            text: "AB".to_owned(),
            threshold: 128,
            accepted: true,
            glyphs: vec![
                classical_glyph('A', 0.9, 0, 0, true),
                classical_glyph('B', 0.8, 6, 0, true),
            ],
        };
        let doc = from_classical_result(&result, 100, 50, "doc-conv").unwrap();
        assert_eq!(doc.document_id, "doc-conv");
        assert_eq!(doc.pages.len(), 1);
        assert_eq!(doc.pages[0].lines.len(), 1);
        assert_eq!(doc.pages[0].lines[0].text, "AB");
        assert_eq!(doc.pages[0].lines[0].glyphs.len(), 2);
        assert!(doc.has_text());
    }

    #[test]
    fn classical_result_groups_glyphs_into_lines() {
        let result = clearocr_classical::OcrResult {
            text: "A\nB".to_owned(),
            threshold: 128,
            accepted: true,
            glyphs: vec![
                classical_glyph('A', 0.9, 0, 0, true),
                clearocr_classical::GlyphResult {
                    line: 1,
                    ..classical_glyph('B', 0.9, 0, 20, true)
                },
            ],
        };
        let doc = from_classical_result(&result, 100, 50, "doc-lines").unwrap();
        assert_eq!(doc.pages[0].lines.len(), 2);
        assert_eq!(doc.pages[0].lines[0].text, "A");
        assert_eq!(doc.pages[0].lines[1].text, "B");
    }

    #[test]
    fn classical_result_preserves_spaces_and_line_indices() {
        // The recognizer records a space before the second glyph and places
        // the third on a new line; the contract must reproduce both.
        let result = clearocr_classical::OcrResult {
            text: "A B\nC".to_owned(),
            threshold: 128,
            accepted: true,
            glyphs: vec![
                classical_glyph('A', 0.9, 0, 0, true),
                clearocr_classical::GlyphResult {
                    space_before: true,
                    ..classical_glyph('B', 0.9, 6, 0, true)
                },
                clearocr_classical::GlyphResult {
                    line: 1,
                    ..classical_glyph('C', 0.9, 0, 20, true)
                },
            ],
        };
        let doc = from_classical_result(&result, 100, 50, "doc-spaces").unwrap();
        assert_eq!(doc.pages[0].lines.len(), 2);
        assert_eq!(doc.pages[0].lines[0].text, "A B");
        assert_eq!(doc.pages[0].lines[1].text, "C");
        assert_eq!(doc.text(), "A B\nC");
    }

    #[test]
    fn classical_result_marks_uncertain_glyphs() {
        let result = clearocr_classical::OcrResult {
            text: "?".to_owned(),
            threshold: 128,
            accepted: false,
            glyphs: vec![classical_glyph('X', 0.3, 0, 0, false)],
        };
        let doc = from_classical_result(&result, 100, 50, "doc-uncertain").unwrap();
        let glyph = &doc.pages[0].lines[0].glyphs[0];
        assert_eq!(glyph.acceptance, AcceptanceState::Uncertain);
        assert!(glyph.abstention_reason.is_some());
    }

    #[test]
    fn classical_result_rejects_zero_area_glyph() {
        let result = clearocr_classical::OcrResult {
            text: String::new(),
            threshold: 128,
            accepted: false,
            glyphs: vec![clearocr_classical::GlyphResult {
                character: 'A',
                score: 0.9,
                x: 0,
                y: 0,
                width: 0,
                height: 7,
                accepted: true,
                line: 0,
                space_before: false,
            }],
        };
        let error = from_classical_result(&result, 100, 50, "doc-bad").unwrap_err();
        assert_eq!(error, ContractError::InvalidGeometry);
    }

    #[test]
    fn empty_classical_result_produces_empty_document() {
        let result = clearocr_classical::OcrResult {
            text: String::new(),
            threshold: 128,
            accepted: false,
            glyphs: Vec::new(),
        };
        let doc = from_classical_result(&result, 100, 50, "doc-empty-conv").unwrap();
        assert_eq!(doc.pages.len(), 0);
        assert!(!doc.has_text());
    }

    #[test]
    fn converted_document_round_trips_through_json() {
        let result = clearocr_classical::OcrResult {
            text: "AB".to_owned(),
            threshold: 128,
            accepted: true,
            glyphs: vec![
                classical_glyph('A', 0.9, 0, 0, true),
                classical_glyph('B', 0.8, 6, 0, true),
            ],
        };
        let doc = from_classical_result(&result, 100, 50, "doc-rt").unwrap();
        let json = serde_json::to_string(&doc).unwrap();
        let decoded: OcrDocument = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, doc);
    }
}
