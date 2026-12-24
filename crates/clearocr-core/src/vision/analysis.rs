//! Result contracts for image understanding.
//!
//! These types are model-agnostic: no model-specific type leaks into the
//! shared domain. Predictions, deterministic tags and user annotations live in
//! separate collections so a user edit can never rewrite a model output.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Where a label came from. Kept distinct so provenance is never ambiguous.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PredictionSource {
    /// Derived from deterministic image analysis (no learned weights).
    Deterministic,
    /// Produced by an optional learned model.
    Model,
    /// Authored by the user.
    User,
}

/// Whether a raw score may be interpreted as a probability.
///
/// An uncalibrated score is a routing signal only and must never be presented
/// as a calibrated probability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CalibrationStatus {
    /// Model has not been calibrated on a held-out corpus.
    Uncalibrated,
    /// Model calibration is complete and confidence is meaningful.
    Calibrated,
}

/// Provenance for a learned prediction. Absent for deterministic/user labels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ModelProvenance {
    /// Stable model identifier.
    pub model_id: String,
    /// Pinned revision of the model artifact.
    pub revision: String,
    /// SHA-256 checksum of the verified artifact.
    pub checksum: String,
    /// Runtime/inference version that produced the prediction.
    pub runtime_version: String,
}

/// A single predicted image-level label.
///
/// `score` is the raw model/analysis score; `accepted` records the separate
/// threshold decision. The two are intentionally distinct.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct PredictedLabel {
    /// Stable taxonomy label ID (see [`super::taxonomy`]).
    pub label_id: String,
    /// Raw score in `[0, 1]`; not a probability unless `calibration` says so.
    pub score: f32,
    /// Whether the label passed the acceptance threshold.
    pub accepted: bool,
    /// Origin of the label.
    pub source: PredictionSource,
    /// Calibration status of `score`.
    pub calibration: CalibrationStatus,
    /// Model provenance; present only for `source == Model`.
    pub provenance: Option<ModelProvenance>,
    /// Optional evidence references (metadata keys, region IDs). Never image
    /// content or OCR text.
    pub evidence: Vec<String>,
}

impl PredictedLabel {
    /// Build a deterministic label with no provenance and uncalibrated score.
    pub fn deterministic(label_id: impl Into<String>, score: f32, accepted: bool) -> Self {
        Self {
            label_id: label_id.into(),
            score,
            accepted,
            source: PredictionSource::Deterministic,
            calibration: CalibrationStatus::Uncalibrated,
            provenance: None,
            evidence: Vec::new(),
        }
    }

    /// Build a model label carrying provenance.
    pub fn model(
        label_id: impl Into<String>,
        score: f32,
        accepted: bool,
        provenance: ModelProvenance,
    ) -> Self {
        Self {
            label_id: label_id.into(),
            score,
            accepted,
            source: PredictionSource::Model,
            calibration: CalibrationStatus::Uncalibrated,
            provenance: Some(provenance),
            evidence: Vec::new(),
        }
    }
}

/// A user-authored annotation. Stored separately from predictions and never
/// merged into them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct UserAnnotation {
    /// Stable taxonomy label ID chosen by the user.
    pub label_id: String,
    /// Optional free-text note authored by the user.
    pub note: Option<String>,
}

/// The full image-understanding result for one input.
///
/// `predictions` and `user_annotations` are separate collections. `abstained`
/// is true when no label was accepted, which is a successful outcome, not an
/// error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ImageAnalysis {
    /// Deterministic image metadata.
    pub metadata: super::metadata::ImageMetadata,
    /// Deterministic quality diagnostics.
    pub diagnostics: super::diagnostics::QualityDiagnostics,
    /// Deterministic attribute tags (e.g. `grayscale`, `landscape`). These are
    /// facts derived from metadata/diagnostics, kept separate from taxonomy
    /// predictions and user annotations.
    pub tags: Vec<String>,
    /// Multi-label predictions (deterministic and/or model). May be empty.
    pub predictions: Vec<PredictedLabel>,
    /// User-authored annotations. May be empty. Never rewritten by analysis.
    pub user_annotations: Vec<UserAnnotation>,
    /// Taxonomy version used to interpret `predictions`.
    pub taxonomy_version: String,
    /// Application/runtime version that produced the analysis.
    pub runtime_version: String,
    /// Human-readable limitations and caveats. Never empty for honest builds.
    pub limitations: Vec<String>,
}

