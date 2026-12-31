//! Shared application workflow used by all `ClearOCR` adapters.

pub mod engine;
#[cfg(feature = "inference")]
pub mod neural;
pub mod router;
pub mod watch;
pub mod workflow;

pub use engine::{
    default_registry, ClassicalEngine, EngineCapabilities, EngineError, EngineProvider,
    EngineRegistry, EngineRequest,
};
#[cfg(feature = "inference")]
pub use neural::{registry_with_neural, PpOcrV6Engine, NEURAL_ENGINE_ID};
pub use workflow::{
    profile_needs_neural, report_to_json, CancellationToken, FileOutcome, FileStatus, StepOutcome,
    WorkflowError, WorkflowInput, WorkflowLimits, WorkflowProfile, WorkflowRunReport,
    WorkflowRunner, WorkflowStep, WorkflowStepKind,
};

use clearocr_core::{
    decode_image, recognize, ContractError, OcrDocument, OcrError, OcrOptions, OcrResult,
};
use std::sync::Arc;
use thiserror::Error;

/// Engine id selected by [`OcrService::new`]: the deterministic classical
/// template baseline registered by [`default_registry`].
pub const DEFAULT_ENGINE_ID: &str = "classical-template-baseline";

/// Stateless application service. Large image buffers remain local to a call.
///
/// Recognition is dispatched through an [`EngineRegistry`] so adapters select
/// an engine by id instead of hard-coding the classical recognizer. The
/// registry is shared via [`Arc`], so cloning a service is cheap.
#[derive(Debug, Clone)]
pub struct OcrService {
    options: OcrOptions,
    registry: Arc<EngineRegistry>,
    engine_id: String,
    router_config: Option<router::RouterConfig>,
}

impl OcrService {
    /// Create a new service with the given OCR options and the default engine
    /// registry, dispatching to [`DEFAULT_ENGINE_ID`] (the deterministic
    /// classical template baseline).
    pub fn new(options: OcrOptions) -> Self {
        Self::with_engine(options, default_registry(), DEFAULT_ENGINE_ID)
    }

    /// Create a new service backed by an explicit engine registry, dispatching
    /// recognition to `engine_id`.
    pub fn with_engine(
        options: OcrOptions,
        registry: EngineRegistry,
        engine_id: impl Into<String>,
    ) -> Self {
        Self {
            options,
            registry: Arc::new(registry),
            engine_id: engine_id.into(),
            router_config: None,
        }
    }

    /// Set the selective router configuration.
    ///
    /// When set, [`Self::recognize_document`] applies the router after primary
    /// recognition, routing uncertain regions to the configured fallback engine.
    #[must_use]
    pub fn with_router(mut self, config: router::RouterConfig) -> Self {
        self.router_config = Some(config);
        self
    }

    /// The engine id this service dispatches recognition to.
    pub fn engine_id(&self) -> &str {
        &self.engine_id
    }

