//! User-annotation contract (VIS-010).
//!
//! User-authored labels are stored and exported separately from model
//! predictions and deterministic tags. This module defines validation, export
//! and import so adapters share one contract. Importing never mutates
//! predictions; malformed input is rejected with a typed error.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::taxonomy::is_known_label;
use super::UserAnnotation;

/// Maximum length of a user annotation note, in characters.
pub const MAX_NOTE_CHARS: usize = 500;

/// Errors surfaced when validating or importing user annotations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AnnotationError {
    /// The annotation label is not in the known taxonomy.
    #[error("annotation label '{0}' is not a known taxonomy label")]
    UnknownLabel(String),
    /// The annotation note exceeds the maximum allowed length.
    #[error("annotation note exceeds {MAX_NOTE_CHARS} characters")]
    NoteTooLong,
    /// The same label appears more than once in the annotation set.
    #[error("duplicate annotation label '{0}'")]
    DuplicateLabel(String),
    /// The annotation payload could not be parsed as valid JSON.
    #[error("annotation payload is not valid JSON: {0}")]
    Malformed(String),
}

/// Validate a single user annotation against the taxonomy.
///
/// Returns the normalized annotation. The label must be a known taxonomy ID;
/// the note is optional and length-bounded.
///
/// # Errors
///
/// Returns [`AnnotationError`] if the label is unknown or the note is too long.
pub fn validate_annotation(
    label_id: &str,
    note: Option<String>,
) -> Result<UserAnnotation, AnnotationError> {
    if !is_known_label(label_id) {
        return Err(AnnotationError::UnknownLabel(label_id.to_string()));
    }
    if let Some(note) = &note {
        if note.chars().count() > MAX_NOTE_CHARS {
            return Err(AnnotationError::NoteTooLong);
        }
    }
    Ok(UserAnnotation {
        label_id: label_id.to_string(),
        note,
    })
}

/// Validate a set of annotations: each label known, no duplicates.
///
/// # Errors
///
/// Returns [`AnnotationError`] if any annotation is invalid or duplicates exist.
pub fn validate_annotations(annotations: &[UserAnnotation]) -> Result<(), AnnotationError> {
    let mut seen = std::collections::BTreeSet::new();
    for annotation in annotations {
        if !is_known_label(&annotation.label_id) {
            return Err(AnnotationError::UnknownLabel(annotation.label_id.clone()));
        }
        if let Some(note) = &annotation.note {
            if note.chars().count() > MAX_NOTE_CHARS {
                return Err(AnnotationError::NoteTooLong);
            }
        }
        if !seen.insert(annotation.label_id.clone()) {
            return Err(AnnotationError::DuplicateLabel(annotation.label_id.clone()));
        }
    }
    Ok(())
}

/// A serializable user annotation for export/import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnotationRecord {
    /// Taxonomy label ID.
    pub label_id: String,
    /// Optional free-text note.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl From<&UserAnnotation> for AnnotationRecord {
    fn from(value: &UserAnnotation) -> Self {
        Self {
            label_id: value.label_id.clone(),
            note: value.note.clone(),
        }
    }
}

impl From<AnnotationRecord> for UserAnnotation {
    fn from(value: AnnotationRecord) -> Self {
        Self {
            label_id: value.label_id,
            note: value.note,
        }
    }
}

/// Export user annotations as a stable JSON array.
///
/// Order follows the input; the output is deterministic for a given input.
pub fn export_annotations(annotations: &[UserAnnotation]) -> String {
    let records: Vec<AnnotationRecord> = annotations.iter().map(Into::into).collect();
    serde_json::to_string_pretty(&records).unwrap_or_else(|_| "[]".to_string())
}

/// Import user annotations from a JSON array, validating each record.
///
/// Rejects malformed JSON, unknown labels, oversized notes and duplicates.
/// Never mutates or merges with predictions.
///
/// # Errors
///
/// Returns [`AnnotationError`] if the JSON is malformed or any annotation fails validation.
pub fn import_annotations(json: &str) -> Result<Vec<UserAnnotation>, AnnotationError> {
    let records: Vec<AnnotationRecord> =
        serde_json::from_str(json).map_err(|e| AnnotationError::Malformed(e.to_string()))?;
    let annotations: Vec<UserAnnotation> = records.into_iter().map(Into::into).collect();
    validate_annotations(&annotations)?;
    Ok(annotations)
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

    #[test]
    fn validate_accepts_known_label() {
        let annotation = validate_annotation("document.receipt", Some("mine".into())).unwrap();
        assert_eq!(annotation.label_id, "document.receipt");
    }

    #[test]
    fn validate_rejects_unknown_label() {
        assert!(matches!(
            validate_annotation("not.a.label", None),
            Err(AnnotationError::UnknownLabel(_))
        ));
    }

    #[test]
    fn validate_rejects_oversized_note() {
        let note = "x".repeat(MAX_NOTE_CHARS + 1);
        assert!(matches!(
            validate_annotation("document.receipt", Some(note)),
            Err(AnnotationError::NoteTooLong)
        ));
    }

    #[test]
    fn export_import_round_trips() {
        let annotations = vec![
            UserAnnotation {
                label_id: "document.receipt".into(),
                note: Some("first".into()),
            },
            UserAnnotation {
                label_id: "image.photo".into(),
                note: None,
            },
        ];
        let json = export_annotations(&annotations);
        let imported = import_annotations(&json).unwrap();
        assert_eq!(imported, annotations);
    }

    #[test]
    fn import_rejects_malformed_json() {
        assert!(matches!(
            import_annotations("not json"),
            Err(AnnotationError::Malformed(_))
        ));
    }

    #[test]
    fn import_rejects_unknown_label() {
        let json = r#"[{"label_id":"bogus.label"}]"#;
        assert!(matches!(
            import_annotations(json),
            Err(AnnotationError::UnknownLabel(_))
        ));
    }

    #[test]
    fn import_rejects_duplicates() {
        let json = r#"[{"label_id":"document.receipt"},{"label_id":"document.receipt"}]"#;
        assert!(matches!(
            import_annotations(json),
            Err(AnnotationError::DuplicateLabel(_))
        ));
    }

    #[test]
    fn import_rejects_oversized_note() {
        let note = "x".repeat(MAX_NOTE_CHARS + 1);
        let json = format!(r#"[{{"label_id":"document.receipt","note":"{note}"}}]"#);
        assert!(matches!(
            import_annotations(&json),
            Err(AnnotationError::NoteTooLong)
        ));
    }

    #[test]
    fn export_is_deterministic() {
        let annotations = vec![UserAnnotation {
            label_id: "document.receipt".into(),
            note: None,
        }];
        assert_eq!(
            export_annotations(&annotations),
            export_annotations(&annotations)
        );
    }
}
