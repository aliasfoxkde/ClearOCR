//! Tests for the selective router (APP-026).
#![allow(clippy::unwrap_used)]

use clearocr_app::router::{RouterConfig, SelectiveRouter};
use clearocr_core::{
    AcceptanceState, BoundingBox, GlyphRegion, OcrDocument, PageResult, PageSource, RouteReason,
    TextLine, TextOrigin,
};
use image::DynamicImage;

/// Create a test glyph with given bounds and score.
fn glyph(id: &str, x: u32, y: u32, w: u32, h: u32, score: f32, accepted: bool) -> GlyphRegion {
    GlyphRegion {
        id: id.to_owned(),
        character: "A".to_owned(),
        score,
        bounds: BoundingBox {
            x,
            y,
            width: w,
            height: h,
        },
        acceptance: if accepted {
            AcceptanceState::Accepted
        } else {
            AcceptanceState::Uncertain
        },
        abstention_reason: None,
    }
}

/// Create a test line with glyphs.
fn line(id: &str, glyphs: Vec<GlyphRegion>) -> TextLine {
    let text = glyphs.iter().map(|g| g.character.clone()).collect();
    let bounds = if glyphs.is_empty() {
        BoundingBox {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        }
    } else {
        let x_min = glyphs.iter().map(|g| g.bounds.x).min().unwrap_or(0);
        let y_min = glyphs.iter().map(|g| g.bounds.y).min().unwrap_or(0);
        let x_max = glyphs
            .iter()
            .map(|g| g.bounds.x + g.bounds.width)
            .max()
            .unwrap_or(0);
        let y_max = glyphs
            .iter()
            .map(|g| g.bounds.y + g.bounds.height)
            .max()
            .unwrap_or(0);
        BoundingBox {
            x: x_min,
            y: y_min,
            width: x_max - x_min,
            height: y_max - y_min,
        }
    };
    TextLine {
        id: id.to_owned(),
        order: 0,
        text,
        bounds,
        origin: TextOrigin::Ocr,
        glyphs,
    }
}

/// Create a test document with one page and lines.
fn doc_with_lines(lines: Vec<TextLine>) -> OcrDocument {
    let mut doc = OcrDocument::new("test-doc");
    doc.pages.push(PageResult {
        id: "page-1".to_owned(),
        index: 0,
        width: 100,
        height: 100,
        source: PageSource::raster(100, 100),
        lines,
        diagnostics: None,
        routing: None,
    });
    doc
}

#[test]
fn test_accepted_line_no_routing() {
    let mut doc = doc_with_lines(vec![line(
        "line-1",
        vec![glyph("g1", 0, 0, 10, 10, 0.9, true)],
    )]);

    let image = DynamicImage::new_luma8(100, 100);
    let registry = clearocr_app::default_registry();
    let config = RouterConfig::default();

    let summary = SelectiveRouter::route(&mut doc, &image, &registry, &config);

    assert_eq!(summary.total_lines, 1);
    assert_eq!(summary.accepted, 1);
    assert_eq!(summary.uncertain_routed, 0);

    let routing = doc.pages[0].routing.as_ref().unwrap();
    assert_eq!(routing.len(), 1);
    assert_eq!(routing[0].reason, RouteReason::Accepted);
    assert_eq!(routing[0].final_state, AcceptanceState::Accepted);
}

#[test]
fn test_uncertain_line_no_fallback_abstains() {
    let mut doc = doc_with_lines(vec![line(
        "line-1",
        vec![glyph("g1", 0, 0, 10, 10, 0.5, false)],
    )]);

    let image = DynamicImage::new_luma8(100, 100);
    let registry = clearocr_app::default_registry();
    let config = RouterConfig {
        accept_threshold: 0.66,
        fallback_engine: None,
    };

    let summary = SelectiveRouter::route(&mut doc, &image, &registry, &config);

    assert_eq!(summary.total_lines, 1);
    assert_eq!(summary.no_fallback_configured, 1);

    let routing = doc.pages[0].routing.as_ref().unwrap();
    assert_eq!(routing[0].reason, RouteReason::NoFallbackConfigured);
    assert_eq!(routing[0].final_state, AcceptanceState::Uncertain);
}

#[test]
fn test_deterministic_routing() {
    let create_doc = || {
        doc_with_lines(vec![
            line("line-1", vec![glyph("g1", 0, 0, 10, 10, 0.9, true)]),
            line("line-2", vec![glyph("g2", 0, 20, 10, 10, 0.5, false)]),
        ])
    };

    let image = DynamicImage::new_luma8(100, 100);
    let registry = clearocr_app::default_registry();
    let config = RouterConfig::default();

    let mut doc1 = create_doc();
    let mut doc2 = create_doc();

    SelectiveRouter::route(&mut doc1, &image, &registry, &config);
    SelectiveRouter::route(&mut doc2, &image, &registry, &config);

    // Same input should produce same routing decisions.
    assert_eq!(doc1.pages[0].routing, doc2.pages[0].routing);
}

