//! Shared application workflow used by all `ClearOCR` adapters.

pub mod engine;

pub use engine::{
    default_registry, ClassicalEngine, EngineCapabilities, EngineError, EngineProvider,
    EngineRegistry,
};

use clearocr_core::{
    decode_image, recognize, ContractError, OcrDocument, OcrError, OcrOptions, OcrResult,
};
use std::sync::Arc;
use thiserror::Error;

/// Application OCR service. Large image buffers remain local to a call.
#[derive(Debug, Clone)]
pub struct OcrService {
    options: OcrOptions,
    registry: Arc<EngineRegistry>,
    selected_engine: String,
}

impl OcrService {
    /// Create a new service with the given OCR options.
    pub fn new(options: OcrOptions) -> Self {
        Self::with_registry(options, default_registry(), "classical-template-baseline")
    }

    /// Create a service with an explicit provider registry and engine ID.
    ///
    /// Selection is checked on the first recognition request so callers can
    /// assemble registries before optional runtimes are ready.
    pub fn with_registry(
        options: OcrOptions,
        registry: EngineRegistry,
        selected_engine: impl Into<String>,
    ) -> Self {
        Self {
            options,
            registry: Arc::new(registry),
            selected_engine: selected_engine.into(),
        }
    }

    /// Decode bounded image bytes and run the default deterministic engine,
    /// returning the legacy raw result contract.
    ///
    /// Adapters should use [`Self::recognize_document`] for registry-backed
    /// provider selection and the shared versioned contract.
    ///
    /// # Errors
    ///
    /// Returns [`OcrServiceError::Decode`] if the image cannot be decoded,
    /// or [`OcrServiceError::Recognition`] if OCR fails.
    pub fn recognize_bytes(&self, bytes: &[u8]) -> Result<OcrResult, OcrServiceError> {
        let image = decode_image(bytes).map_err(OcrServiceError::Decode)?;
        recognize(&image, &self.options).map_err(OcrServiceError::Recognition)
    }

    /// Decode bounded image bytes, run OCR, and return the shared versioned
    /// [`OcrDocument`] contract.
    ///
    /// This is the adapter-facing entry point: every front end (CLI, HTTP,
    /// MCP, WASM, native) should consume this contract rather than the raw
    /// [`OcrResult`], so geometry, scores, acceptance state and provenance are
    /// identical across adapters.
    ///
    /// # Errors
    ///
    /// Returns [`OcrServiceError::Decode`] if the image cannot be decoded,
    /// [`OcrServiceError::Recognition`] if OCR fails, or
    /// [`OcrServiceError::Contract`] if the result violates contract geometry
    /// invariants.
    pub fn recognize_document(
        &self,
        bytes: &[u8],
        document_id: impl Into<String>,
    ) -> Result<OcrDocument, OcrServiceError> {
        self.registry
            .recognize_bytes(
                &self.selected_engine,
                bytes,
                &self.options,
                &document_id.into(),
            )
            .map_err(OcrServiceError::from)
    }
}

impl Default for OcrService {
    fn default() -> Self {
        Self::new(OcrOptions::default())
    }
}

/// Errors that can occur in the OCR service workflow.
#[derive(Debug, Error)]
pub enum OcrServiceError {
    /// Image decoding failed.
    #[error("image decoding failed: {0}")]
    Decode(#[from] clearocr_core::ImageDecodeError),
    /// OCR recognition failed.
    #[error("recognition failed: {0}")]
    Recognition(#[from] OcrError),
    /// The result violated the shared contract's geometry invariants.
    #[error("contract violation: {0}")]
    Contract(#[from] ContractError),
    /// The configured provider ID is unknown or the provider is unavailable.
    #[error("engine selection failed: {0}")]
    Provider(EngineError),
}

impl From<EngineError> for OcrServiceError {
    fn from(error: EngineError) -> Self {
        match error {
            EngineError::Decode(error) => Self::Decode(error),
            EngineError::Recognition(error) => Self::Recognition(error),
            EngineError::Contract(error) => Self::Contract(error),
            selection_error @ (EngineError::UnknownEngine(_) | EngineError::Unavailable(_)) => {
                Self::Provider(selection_error)
            }
        }
    }
}

/// Status of an OCR job in its lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobStatus {
    /// Job is queued and waiting to start.
    Queued,
    /// Job is decoding the input image.
    Decoding,
    /// Job is running OCR recognition.
    Recognizing,
    /// Job completed successfully.
    Completed,
    /// Job failed with an error.
    Failed,
    /// Job was cancelled by user request.
    Cancelled,
}

impl JobStatus {
    /// Returns `true` if this status represents a terminal state.
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

/// Events that drive OCR job state transitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobEvent {
    /// Job has started processing.
    Started,
    /// Input image has been decoded.
    InputDecoded,
    /// OCR recognition has completed.
    RecognitionCompleted,
    /// Job failed with the given reason.
    Failed {
        /// Human-readable failure description.
        reason: String,
    },
    /// Cancellation has been requested.
    CancelRequested,
}

/// Current state of an OCR job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobState {
    /// Current status of the job.
    pub status: JobStatus,
    /// Reason for failure, if the job failed.
    pub failure_reason: Option<String>,
}

impl Default for JobState {
    fn default() -> Self {
        Self {
            status: JobStatus::Queued,
            failure_reason: None,
        }
    }
}

/// Error returned when an invalid job state transition is attempted.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("invalid job transition: {status:?} + {event:?}")]
pub struct InvalidTransition {
    status: JobStatus,
    event: JobEvent,
}

/// Pure reducer: identical state/event inputs always yield identical outputs.
///
/// # Errors
///
/// Returns [`InvalidTransition`] if the event is not valid for the current state.
pub fn reduce_job(state: &JobState, event: JobEvent) -> Result<JobState, InvalidTransition> {
    let next = match (state.status, event) {
        (JobStatus::Queued, JobEvent::Started) => JobState {
            status: JobStatus::Decoding,
            failure_reason: None,
        },
        (JobStatus::Decoding, JobEvent::InputDecoded) => JobState {
            status: JobStatus::Recognizing,
            failure_reason: None,
        },
        (JobStatus::Recognizing, JobEvent::RecognitionCompleted) => JobState {
            status: JobStatus::Completed,
            failure_reason: None,
        },
        (status, JobEvent::Failed { reason }) if !status.is_terminal() => JobState {
            status: JobStatus::Failed,
            failure_reason: Some(reason),
        },
        (status, JobEvent::CancelRequested) if !status.is_terminal() => JobState {
            status: JobStatus::Cancelled,
            failure_reason: None,
        },
        (status, event) => return Err(InvalidTransition { status, event }),
    };
    Ok(next)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageFormat, Luma};
    use std::io::Cursor;

