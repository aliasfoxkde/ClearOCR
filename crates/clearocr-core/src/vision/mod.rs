#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::assert_is_empty,
    clippy::redundant_closure_for_method_calls,
    clippy::similar_names
)]
//! Image-understanding contracts and deterministic analysis.
//!
//! This module is model-agnostic. It defines the taxonomy, metadata, quality
//! diagnostics, attribute tags and result contracts shared by every adapter.
//! Learned classification lives behind the optional model boundary
//! (`clearocr-model`) and is disabled by default.

pub mod analysis;
pub mod annotations;
pub mod classify;
pub mod diagnostics;
pub mod metadata;
pub mod metrics;
pub mod ocr_manifest;
pub mod taxonomy;

pub use analysis::{
    CalibrationStatus, ImageAnalysis, ModelProvenance, PredictedLabel, PredictionSource,
    UserAnnotation,
};
pub use annotations::{
    export_annotations, import_annotations, validate_annotation, validate_annotations,
    AnnotationError, AnnotationRecord, MAX_NOTE_CHARS,
};
pub use classify::deterministic_tags;
pub use diagnostics::{compute as compute_diagnostics, QualityDiagnostics};
pub use metadata::{extract as extract_metadata, sniff_format, ImageMetadata};
pub use metrics::{evaluate as evaluate_metrics, ClassCounts, Metrics, Sample};
pub use ocr_manifest::{
    validate_ocr_manifest, verify_ocr_manifest_item, ManifestError, OCR_CORPUS_SCHEMA_VERSION,
    SPLITS,
};
pub use taxonomy::{
    is_known_label, label_by_id, TaxonomyLabel, LABELS, TAXONOMY_VERSION, UNKNOWN_LABEL_ID,
};