#[test]
fn test_line_uncertainty_threshold() {
    // Line with score exactly at threshold should be accepted.
    let mut doc = doc_with_lines(vec![line(
        "line-1",
        vec![glyph("g1", 0, 0, 10, 10, 0.66, true)],
    )]);

    let image = DynamicImage::new_luma8(100, 100);
    let registry = clearocr_app::default_registry();
    let config = RouterConfig {
        accept_threshold: 0.66,
        fallback_engine: None,
    };

    let summary = SelectiveRouter::route(&mut doc, &image, &registry, &config);
    assert_eq!(summary.accepted, 1);

    // Line with score just below threshold should be uncertain.
    let mut doc = doc_with_lines(vec![line(
        "line-1",
        vec![glyph("g1", 0, 0, 10, 10, 0.65, false)],
    )]);

    let summary = SelectiveRouter::route(&mut doc, &image, &registry, &config);
    assert_eq!(summary.no_fallback_configured, 1);
}

#[test]
fn test_empty_line_is_uncertain() {
    let mut doc = doc_with_lines(vec![line("line-1", vec![])]);

    let image = DynamicImage::new_luma8(100, 100);
    let registry = clearocr_app::default_registry();
    let config = RouterConfig::default();

    let summary = SelectiveRouter::route(&mut doc, &image, &registry, &config);
    assert_eq!(summary.no_fallback_configured, 1);
}

#[test]
fn test_fallback_configured_but_unregistered() {
    // When the fallback engine is configured but not registered in the
    // registry, uncertain lines must be marked FallbackUnavailable, not
    // Abstained. Abstained is reserved for "no fallback configured".
    let mut doc = doc_with_lines(vec![line(
        "line-1",
        vec![glyph("g1", 0, 0, 10, 10, 0.5, false)],
    )]);

    let image = DynamicImage::new_luma8(100, 100);
    let registry = clearocr_app::default_registry();

    // Configure a fallback engine that doesn't exist.
    let config = RouterConfig {
        accept_threshold: 0.66,
        fallback_engine: Some("nonexistent-engine".to_owned()),
    };

    let summary = SelectiveRouter::route(&mut doc, &image, &registry, &config);

    assert_eq!(summary.total_lines, 1);
    assert_eq!(summary.fallback_unavailable, 1);
    assert_eq!(summary.abstained, 0);

    let routing = doc.pages[0].routing.as_ref().unwrap();
    assert_eq!(routing[0].reason, RouteReason::FallbackUnavailable);
    assert_eq!(routing[0].final_state, AcceptanceState::Uncertain);
}

#[test]
fn test_fallback_registered_but_recognition_fails() {
    // When the fallback engine is registered but recognition fails, the
    // line must be marked FallbackFailed (engine ran but produced no
    // accepted text), not FallbackUnavailable.
    #[derive(Debug)]
    struct FailingEngine;

    impl clearocr_app::engine::EngineProvider for FailingEngine {
        fn id(&self) -> &'static str {
            "failing-fallback"
        }
        fn version(&self) -> &'static str {
            "0.0.0"
        }
        fn capabilities(&self) -> clearocr_app::engine::EngineCapabilities {
            clearocr_app::engine::EngineCapabilities::default()
        }
        fn recognize(
            &self,
            _request: clearocr_app::engine::EngineRequest<'_>,
        ) -> Result<OcrDocument, clearocr_app::engine::EngineError> {
            Err(clearocr_app::engine::EngineError::Recognition(
                clearocr_core::OcrError::EmptyImage,
            ))
        }
    }

    let mut doc = doc_with_lines(vec![line(
        "line-1",
        vec![glyph("g1", 0, 0, 10, 10, 0.5, false)],
    )]);

    let image = DynamicImage::new_luma8(100, 100);
    let mut registry = clearocr_app::default_registry();
    registry.register(Box::new(FailingEngine));

    let config = RouterConfig {
        accept_threshold: 0.66,
        fallback_engine: Some("failing-fallback".to_owned()),
    };

    let summary = SelectiveRouter::route(&mut doc, &image, &registry, &config);

    assert_eq!(summary.total_lines, 1);
    assert_eq!(summary.fallback_failed, 1);
    assert_eq!(summary.fallback_unavailable, 0);

    let routing = doc.pages[0].routing.as_ref().unwrap();
    assert_eq!(routing[0].reason, RouteReason::FallbackFailed);
    assert_eq!(routing[0].final_state, AcceptanceState::Uncertain);
}

#[test]
#[cfg(feature = "inference")]
fn test_neural_fallback_integration() {
    // Test that the neural engine can be used as a fallback.
    // This test requires the inference feature and model assets.
    // For now, we just verify the engine ID is correct.
    use clearocr_app::neural::NEURAL_ENGINE_ID;

    assert_eq!(NEURAL_ENGINE_ID, "ppocrv6-small-neural");

    // Note: Full integration test requires:
    // 1. Model assets downloaded and available
    // 2. ONNX Runtime library available
    // 3. Registry with neural engine registered
    // This is tested in integration tests with model assets.
}