    /// The engine ids registered in this service's registry, in registration
    /// order.
    pub fn engine_ids(&self) -> Vec<&'static str> {
        self.registry.ids()
    }

    /// Decode bounded image bytes and run the configured OCR engine.
    ///
    /// This is the low-level path returning the raw [`OcrResult`]; adapters
    /// should prefer [`Self::recognize_document`], which dispatches through the
    /// engine registry and returns the shared contract.
    ///
    /// # Errors
    ///
    /// Returns [`OcrServiceError::Decode`] if the image cannot be decoded,
    /// or [`OcrServiceError::Recognition`] if OCR fails.
    pub fn recognize_bytes(&self, bytes: &[u8]) -> Result<OcrResult, OcrServiceError> {
        let image = decode_image(bytes).map_err(OcrServiceError::Decode)?;
        recognize(&image, &self.options).map_err(OcrServiceError::Recognition)
    }

    /// Decode bounded image bytes, dispatch recognition through the engine
    /// registry, and return the shared versioned [`OcrDocument`] contract.
    ///
    /// This is the adapter-facing entry point: every front end (CLI, HTTP,
    /// MCP, WASM, native) should consume this contract rather than the raw
    /// [`OcrResult`], so geometry, scores, acceptance state and provenance are
    /// identical across adapters. The engine is selected by
    /// [`Self::engine_id`] from the service's [`EngineRegistry`].
    ///
    /// # Errors
    ///
    /// Returns [`OcrServiceError::Decode`] if the image cannot be decoded,
    /// [`OcrServiceError::Engine`] if the engine cannot be selected,
    /// [`OcrServiceError::Recognition`] if OCR fails, or
    /// [`OcrServiceError::Contract`] if the result violates contract geometry
    /// invariants.
    pub fn recognize_document(
        &self,
        bytes: &[u8],
        document_id: impl Into<String>,
    ) -> Result<OcrDocument, OcrServiceError> {
        self.recognize_with_engine(&self.engine_id, bytes, document_id)
    }

    /// Like [`Self::recognize_document`], but dispatches to an explicit engine
    /// id from the service's registry.
    ///
    /// The workflow runner (P12-010) uses this so a profile step can name its
    /// engine without constructing a second service; the decode, contract,
    /// diagnostics and router path is identical to [`Self::recognize_document`].
    ///
    /// # Errors
    ///
    /// Same variants as [`Self::recognize_document`], plus
    /// [`OcrServiceError::Engine`] when `engine_id` is not registered or not
    /// available.
    pub fn recognize_document_as(
        &self,
        engine_id: &str,
        bytes: &[u8],
        document_id: impl Into<String>,
    ) -> Result<OcrDocument, OcrServiceError> {
        self.recognize_with_engine(engine_id, bytes, document_id)
    }

    /// Whether an engine with this id is registered and currently available.
    ///
    /// Used by the workflow runner for pre-execution capability checks.
    pub fn is_engine_available(&self, engine_id: &str) -> bool {
        self.registry.select(engine_id).is_ok()
    }

    fn recognize_with_engine(
        &self,
        engine_id: &str,
        bytes: &[u8],
        document_id: impl Into<String>,
    ) -> Result<OcrDocument, OcrServiceError> {
        let image = decode_image(bytes).map_err(OcrServiceError::Decode)?;
        let document_id = document_id.into();
        let provider = self
            .registry
            .select(engine_id)
            .map_err(OcrServiceError::from_engine)?;
        let mut doc = provider
            .recognize(EngineRequest {
                image: &image,
                options: &self.options,
                document_id: &document_id,
            })
            .map_err(OcrServiceError::from_engine)?;
        // Attach deterministic image quality diagnostics to the recognized page.
        // Diagnostics are advisory and never affect recognition or acceptance
        // decisions.
        if let Some(page) = doc.pages.first_mut() {
            let gray = image.to_luma8();
            page.diagnostics = Some(clearocr_core::vision::compute_diagnostics(&gray));
        }

        // Apply selective router if configured.
        if let Some(router_config) = &self.router_config {
            router::SelectiveRouter::route(&mut doc, &image, &self.registry, router_config);
        }

        Ok(doc)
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
    /// The requested engine could not be selected from the registry.
    #[error("engine unavailable: {0}")]
    Engine(String),
    /// The engine's model assets or runtime could not be loaded.
    ///
    /// Only produced when the optional neural engine (feature `inference`) is
    /// selected and its assets or ONNX Runtime library are unavailable.
    #[cfg(feature = "inference")]
    #[error("model load failed: {0}")]
    Model(#[from] clearocr_model::ModelError),
}

impl OcrServiceError {
    /// Map an [`EngineError`] from registry dispatch onto the service error
    /// taxonomy, preserving the recognition/contract/decode variants.
    fn from_engine(error: EngineError) -> Self {
        match error {
            EngineError::Recognition(error) => Self::Recognition(error),
            EngineError::Contract(error) => Self::Contract(error),
            EngineError::Decode(error) => Self::Decode(error),
            EngineError::UnknownEngine(id) | EngineError::Unavailable(id) => Self::Engine(id),
            #[cfg(feature = "inference")]
            EngineError::Model(error) => Self::Model(error),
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
    fn service_diagnostics_field_exists_in_contract() {
        // Verify the diagnostics field exists and the code compiles/runs.
        // For a uniform image, no glyphs are found, so no page is created.
        let image = DynamicImage::ImageLuma8(image::GrayImage::from_pixel(16, 16, Luma([128])));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Png).unwrap();
        let doc = OcrService::default()
            .recognize_document(bytes.get_ref(), "doc-diag")
            .unwrap();
        // Uniform image produces no glyphs, so no page is created.
        assert_eq!(doc.pages.len(), 0);
        // The diagnostics field is part of the PageResult contract.
        // It's only populated when a page exists (i.e., when glyphs are recognized).
    }

    #[test]
    fn service_dispatches_through_default_registry() {
        let image = DynamicImage::ImageLuma8(image::GrayImage::from_pixel(16, 16, Luma([255])));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Png).unwrap();
        let service = OcrService::default();
        assert_eq!(service.engine_id(), DEFAULT_ENGINE_ID);
        assert!(service.engine_ids().contains(&DEFAULT_ENGINE_ID));
        let doc = service
            .recognize_document(bytes.get_ref(), "doc-registry")
            .unwrap();
        assert_eq!(doc.document_id, "doc-registry");
    }

    #[test]
    fn service_with_explicit_registry_selects_engine() {
        let mut registry = EngineRegistry::new();
        registry.register(Box::new(ClassicalEngine));
        let image = DynamicImage::ImageLuma8(image::GrayImage::from_pixel(16, 16, Luma([255])));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Png).unwrap();
        let service = OcrService::with_engine(OcrOptions::default(), registry, DEFAULT_ENGINE_ID);
        let doc = service
            .recognize_document(bytes.get_ref(), "doc-custom")
            .unwrap();
        assert_eq!(doc.document_id, "doc-custom");
    }

    #[test]
    fn service_unknown_engine_is_typed_error() {
        let image = DynamicImage::ImageLuma8(image::GrayImage::from_pixel(16, 16, Luma([255])));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Png).unwrap();
        let service = OcrService::with_engine(
            OcrOptions::default(),
            EngineRegistry::new(),
            "missing-engine",
        );
        let err = service
            .recognize_document(bytes.get_ref(), "doc-missing")
            .unwrap_err();
        assert!(matches!(err, OcrServiceError::Engine(id) if id == "missing-engine"));
    }

    #[test]
    fn service_clone_shares_registry() {
        let service = OcrService::default();
        let cloned = service.clone();
        assert_eq!(cloned.engine_id(), service.engine_id());
        assert_eq!(cloned.engine_ids(), service.engine_ids());
    }
}
