//! Optional neural OCR engine provider (PP-OCRv6 Small).
//!
//! This module wires the optional [`clearocr_model::inference::PpOcrV6`]
//! pipeline into the shared [`crate::engine::EngineRegistry`] so adapters can
//! select the neural path by id instead of hard-coding the classical engine.
//!
//! # Contract conversion
//!
//! The neural pipeline is line-centric: it emits recognized text, a
//! line-level confidence score, and a detection quadrilateral per line. The
//! shared contract is glyph-centric. To bridge the two without fabricating
//! per-glyph data the pipeline does not produce, each recognized line is
//! expanded into one [`GlyphRegion`] per character:
//!
//! - `character`: the recognized character.
//! - `score`: the *line's* confidence (mean max-softmax over CTC steps), not a
//!   per-glyph score. The neural engine does not emit per-glyph scores.
//! - `bounds`: the *line's* axis-aligned bounding box, not per-glyph geometry.
//!   The detector emits a quadrilateral per line, not per glyph.
//! - `acceptance`: [`AcceptanceState::Accepted`]. The neural engine does not
//!   abstain at the glyph level; the raw line score is preserved for downstream
//!   calibration and review (APP-026). "Accepted" means the engine produced
//!   output, not that the output is verified correct.
//!
//! These synthesized per-glyph fields are documented here and in ADR-0005 so
//! consumers do not mistake them for measured per-glyph geometry or scores.
//!
//! # Availability
//!
//! The engine is only registered when the `inference` feature is enabled and
//! the model assets plus ONNX Runtime library are explicitly provided. Nothing
//! is downloaded automatically; acquisition is the user's explicit action via
//! `clearocr model fetch` (MOD-005).
use crate::engine::{
    default_registry, EngineCapabilities, EngineError, EngineProvider, EngineRegistry,
    EngineRequest,
};
use clearocr_core::{
    AcceptanceState, BoundingBox, EngineDescriptor, GlyphRegion, OcrDocument, PageResult,
    PageSource, Provenance, TextLine, TextOrigin, Warning, SCHEMA_VERSION,
};
use clearocr_model::inference::{OcrResult, PpOcrV6};
use std::path::Path;
use std::sync::Mutex;

/// Stable engine id for the PP-OCRv6 Small neural path.
pub const NEURAL_ENGINE_ID: &str = "ppocrv6-small-neural";

/// Scripts the PP-OCRv6 Small recognition dictionary covers and that the
/// evaluation corpus exercised. The dictionary also contains Greek and
/// additional CJK ideographs, but those were not corpus-tested, so they are
/// not claimed here (AGENTS.md: no multilingual claims without evidence).
const NEURAL_SCRIPTS: [&str; 3] = ["Latin", "Chinese", "Japanese"];

/// PP-OCRv6 Small neural engine provider.
///
/// Holds a loaded [`PpOcrV6`] pipeline behind a mutex so the provider is
/// `Send + Sync` (the trait requirement) and recognition is serialized. The
/// pipeline is loaded once at construction; `recognize` reuses it.
#[derive(Debug)]
pub struct PpOcrV6Engine {
    pipeline: Mutex<PpOcrV6>,
}

impl PpOcrV6Engine {
    /// Load the PP-OCRv6 Small pipeline from `model_dir` using the ONNX
    /// Runtime library at `ort_lib_path`.
    ///
    /// # Errors
    ///
    /// Returns [`clearocr_model::ModelError`] if a required model file is
    /// missing, the ONNX Runtime library cannot be loaded, or session creation
    /// fails.
    pub fn new(model_dir: &Path, ort_lib_path: &Path) -> Result<Self, clearocr_model::ModelError> {
        let pipeline = PpOcrV6::load(model_dir, ort_lib_path)?;
        Ok(Self {
            pipeline: Mutex::new(pipeline),
        })
    }
}

impl EngineProvider for PpOcrV6Engine {
    fn id(&self) -> &'static str {
        NEURAL_ENGINE_ID
    }

    fn version(&self) -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            // The neural engine does not abstain at the glyph level; it emits
            // a line score and preserves it for downstream calibration.
            abstention: false,
            // Scores are raw mean max-softmax, not calibrated probabilities.
            calibrated: false,
            // The recognition dictionary covers Latin, Chinese and Japanese.
            multilingual: true,
            // Native CPU ONNX Runtime only; no WASM build of this path.
            wasm: false,
            // Requires explicitly acquired model assets.
            requires_model: true,
        }
    }

    fn recognize(&self, request: EngineRequest<'_>) -> Result<OcrDocument, EngineError> {
        let (width, height) = (request.image.width(), request.image.height());
        let mut pipeline = self
            .pipeline
            .lock()
            .map_err(|_| EngineError::Unavailable("neural engine lock poisoned".to_owned()))?;
        let result = pipeline.run(request.image)?;
        Ok(neural_document(&result, width, height, request.document_id))
    }
}

