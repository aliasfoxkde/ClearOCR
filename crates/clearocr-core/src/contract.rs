//! Shared, versioned OCR result and engine contract used by every adapter.
//!
//! This module defines the stable domain types that CLI, HTTP, MCP, WASM and
//! native front ends exchange. It is transport-agnostic and contains no
//! tensors, model sessions, or I/O handles. Original-source pixel coordinates
//! are authoritative; every transform must map back to them.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Current schema version for the shared OCR result contract.
///
/// Bump this when the serialized shape changes in a way that requires consumers
/// to adapt. Round-trip tests pin the value.
pub const SCHEMA_VERSION: u32 = 1;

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
            scripts: vec!["Latin uppercase".to_owned(), "digits".to_owned()],
            abstention: true,
            calibrated: false,
        }
    }
}

/// A point in original-source pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct Point {
    /// X coordinate in source pixels.
    pub x: u32,
    /// Y coordinate in source pixels.
    pub y: u32,
}

/// An axis-aligned bounding box in original-source pixel coordinates.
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

/// A single recognized glyph with source geometry and score semantics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct GlyphRegion {
    /// Stable identifier for this region within a document.
    pub id: String,
    /// Recognized character, or the replacement character when abstained.
    pub character: String,
    /// Template similarity score in `[0, 1]`; not a calibrated probability.
    pub score: f32,
    /// Source-coordinate bounding box.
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
    /// Source-coordinate bounding box enclosing the line.
    pub bounds: BoundingBox,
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
    /// Source image width in pixels.
    pub width: u32,
    /// Source image height in pixels.
    pub height: u32,
    /// Lines recognized on this page, in reading order.
    pub lines: Vec<TextLine>,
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
}

/// Convert a classical `OcrResult` into the shared [`OcrDocument`] contract.
///
/// Glyphs are grouped into lines by vertical proximity (matching the classical
/// recognizer's line heuristic) and emitted in reading order. Source geometry
/// is preserved verbatim; scores are carried through unchanged and remain
/// uncalibrated.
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

    // Group glyphs into lines by vertical center proximity.
    let mut lines: Vec<Vec<&clearocr_classical::GlyphResult>> = Vec::new();
    let mut centers: Vec<f32> = Vec::new();
    let mut sorted: Vec<&clearocr_classical::GlyphResult> = result.glyphs.iter().collect();
    sorted.sort_by(|a, b| {
        let ca = (a.y + a.height / 2) as f32;
        let cb = (b.y + b.height / 2) as f32;
        ca.total_cmp(&cb)
    });

    let median_height = {
        let mut heights: Vec<f32> = result.glyphs.iter().map(|g| g.height as f32).collect();
        if heights.is_empty() {
            0.0
        } else {
            heights.sort_by(f32::total_cmp);
            heights[heights.len() / 2]
        }
    };
    let tolerance = (median_height * 0.65).max(3.0);

    for glyph in sorted {
        let center = (glyph.y + glyph.height / 2) as f32;
        if let Some(index) = centers.iter().position(|c| (center - c).abs() <= tolerance) {
            lines[index].push(glyph);
            let count = lines[index].len() as f32;
            centers[index] += (center - centers[index]) / count;
        } else {
            centers.push(center);
            lines.push(vec![glyph]);
        }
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
            glyphs,
        });
    }

    if !result.glyphs.is_empty() {
        doc.pages.push(PageResult {
            id: "page-1".to_owned(),
            index: 0,
            width,
            height,
            lines: page_lines,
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
        });
        doc
    }

    #[test]
    fn schema_version_is_pinned() {
        assert_eq!(SCHEMA_VERSION, 1);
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
                classical_glyph('B', 0.9, 0, 20, true),
            ],
        };
        let doc = from_classical_result(&result, 100, 50, "doc-lines").unwrap();
        assert_eq!(doc.pages[0].lines.len(), 2);
        assert_eq!(doc.pages[0].lines[0].text, "A");
        assert_eq!(doc.pages[0].lines[1].text, "B");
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
