//! Optional neural backend boundary.
//! No weights, downloader, or inference runtime are bundled.

pub mod acquisition;
pub mod inference;
pub mod postprocess;

use serde::Serialize;
use std::path::Path;
use thiserror::Error;

/// Status of the neural backend availability check.
#[derive(Debug, Clone, Serialize)]
pub struct ModelBackendStatus {
    /// Whether the neural backend is available and ready to use.
    pub available: bool,
    /// Name of the backend (e.g., "onnx").
    pub backend: &'static str,
    /// Human-readable reason if unavailable, or success message.
    pub reason: &'static str,
}

/// Errors that can occur in the neural model backend.
#[derive(Debug, Error)]
pub enum ModelError {
    /// The model directory does not exist.
    #[error("model directory not found: {0}")]
    DirectoryNotFound(String),
    /// A required model file is missing from the directory.
    #[error("required model file missing: {0}")]
    ModelFileMissing(String),
    /// An error occurred during ONNX runtime execution.
    #[error("ONNX runtime error: {0}")]
    Runtime(#[from] ort::Error),
    /// Failed to load the ONNX runtime dynamic library.
    #[error("ONNX runtime load error: {0}")]
    RuntimeLoad(#[from] ort::LoadDynamicError),
    /// The model files are invalid or incompatible.
    #[error("invalid model: {0}")]
    InvalidModel(String),
}

/// Check if neural backend is available with models in the given directory.
pub fn status_with_models(dir: &Path) -> ModelBackendStatus {
    if !dir.exists() {
        return ModelBackendStatus {
            available: false,
            backend: "onnx",
            reason: "Model directory does not exist.",
        };
    }

    let det_path = dir.join("ppocrv6_det.onnx");
    let rec_path = dir.join("ppocrv6_rec.onnx");

    if !det_path.exists() || !rec_path.exists() {
        return ModelBackendStatus {
            available: false,
            backend: "onnx",
            reason: "Required model files (ppocrv6_det.onnx, ppocrv6_rec.onnx) not found.",
        };
    }

    ModelBackendStatus {
        available: true,
        backend: "onnx",
        reason: "PP-OCRv6 Small models found.",
    }
}

/// Default status when no model directory is configured.
pub fn status() -> ModelBackendStatus {
    ModelBackendStatus {
        available: false,
        backend: "onnx",
        reason: "No ONNX runtime or model artifact is configured in this build.",
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::assertions_on_constants,
    clippy::result_large_err
)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn status_reports_unavailable_without_models() {
        let status = status();
        assert!(!status.available);
        assert_eq!(status.backend, "onnx");
    }

    #[test]
    fn status_with_models_detects_missing_directory() {
        let status = status_with_models(Path::new("/nonexistent/path"));
        assert!(!status.available);
        assert!(status.reason.contains("does not exist"));
    }

    #[test]
    fn status_with_models_detects_missing_files() {
        let dir = TempDir::new().unwrap();
        let status = status_with_models(dir.path());
        assert!(!status.available);
        assert!(status.reason.contains("not found"));
    }

    #[test]
    fn status_with_models_detects_present_files() {
        let dir = TempDir::new().unwrap();
        fs::write(dir.path().join("ppocrv6_det.onnx"), b"fake").unwrap();
        fs::write(dir.path().join("ppocrv6_rec.onnx"), b"fake").unwrap();
        let status = status_with_models(dir.path());
        assert!(status.available);
        assert!(status.reason.contains("PP-OCRv6 Small"));
    }
}