impl ImageAnalysis {
    /// Whether the analysis abstained (no accepted prediction).
    pub fn abstained(&self) -> bool {
        !self.predictions.iter().any(|label| label.accepted)
    }

    /// Accepted predictions only, in stable order.
    pub fn accepted_labels(&self) -> impl Iterator<Item = &PredictedLabel> {
        self.predictions.iter().filter(|label| label.accepted)
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::assert_is_empty,
    clippy::redundant_closure_for_method_calls
)]
mod tests {
    use super::*;
    use crate::vision::diagnostics::QualityDiagnostics;
    use crate::vision::metadata::ImageMetadata;

    fn sample_metadata() -> ImageMetadata {
        ImageMetadata {
            width: 100,
            height: 50,
            format: Some("png".into()),
            color_mode: "luma8".into(),
            has_alpha: false,
            orientation: None,
        }
    }

    fn sample_diagnostics() -> QualityDiagnostics {
        QualityDiagnostics {
            brightness: 128.0,
            contrast: 64.0,
            sharpness: 10.0,
            clipping_ratio: 0.0,
            skew_degrees: None,
            text_scale: None,
        }
    }

    #[test]
    fn deterministic_label_has_no_provenance() {
        let label = PredictedLabel::deterministic("image.photo", 0.5, true);
        assert_eq!(label.source, PredictionSource::Deterministic);
        assert!(label.provenance.is_none());
        assert_eq!(label.calibration, CalibrationStatus::Uncalibrated);
    }

    #[test]
    fn model_label_carries_provenance() {
        let provenance = ModelProvenance {
            model_id: "m".into(),
            revision: "r".into(),
            checksum: "c".into(),
            runtime_version: "v".into(),
        };
        let label = PredictedLabel::model("document.receipt", 0.9, true, provenance);
        assert_eq!(label.source, PredictionSource::Model);
        assert!(label.provenance.is_some());
    }

    #[test]
    fn abstention_is_no_accepted_prediction() {
        let analysis = ImageAnalysis {
            metadata: sample_metadata(),
            diagnostics: sample_diagnostics(),
            tags: Vec::new(),
            predictions: vec![PredictedLabel::deterministic("unknown", 0.1, false)],
            user_annotations: Vec::new(),
            taxonomy_version: crate::vision::taxonomy::TAXONOMY_VERSION.into(),
            runtime_version: "test".into(),
            limitations: vec!["experimental".into()],
        };
        assert!(analysis.abstained());
        assert_eq!(analysis.accepted_labels().count(), 0);
    }

    #[test]
    fn serialization_round_trip() {
        let analysis = ImageAnalysis {
            metadata: sample_metadata(),
            diagnostics: sample_diagnostics(),
            tags: Vec::new(),
            predictions: vec![PredictedLabel::deterministic("image.photo", 0.7, true)],
            user_annotations: vec![UserAnnotation {
                label_id: "document.receipt".into(),
                note: Some("looks like a receipt".into()),
            }],
            taxonomy_version: crate::vision::taxonomy::TAXONOMY_VERSION.into(),
            runtime_version: "test".into(),
            limitations: vec!["experimental".into()],
        };
        let json = serde_json::to_string(&analysis).unwrap();
        let decoded: ImageAnalysis = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, analysis);
    }

    #[test]
    fn predictions_and_annotations_are_separate() {
        let analysis = ImageAnalysis {
            metadata: sample_metadata(),
            diagnostics: sample_diagnostics(),
            tags: Vec::new(),
            predictions: vec![PredictedLabel::deterministic("image.photo", 0.7, true)],
            user_annotations: vec![UserAnnotation {
                label_id: "document.invoice".into(),
                note: None,
            }],
            taxonomy_version: crate::vision::taxonomy::TAXONOMY_VERSION.into(),
            runtime_version: "test".into(),
            limitations: vec![],
        };
        // Mutating user annotations must not touch predictions.
        let mut edited = analysis.clone();
        edited.user_annotations.clear();
        assert_eq!(edited.predictions.len(), 1);
        assert_eq!(analysis.user_annotations.len(), 1);
    }
}