/// Build a registry containing the deterministic classical engine plus the
/// PP-OCRv6 Small neural engine loaded from `model_dir`.
///
/// # Errors
///
/// Returns [`clearocr_model::ModelError`] if the neural pipeline cannot be
/// loaded (missing assets, ONNX Runtime library failure, or session error).
pub fn registry_with_neural(
    model_dir: &Path,
    ort_lib_path: &Path,
) -> Result<EngineRegistry, clearocr_model::ModelError> {
    let mut registry = default_registry();
    let engine = PpOcrV6Engine::new(model_dir, ort_lib_path)?;
    registry.register(Box::new(engine));
    Ok(registry)
}

/// Convert a neural [`OcrResult`] into the shared [`OcrDocument`] contract.
///
/// Each recognized line becomes one [`TextLine`] whose glyphs are synthesized
/// per character (see the module docs for the score/geometry semantics). The
/// line's detection quadrilateral is reduced to an axis-aligned bounding box
/// clamped to the image bounds.
fn neural_document(result: &OcrResult, width: u32, height: u32, document_id: &str) -> OcrDocument {
    let mut doc = OcrDocument::new(document_id);
    doc.provenance = Provenance {
        engine: EngineDescriptor {
            id: NEURAL_ENGINE_ID.to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            scripts: NEURAL_SCRIPTS.iter().map(|s| (*s).to_owned()).collect(),
            abstention: false,
            calibrated: false,
        },
        schema_version: SCHEMA_VERSION,
        transforms: Vec::new(),
    };

    let mut lines = Vec::new();
    for (order, line) in result.lines.iter().enumerate() {
        let bounds = quad_bounds(&line.quad, width, height);
        let mut glyphs = Vec::new();
        for (index, ch) in line.text.chars().enumerate() {
            glyphs.push(GlyphRegion {
                id: format!("g-{order}-{index}"),
                character: ch.to_string(),
                // Line-level score, not a per-glyph score (see module docs).
                score: line.score,
                // Line-level bounding box, not per-glyph geometry.
                bounds,
                acceptance: AcceptanceState::Accepted,
                abstention_reason: None,
            });
        }
        lines.push(TextLine {
            id: format!("line-{order}"),
            order: order as u32,
            text: line.text.clone(),
            bounds,
            origin: TextOrigin::Ocr,
            glyphs,
        });
    }

    let has_lines = !lines.is_empty();
    if has_lines {
        doc.pages.push(PageResult {
            id: "page-1".to_owned(),
            index: 0,
            width,
            height,
            source: PageSource::raster(width, height),
            lines,
            diagnostics: None,
            routing: None,
        });
    }

    // Surface the synthesized-glyph caveat so consumers are not misled.
    if has_lines {
        doc.warnings.push(Warning {
            code: "neural-synthesized-glyphs".to_owned(),
            message: "Per-glyph geometry and scores are line-level approximations; \
                      the neural engine emits line-level text, score and quadrilateral only."
                .to_owned(),
        });
    }

    doc
}

