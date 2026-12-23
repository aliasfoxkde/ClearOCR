//! Shared application workflow used by all ClearOCR adapters.

use clearocr_core::{decode_image, recognize, OcrError, OcrOptions, OcrResult};
use thiserror::Error;

/// Stateless application service. Large image buffers remain local to a call.
#[derive(Debug, Clone)]
pub struct OcrService {
    options: OcrOptions,
}

impl OcrService {
    pub fn new(options: OcrOptions) -> Self {
        Self { options }
    }

    /// Decode bounded image bytes and run the configured OCR engine.
    pub fn recognize_bytes(&self, bytes: &[u8]) -> Result<OcrResult, OcrServiceError> {
        let image = decode_image(bytes).map_err(OcrServiceError::Decode)?;
        recognize(&image, &self.options).map_err(OcrServiceError::Recognition)
    }
}

impl Default for OcrService {
    fn default() -> Self {
        Self::new(OcrOptions::default())
    }
}

#[derive(Debug, Error)]
pub enum OcrServiceError {
    #[error("image decoding failed: {0}")]
    Decode(#[from] clearocr_core::ImageDecodeError),
    #[error("recognition failed: {0}")]
    Recognition(#[from] OcrError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobStatus {
    Queued,
    Decoding,
    Recognizing,
    Completed,
    Failed,
    Cancelled,
}

impl JobStatus {
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobEvent {
    Started,
    InputDecoded,
    RecognitionCompleted,
    Failed { reason: String },
    CancelRequested,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobState {
    pub status: JobStatus,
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

#[derive(Debug, Error, PartialEq, Eq)]
#[error("invalid job transition: {status:?} + {event:?}")]
pub struct InvalidTransition {
    status: JobStatus,
    event: JobEvent,
}

/// Pure reducer: identical state/event inputs always yield identical outputs.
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
        assert!(result.text.is_empty());
    }
}
