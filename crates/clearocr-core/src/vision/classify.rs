//! Deterministic attribute tagging.
//!
//! These tags are *facts* derived from metadata and diagnostics (color mode,
//! orientation, contrast, sharpness). They are deliberately **not** semantic
//! document-type predictions: a deterministic pass cannot honestly identify
//! receipts, invoices or forms without learned weights, so it never claims to.
//! Semantic classification is the optional model path (see `clearocr-model`).

use super::diagnostics::QualityDiagnostics;
use super::metadata::ImageMetadata;

/// Derive deterministic attribute tags from metadata and diagnostics.
///
/// The returned tags are stable, ordered and free of learned inference.
pub fn deterministic_tags(
    metadata: &ImageMetadata,
    diagnostics: &QualityDiagnostics,
) -> Vec<String> {
    let mut tags = Vec::new();

    // Color mode.
    if metadata.has_alpha {
        tags.push("alpha".to_string());
    }
    if metadata.color_mode.starts_with("luma") {
        tags.push("grayscale".to_string());
    } else if metadata.color_mode.starts_with("rgb") {
        tags.push("color".to_string());
    }

    // Orientation category.
    if metadata.is_landscape() {
        tags.push("landscape".to_string());
    } else if metadata.is_portrait() {
        tags.push("portrait".to_string());
    } else {
        tags.push("square".to_string());
    }

    // Contrast category (thresholds are advisory, not calibrated).
    if diagnostics.contrast >= 60.0 {
        tags.push("high-contrast".to_string());
    } else if diagnostics.contrast <= 20.0 {
        tags.push("low-contrast".to_string());
    }

    // Sharpness category.
    if diagnostics.sharpness >= 500.0 {
        tags.push("sharp".to_string());
    } else if diagnostics.sharpness <= 50.0 {
        tags.push("blurry".to_string());
    }

    tags
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metadata(color_mode: &str, has_alpha: bool, width: u32, height: u32) -> ImageMetadata {
        ImageMetadata {
            width,
            height,
            format: None,
            color_mode: color_mode.into(),
            has_alpha,
            orientation: None,
        }
    }

    fn diagnostics(contrast: f32, sharpness: f32) -> QualityDiagnostics {
        QualityDiagnostics {
            brightness: 128.0,
            contrast,
            sharpness,
            clipping_ratio: 0.0,
            skew_degrees: None,
            text_scale: None,
        }
    }

    #[test]
    fn tags_grayscale_landscape() {
        let tags = deterministic_tags(
            &metadata("luma8", false, 100, 50),
            &diagnostics(30.0, 100.0),
        );
        assert!(tags.contains(&"grayscale".to_string()));
        assert!(tags.contains(&"landscape".to_string()));
    }

    #[test]
    fn tags_color_portrait_with_alpha() {
        let tags = deterministic_tags(&metadata("rgba8", true, 50, 100), &diagnostics(30.0, 100.0));
        assert!(tags.contains(&"color".to_string()));
        assert!(tags.contains(&"portrait".to_string()));
        assert!(tags.contains(&"alpha".to_string()));
    }

    #[test]
    fn tags_contrast_and_sharpness_categories() {
        let high = deterministic_tags(&metadata("luma8", false, 10, 10), &diagnostics(80.0, 900.0));
        assert!(high.contains(&"high-contrast".to_string()));
        assert!(high.contains(&"sharp".to_string()));

        let low = deterministic_tags(&metadata("luma8", false, 10, 10), &diagnostics(10.0, 10.0));
        assert!(low.contains(&"low-contrast".to_string()));
        assert!(low.contains(&"blurry".to_string()));
    }

    #[test]
    fn tags_are_deterministic() {
        let m = metadata("luma8", false, 100, 50);
        let d = diagnostics(30.0, 100.0);
        assert_eq!(deterministic_tags(&m, &d), deterministic_tags(&m, &d));
    }

    #[test]
    fn never_claims_semantic_document_types() {
        // The deterministic pass must not fabricate document-type labels.
        let tags = deterministic_tags(
            &metadata("luma8", false, 100, 50),
            &diagnostics(80.0, 900.0),
        );
        for tag in &tags {
            assert!(
                !tag.starts_with("document."),
                "unexpected semantic tag: {tag}"
            );
            assert!(!tag.starts_with("image."), "unexpected semantic tag: {tag}");
        }
    }
}
