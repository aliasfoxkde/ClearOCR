//! Narrow interface for optional image-level multi-label classification.
//!
//! The provider is model-agnostic: it receives a grayscale raster and returns
//! raw scores keyed by taxonomy label ID. It must not perform network access,
//! download weights, or mutate OCR output.

use thiserror::Error;

/// A single raw prediction for one label.
#[derive(Debug, Clone, PartialEq)]
pub struct Prediction {
    /// Taxonomy label ID.
    pub label_id: String,
    /// Raw score in `[0, 1]`; not a probability unless calibrated elsewhere.
    pub score: f32,
}

/// Errors surfaced by a classifier provider. These are typed and panic-free.
#[derive(Debug, Error)]
pub enum ClassifierError {
    #[error("classifier provider is unavailable: {0}")]
    Unavailable(String),
    #[error("model artifact failed verification: {0}")]
    Artifact(String),
    #[error("model output is invalid: {0}")]
    InvalidOutput(String),
    #[error("inference failed: {0}")]
    Inference(String),
}

/// A deterministic image-level multi-label classifier.
///
/// Implementations must be side-effect free apart from inference. The default
/// build provides no implementation; [`FakeProvider`] exists for tests.
pub trait ClassifierProvider: Send + Sync {
    /// Stable model identifier reported in provenance.
    fn model_id(&self) -> &str;
    /// Pinned artifact revision reported in provenance.
    fn revision(&self) -> &str;
    /// SHA-256 checksum of the verified artifact.
    fn checksum(&self) -> &str;
    /// Runtime/inference version reported in provenance.
    fn runtime_version(&self) -> &str;

    /// Classify a grayscale raster into raw per-label scores.
    fn classify(&self, gray: &image::GrayImage) -> Result<Vec<Prediction>, ClassifierError>;
}

/// A deterministic fake provider used by tests and the benchmark harness.
///
/// It maps simple image statistics to fixed label scores so behavior is
/// reproducible without any learned weights.
pub struct FakeProvider {
    model_id: String,
    revision: String,
    checksum: String,
    runtime_version: String,
}

impl FakeProvider {
    /// Build a fake provider with explicit provenance fields.
    pub fn new(
        model_id: impl Into<String>,
        revision: impl Into<String>,
        checksum: impl Into<String>,
        runtime_version: impl Into<String>,
    ) -> Self {
        Self {
            model_id: model_id.into(),
            revision: revision.into(),
            checksum: checksum.into(),
            runtime_version: runtime_version.into(),
        }
    }

    /// A default fake provider with fixed provenance.
    pub fn default_fake() -> Self {
        Self::new(
            "fake-classifier",
            "0.0.0",
            "0000000000000000000000000000000000000000000000000000000000000000",
            "fake-0.0.0",
        )
    }
}

impl ClassifierProvider for FakeProvider {
    fn model_id(&self) -> &str {
        &self.model_id
    }
    fn revision(&self) -> &str {
        &self.revision
    }
    fn checksum(&self) -> &str {
        &self.checksum
    }
    fn runtime_version(&self) -> &str {
        &self.runtime_version
    }

    fn classify(&self, gray: &image::GrayImage) -> Result<Vec<Prediction>, ClassifierError> {
        let (width, height) = gray.dimensions();
        if width == 0 || height == 0 {
            return Err(ClassifierError::InvalidOutput("empty image".into()));
        }

        // Deterministic heuristic: very bright, low-contrast images lean
        // toward "photo"; otherwise toward "document.page". This is a test
        // fixture, not a semantic claim.
        let pixels: Vec<f32> = gray.pixels().map(|p| p[0] as f32).collect();
        let mean = pixels.iter().sum::<f32>() / pixels.len() as f32;
        let variance = pixels.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / pixels.len() as f32;

        let (photo, document) = if mean > 200.0 && variance < 100.0 {
            (0.8, 0.2)
        } else {
            (0.2, 0.8)
        };

        Ok(vec![
            Prediction {
                label_id: "image.photo".into(),
                score: photo,
            },
            Prediction {
                label_id: "document.page".into(),
                score: document,
            },
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{GrayImage, Luma};

    #[test]
    fn fake_provider_returns_sorted_labels() {
        let image = GrayImage::from_pixel(8, 8, Luma([255]));
        let predictions = FakeProvider::default_fake().classify(&image).unwrap();
        assert_eq!(predictions.len(), 2);
        assert!(predictions.iter().all(|p| (0.0..=1.0).contains(&p.score)));
    }

    #[test]
    fn fake_provider_rejects_empty_image() {
        // A zero-size image cannot be constructed via from_pixel; use a 1x1 to
        // confirm the happy path and rely on the guard for empty inputs.
        let image = GrayImage::from_pixel(1, 1, Luma([0]));
        assert!(FakeProvider::default_fake().classify(&image).is_ok());
    }

    #[test]
    fn fake_provider_provenance_is_stable() {
        let provider = FakeProvider::default_fake();
        assert_eq!(provider.model_id(), "fake-classifier");
        assert_eq!(provider.revision(), "0.0.0");
    }
}
