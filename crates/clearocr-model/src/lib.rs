//! Optional neural backend boundary.
//! No weights, downloader, or inference runtime are bundled.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ModelBackendStatus {
    pub available: bool,
    pub backend: &'static str,
    pub reason: &'static str,
}

pub fn status() -> ModelBackendStatus {
    ModelBackendStatus {
        available: false,
        backend: "onnx",
        reason: "No ONNX runtime or model artifact is configured in this build.",
    }
}
