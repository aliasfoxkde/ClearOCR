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
use std::fmt::Write;
use std::fs;
use std::io::Read;
use std::path::Path;

/// Model manifest entry with URL and expected SHA256.
#[derive(Debug, Clone)]
pub struct ModelFile {
    /// Name of the file to save (e.g., `det.onnx`).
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
/// Publisher: `PaddlePaddle`. License: Apache-2.0 (detection and recognition).
/// Format: `ONNX` exported from `PaddlePaddle`, plus a `YAML` recognition
/// config carrying the character dictionary.
///
/// Each URL pins the immutable Hugging Face commit revision and targets the
/// `inference.onnx` / `inference.yml` artifacts (these repositories do not ship
/// a `model.onnx`). The `sha256` and `size_bytes` values are the recorded
/// digests of those pinned artifacts, so [`verify_manifest_entry`] can confirm
/// an acquired file byte-for-byte. Filenames match what
/// [`crate::inference::PpOcrV6::load`] reads from the model directory
/// (`det.onnx`, `rec.onnx`, `rec.yml`).
pub fn ppocrv6_small_manifest() -> Vec<ModelFile> {
    vec![
        ModelFile {
            filename: "det.onnx".to_string(),
            url: "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx/resolve/28fe5895c24fd108c19eb3e8479f4ab385fbfc62/inference.onnx".to_string(),
            sha256: "d73e0058b7a8086bbd57f3d10b8bcd4ff95363f67e06e2762b5e814fe9c9410e".to_string(),
            size_bytes: 9_880_512,
        },
        ModelFile {
            filename: "rec.onnx".to_string(),
            url: "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx/resolve/b8f84f0b80c529de40b4fbb3544b84fa7233a513/inference.onnx".to_string(),
            sha256: "5435fd747c9e0efe15a96d0b378d5bd157e9492ed8fd80edf08f30d02fa24634".to_string(),
            size_bytes: 21_159_378,
        },
        ModelFile {
            filename: "rec.yml".to_string(),
            url: "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx/resolve/b8f84f0b80c529de40b4fbb3544b84fa7233a513/inference.yml".to_string(),
            sha256: "ab078671bb49f06228eadccd34f1bb501e157f7a047095ffb943ba81512c77d1".to_string(),
            size_bytes: 150_579,
        },
    ]
}

/// License and provenance metadata for a model manifest.
///
/// Carries the information needed for the license display requirement
/// (MOD-005): the SPDX identifier, publisher, source location, and any
/// redistribution notice.
#[derive(Debug, Clone)]
pub struct ModelLicense {
    /// SPDX license identifier (e.g., `Apache-2.0`).
    pub spdx: String,
    /// Publisher / copyright holder of the model artifacts.
    pub publisher: String,
    /// Source repository or model-card URLs.
    pub source: String,
    /// Redistribution notice or attribution requirement.
    pub notice: String,
}

/// License and provenance for the PP-OCRv6 Small manifest.
///
/// Both the detection and recognition artifacts are published by `PaddlePaddle`
/// under the Apache-2.0 license.
#[must_use]
pub fn ppocrv6_small_license() -> ModelLicense {
    ModelLicense {
        spdx: "Apache-2.0".to_string(),
        publisher: "PaddlePaddle".to_string(),
        source: "https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx, \
                 https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx"
            .to_string(),
        notice: "PP-OCRv6 Small detection and recognition models are Apache-2.0 \
                 licensed. Retain the license and attribution when redistributing \
                 model artifacts."
            .to_string(),
    }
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

    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in &digest {
        let _ = write!(hex, "{b:02x}");
    }
    Ok(hex)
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
        // Filenames must match what `PpOcrV6::load` reads from the model dir.
        assert!(filenames.contains(&"det.onnx"));
        assert!(filenames.contains(&"rec.onnx"));
        assert!(filenames.contains(&"rec.yml"));
    }

    #[test]
    fn test_manifest_entries_are_pinned_and_verifiable() {
        for entry in ppocrv6_small_manifest() {
            // URLs must pin an immutable revision, not a moving branch, and
            // target the real `inference.*` artifact (the repos ship no
            // `model.onnx`).
            assert!(
                entry.url.contains("/resolve/") && !entry.url.contains("/resolve/main/"),
                "URL must pin a revision: {}",
                entry.url
            );
            let path = std::path::Path::new(&entry.url);
            let ext = path.extension().and_then(|e| e.to_str());
            assert!(
                ext.is_some_and(|e| e.eq_ignore_ascii_case("onnx") || e.eq_ignore_ascii_case("yml")),
                "URL must target a concrete artifact: {}",
                entry.url
            );
            // A recorded digest is required for integrity verification.
            assert_eq!(
                entry.sha256.len(),
                64,
                "sha256 must be a 64-char hex digest for {}",
                entry.filename
            );
            assert!(
                entry.sha256.chars().all(|c| c.is_ascii_hexdigit()),
                "sha256 must be hex for {}",
                entry.filename
            );
            assert!(
                entry.size_bytes > 0,
                "size must be positive for {}",
                entry.filename
            );
        }
    }

    #[test]
    fn test_ppocrv6_small_license_metadata() {
        let license = ppocrv6_small_license();
        assert_eq!(license.spdx, "Apache-2.0");
        assert_eq!(license.publisher, "PaddlePaddle");
        assert!(license.source.contains("huggingface.co"));
        assert_ne!(license.notice, "");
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