    #[test]
    fn reducer_accepts_happy_path() {
        let state = reduce_job(&JobState::default(), JobEvent::Started).unwrap();
        let state = reduce_job(&state, JobEvent::InputDecoded).unwrap();
        let state = reduce_job(&state, JobEvent::RecognitionCompleted).unwrap();
        assert_eq!(state.status, JobStatus::Completed);
        assert!(state.status.is_terminal());
    }

    #[test]
    fn reducer_rejects_skipped_stages() {
        assert!(reduce_job(&JobState::default(), JobEvent::RecognitionCompleted).is_err());
    }

    #[test]
    fn terminal_state_rejects_late_events() {
        let state = JobState {
            status: JobStatus::Cancelled,
            failure_reason: None,
        };
        assert!(reduce_job(&state, JobEvent::Started).is_err());
    }

    #[test]
    fn cancel_from_non_terminal_state_succeeds() {
        let state = reduce_job(&JobState::default(), JobEvent::Started).unwrap();
        let state = reduce_job(&state, JobEvent::InputDecoded).unwrap();
        let state = reduce_job(&state, JobEvent::CancelRequested).unwrap();
        assert_eq!(state.status, JobStatus::Cancelled);
        assert!(state.status.is_terminal());
    }

    #[test]
    fn failure_from_non_terminal_state_succeeds() {
        let state = reduce_job(&JobState::default(), JobEvent::Started).unwrap();
        let state = reduce_job(
            &state,
            JobEvent::Failed {
                reason: "boom".into(),
            },
        )
        .unwrap();
        assert_eq!(state.status, JobStatus::Failed);
        assert_eq!(state.failure_reason.as_deref(), Some("boom"));
    }

    #[test]
    fn failure_reason_is_preserved() {
        let state = reduce_job(
            &JobState::default(),
            JobEvent::Failed {
                reason: "decode".into(),
            },
        )
        .unwrap();
        assert_eq!(state.failure_reason.as_deref(), Some("decode"));
    }

    #[test]
    fn service_rejects_malformed_bytes() {
        assert!(matches!(
            OcrService::default().recognize_bytes(b"not an image"),
            Err(OcrServiceError::Decode(_))
        ));
    }

    #[test]
    fn service_accepts_generated_image() {
        let image = DynamicImage::ImageLuma8(image::GrayImage::from_pixel(16, 16, Luma([255])));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Png).unwrap();
        let result = OcrService::default()
            .recognize_bytes(bytes.get_ref())
            .unwrap();
        assert!(!result.accepted);
        assert_eq!(result.text, "");
    }

    #[test]
    fn service_returns_shared_contract_document() {
        let image = DynamicImage::ImageLuma8(image::GrayImage::from_pixel(16, 16, Luma([255])));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Png).unwrap();
        let doc = OcrService::default()
            .recognize_document(bytes.get_ref(), "doc-app")
            .unwrap();
        assert_eq!(doc.document_id, "doc-app");
        assert_eq!(doc.schema_version, clearocr_core::SCHEMA_VERSION);
        assert!(!doc.provenance.engine.calibrated);
    }

    #[test]
    fn service_contract_rejects_malformed_bytes() {
        assert!(matches!(
            OcrService::default().recognize_document(b"not an image", "doc-bad"),
            Err(OcrServiceError::Decode(_))
        ));
    }

    #[test]
    fn document_service_uses_the_configured_registry_provider() {
        let service = OcrService::with_registry(
            OcrOptions::default(),
            EngineRegistry::new(),
            "missing-engine",
        );
        assert!(matches!(
            service.recognize_document(b"not an image", "doc-missing"),
            Err(OcrServiceError::Provider(EngineError::UnknownEngine(id)))
                if id == "missing-engine"
        ));
    }
}
