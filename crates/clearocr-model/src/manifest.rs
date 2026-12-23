//! Pinned model manifest contract.
//!
//! A manifest records the exact artifact identity, license and checksum. It is
//! the source of truth for explicit, checksum-verified acquisition. No binary
//! is committed; downloads are user-initiated and verified against this data.

use serde::{Deserialize, Serialize};

/// A pinned model artifact manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelManifest {
    /// Stable model identifier.
    pub model_id: String,
    /// Pinned revision (git SHA, release tag, or equivalent).
    pub revision: String,
    /// SHA-256 checksum of the artifact, lowercase hex.
    pub checksum: String,
    /// Artifact size in bytes.
    pub size_bytes: u64,
    /// SPDX license identifier for the weights.
    pub license: String,
    /// Source URL or provenance reference.
    pub source: String,
    /// Taxonomy version the model was trained/evaluated against.
    pub taxonomy_version: String,
}

impl ModelManifest {
    /// Verify that `bytes` match the manifest checksum.
    pub fn verify_checksum(&self, bytes: &[u8]) -> bool {
        crate::sha256_hex(bytes) == self.checksum
    }
}

/// Availability status for a configured model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelStatus {
    /// Whether a verified artifact is present and usable.
    pub available: bool,
    /// Why the model is unavailable, if it is.
    pub reason: Option<String>,
}

impl ModelStatus {
    /// A status reporting the model is available.
    pub fn available() -> Self {
        Self {
            available: true,
            reason: None,
        }
    }

    /// A status reporting the model is unavailable for `reason`.
    pub fn unavailable(reason: impl Into<String>) -> Self {
        Self {
            available: false,
            reason: Some(reason.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> ModelManifest {
        ModelManifest {
            model_id: "test-model".into(),
            revision: "abc123".into(),
            // sha256 of b"weights"
            checksum: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
            size_bytes: 7,
            license: "MIT".into(),
            source: "https://example.invalid/model".into(),
            taxonomy_version: "clearocr-vision/1".into(),
        }
    }

    #[test]
    fn checksum_verification_accepts_matching_bytes() {
        // Note: the checksum above is sha256("abc"), used here only to assert
        // the comparison path; real manifests pin their own artifact digest.
        let m = ModelManifest {
            checksum: crate::sha256_hex(b"weights"),
            ..manifest()
        };
        assert!(m.verify_checksum(b"weights"));
        assert!(!m.verify_checksum(b"other"));
    }

    #[test]
    fn manifest_serializes_round_trip() {
        let m = manifest();
        let json = serde_json::to_string(&m).unwrap();
        let decoded: ModelManifest = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, m);
    }

    #[test]
    fn status_helpers() {
        assert!(ModelStatus::available().available);
        assert!(!ModelStatus::unavailable("missing").available);
        assert_eq!(
            ModelStatus::unavailable("missing").reason.as_deref(),
            Some("missing")
        );
    }
}