/// Reduce a detection quadrilateral `[TL, TR, BR, BL]` to an axis-aligned
/// bounding box in image coordinates, clamped to `[0, width) x [0, height)`.
fn quad_bounds(quad: &[[f32; 2]; 4], width: u32, height: u32) -> BoundingBox {
    let mut min_x = f32::MAX;
    let mut min_y = f32::MAX;
    let mut max_x = f32::MIN;
    let mut max_y = f32::MIN;
    for [x, y] in quad {
        min_x = min_x.min(*x);
        min_y = min_y.min(*y);
        max_x = max_x.max(*x);
        max_y = max_y.max(*y);
    }
    let clamp = |v: f32, limit: u32| -> u32 {
        if v.is_nan() {
            0
        } else {
            (v.max(0.0) as u32).min(limit.saturating_sub(1))
        }
    };
    let x = clamp(min_x, width);
    let y = clamp(min_y, height);
    let x2 = clamp(max_x, width);
    let y2 = clamp(max_y, height);
    BoundingBox {
        x,
        y,
        width: x2.saturating_sub(x),
        height: y2.saturating_sub(y),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use clearocr_model::inference::{OcrResult, RecognizedLine};

    fn line(text: &str, score: f32, quad: [[f32; 2]; 4]) -> RecognizedLine {
        RecognizedLine {
            text: text.to_owned(),
            score,
            quad,
        }
    }

    fn result(lines: Vec<RecognizedLine>) -> OcrResult {
        OcrResult {
            lines,
            det_ms: 0.0,
            rec_ms: 0.0,
        }
    }

    // A simple axis-aligned quadrilateral [TL, TR, BR, BL].
    fn box_quad(x0: f32, y0: f32, x1: f32, y1: f32) -> [[f32; 2]; 4] {
        [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
    }

    #[test]
    fn quad_bounds_axis_aligned() {
        let quad = box_quad(10.0, 20.0, 50.0, 60.0);
        let bounds = quad_bounds(&quad, 100, 100);
        assert_eq!(bounds.x, 10);
        assert_eq!(bounds.y, 20);
        assert_eq!(bounds.width, 40);
        assert_eq!(bounds.height, 40);
        assert!(bounds.is_valid());
    }

    #[test]
    fn quad_bounds_clamps_to_image() {
        // Quad extends beyond a 100x100 image; max corner clamps to 99.
        let quad = box_quad(-10.0, -10.0, 150.0, 150.0);
        let bounds = quad_bounds(&quad, 100, 100);
        assert_eq!(bounds.x, 0);
        assert_eq!(bounds.y, 0);
        // x2 clamped to 99, so width = 99 - 0 = 99.
        assert_eq!(bounds.width, 99);
        assert_eq!(bounds.height, 99);
    }

    #[test]
    fn quad_bounds_nan_coordinate_is_zero() {
        let quad = [[f32::NAN, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let bounds = quad_bounds(&quad, 100, 100);
        // min_x is NaN -> clamped to 0; the rest are finite.
        assert_eq!(bounds.x, 0);
    }

    #[test]
    fn neural_document_empty_has_no_pages_or_warnings() {
        let doc = neural_document(&result(Vec::new()), 100, 100, "doc-empty");
        assert_eq!(doc.document_id, "doc-empty");
        assert!(doc.pages.is_empty(), "empty result must produce no pages");
        assert!(
            doc.warnings.is_empty(),
            "empty result must produce no warnings"
        );
        assert!(!doc.has_text());
        doc.validate().unwrap();
    }

    #[test]
    fn neural_document_synthesizes_one_glyph_per_character() {
        let quad = box_quad(5.0, 5.0, 45.0, 25.0);
        let res = result(vec![line("abc", 0.75, quad)]);
        let doc = neural_document(&res, 100, 100, "doc-1");

        assert_eq!(doc.pages.len(), 1);
        let page = &doc.pages[0];
        assert_eq!(page.width, 100);
        assert_eq!(page.height, 100);
        assert_eq!(page.lines.len(), 1);

        let text_line = &page.lines[0];
        assert_eq!(text_line.text, "abc");
        assert_eq!(text_line.order, 0);
        assert_eq!(text_line.origin, TextOrigin::Ocr);
        // One glyph per character.
        assert_eq!(text_line.glyphs.len(), 3);
        let chars: Vec<&str> = text_line
            .glyphs
            .iter()
            .map(|g| g.character.as_str())
            .collect();
        assert_eq!(chars, vec!["a", "b", "c"]);
    }

    #[test]
    fn neural_document_glyph_score_and_bounds_are_line_level() {
        let quad = box_quad(10.0, 10.0, 30.0, 20.0);
        let res = result(vec![line("hi", 0.42, quad)]);
        let doc = neural_document(&res, 100, 100, "doc-2");
        let text_line = &doc.pages[0].lines[0];
        let expected_bounds = quad_bounds(&quad, 100, 100);
        for glyph in &text_line.glyphs {
            // Score is the line score, not a per-glyph score.
            assert_eq!(glyph.score, 0.42);
            // Bounds are the line bounding box, not per-glyph geometry.
            assert_eq!(glyph.bounds, expected_bounds);
            assert_eq!(glyph.acceptance, AcceptanceState::Accepted);
            assert!(glyph.abstention_reason.is_none());
        }
    }

    #[test]
    fn neural_document_provenance_and_warning() {
        let quad = box_quad(0.0, 0.0, 10.0, 10.0);
        let res = result(vec![line("x", 0.9, quad)]);
        let doc = neural_document(&res, 100, 100, "doc-3");

        assert_eq!(doc.provenance.engine.id, NEURAL_ENGINE_ID);
        assert!(!doc.provenance.engine.calibrated);
        assert!(!doc.provenance.engine.abstention);
        assert_eq!(doc.provenance.schema_version, SCHEMA_VERSION);
        assert_eq!(doc.provenance.engine.scripts, NEURAL_SCRIPTS.to_vec());

        // A synthesized-glyph caveat is surfaced.
        assert_eq!(doc.warnings.len(), 1);
        assert_eq!(doc.warnings[0].code, "neural-synthesized-glyphs");
    }

    #[test]
    fn neural_document_preserves_reading_order_and_text() {
        let res = result(vec![
            line("first", 0.8, box_quad(0.0, 0.0, 20.0, 10.0)),
            line("second", 0.7, box_quad(0.0, 12.0, 30.0, 22.0)),
        ]);
        let doc = neural_document(&res, 100, 100, "doc-4");
        let page = &doc.pages[0];
        assert_eq!(page.lines.len(), 2);
        assert_eq!(page.lines[0].order, 0);
        assert_eq!(page.lines[1].order, 1);
        assert_eq!(doc.text(), "first\nsecond");
    }

    #[test]
    fn neural_document_validates_against_contract() {
        let res = result(vec![line(
            "validate me",
            0.6,
            box_quad(1.0, 2.0, 40.0, 12.0),
        )]);
        let doc = neural_document(&res, 200, 200, "doc-5");
        doc.validate().unwrap();
        assert!(doc.has_text());
        assert!(doc.is_fully_accepted());
    }

    #[test]
    fn neural_document_is_deterministic() {
        let res = result(vec![line("det", 0.5, box_quad(3.0, 4.0, 9.0, 14.0))]);
        let first = neural_document(&res, 50, 50, "doc-6");
        let second = neural_document(&res, 50, 50, "doc-6");
        assert_eq!(first, second);
    }
}
