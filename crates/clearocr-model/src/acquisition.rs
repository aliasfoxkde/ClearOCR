//! Model acquisition metadata and integrity verification.
//!
//! This module describes the PP-OCRv6 Small model artifacts and provides the
//! primitives needed to verify a downloaded file's integrity. It deliberately
//! does **not** download anything: model acquisition is an explicit,
//! user-initiated step (see `docs/tasks/P5-model-runtime.md`, MOD-005) and the
//! project must never fetch weights automatically.
//!
//! The download transport itself is not implemented here. When it lands it must
//! use a real HTTP client with timeout, retry, atomic write, and disk quota;
//! until then no placeholder or synthetic file is produced.

use crate::ModelError;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::Path;

/// Model manifest entry with URL and expected SHA256.
#[derive(Debug, Clone)]
pub struct ModelFile {
    /// Name of the file to save (e.g., `ppocrv6_det.onnx`).
    pub filename: String,
    /// Download URL for the model file.
    pub url: String,
    /// Expected SHA256 checksum for integrity verification.
    pub sha256: String,
    /// Expected file size in bytes.
    pub size_bytes: u64,
}

/// PP-OCRv6 Small model manifest.
///
/// Models are from:
/// - <https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx>
/// - <https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx>
///
/// Licenses: Apache 2.0 (detection), Apache 2.0 (recognition).
///
/// The `sha256` fields are empty until the artifacts are pinned from a release;
/// verification is only meaningful once a known-good digest is recorded.
pub fn ppocrv6_small_manifest() -> Vec<ModelFile> {
    vec![
        ModelFile {
            filename: "ppocrv6_det.onnx".to_string(),
            url: "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx/resolve/main/model.onnx".to_string(),
            sha256: String::new(),
            size_bytes: 4_500_000,
        },
        ModelFile {
            filename: "ppocrv6_rec.onnx".to_string(),
            url: "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx/resolve/main/model.onnx".to_string(),
            sha256: String::new(),
            size_bytes: 8_200_000,
        },
        ModelFile {
            filename: "rec.yml".to_string(),
            url: "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx/resolve/main/inference.yml".to_string(),
            sha256: String::new(),
            size_bytes: 100_000,
        },
    ]
}

/// Compute the SHA256 hash of a file as lowercase hex.
///
/// # Errors
///
/// Returns [`ModelError::DirectoryNotFound`] if the file cannot be opened or read.
pub fn compute_sha256(path: &Path) -> Result<String, ModelError> {
    let mut file = fs::File::open(path).map_err(|e| {
        ModelError::DirectoryNotFound(format!("Failed to open {}: {}", path.display(), e))
    })?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 8192];

    loop {
        let bytes_read = file.read(&mut buffer).map_err(|e| {
            ModelError::DirectoryNotFound(format!("Failed to read {}: {}", path.display(), e))
        })?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    Ok(format!("{:x}", hasher.finalize()))
}

/// Verify that a local file matches the manifest entry's expected SHA256.
///
/// Returns `Ok(true)` when the digest matches, `Ok(false)` when it does not,
/// and `Ok(true)` when no expected digest is recorded yet (nothing to check).
///
/// # Errors
///
/// Returns [`ModelError::DirectoryNotFound`] if the file cannot be read for hashing.
pub fn verify_manifest_entry(entry: &ModelFile, path: &Path) -> Result<bool, ModelError> {
    if entry.sha256.is_empty() {
        return Ok(true);
    }
    let actual = compute_sha256(path)?;
    Ok(actual == entry.sha256)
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
    use tempfile::TempDir;

    #[test]
    fn test_manifest_has_required_files() {
        let manifest = ppocrv6_small_manifest();
        assert!(
            manifest.len() >= 2,
            "Manifest should have at least det and rec models"
        );

        let filenames: Vec<&str> = manifest.iter().map(|f| f.filename.as_str()).collect();
        assert!(filenames.contains(&"ppocrv6_det.onnx"));
        assert!(filenames.contains(&"ppocrv6_rec.onnx"));
    }

    #[test]
    fn test_compute_sha256() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, b"test content").unwrap();

        let hash = compute_sha256(&test_file).unwrap();
        assert_eq!(hash.len(), 64, "SHA256 hash should be 64 hex characters");
        let hash2 = compute_sha256(&test_file).unwrap();
        assert_eq!(hash, hash2, "Hash should be deterministic");
    }

    #[test]
    fn test_compute_sha256_missing_file() {
        let temp_dir = TempDir::new().unwrap();
        let missing = temp_dir.path().join("nope.txt");
        assert!(compute_sha256(&missing).is_err());
    }

    #[test]
    fn test_verify_entry_without_digest_passes() {
        let temp_dir = TempDir::new().unwrap();
        let file = temp_dir.path().join("model.onnx");
        fs::write(&file, b"anything").unwrap();
        let entry = ModelFile {
            filename: "model.onnx".to_string(),
            url: "https://example.invalid/model.onnx".to_string(),
            sha256: String::new(),
            size_bytes: 8,
        };
        assert!(verify_manifest_entry(&entry, &file).unwrap());
    }

    #[test]
    fn test_verify_entry_with_matching_digest() {
        let temp_dir = TempDir::new().unwrap();
        let file = temp_dir.path().join("model.onnx");
        fs::write(&file, b"known").unwrap();
        let digest = compute_sha256(&file).unwrap();
        let entry = ModelFile {
            filename: "model.onnx".to_string(),
            url: "https://example.invalid/model.onnx".to_string(),
            sha256: digest,
            size_bytes: 5,
        };
        assert!(verify_manifest_entry(&entry, &file).unwrap());
    }

    #[test]
    fn test_verify_entry_with_mismatched_digest() {
        let temp_dir = TempDir::new().unwrap();
        let file = temp_dir.path().join("model.onnx");
        fs::write(&file, b"known").unwrap();
        let entry = ModelFile {
            filename: "model.onnx".to_string(),
            url: "https://example.invalid/model.onnx".to_string(),
            sha256: "0".repeat(64),
            size_bytes: 5,
        };
        assert!(!verify_manifest_entry(&entry, &file).unwrap());
    }
}
