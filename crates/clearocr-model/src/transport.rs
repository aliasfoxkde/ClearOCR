//! Explicit, user-initiated model download transport (MOD-005).
//!
//! Implements the acquisition transport: pinned-revision downloads with
//! SHA-256 verification, atomic writes, a disk quota, bounded retries, and safe
//! recovery from interrupted or corrupt downloads. Nothing here runs
//! automatically; the CLI model manager is the only caller and the user must
//! invoke it explicitly (see `docs/tasks/P5-model-runtime.md`, MOD-005).
//!
//! HTTP fetching is abstracted behind [`HttpFetcher`] so the download logic is
//! fully testable without a network. [`UreqFetcher`] is the production
//! implementation; tests use an in-memory fake.

use crate::acquisition::ModelFile;
use sha2::{Digest, Sha256};
use std::fmt::Write as FmtWrite;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Fetches the raw bytes of a URL.
///
/// Implementations must enforce their own timeouts and must not retry; the
/// retry policy lives in [`fetch_models`]. The production implementation is
/// [`UreqFetcher`]; tests use an in-memory fake.
pub trait HttpFetcher: Send + Sync {
    /// Returns the bytes at `url`, or a [`TransportError::Network`].
    ///
    /// # Errors
    ///
    /// Returns [`TransportError::Network`] when the URL cannot be fetched or
    /// the server returns a non-success status.
    fn fetch(&self, url: &str) -> Result<Vec<u8>, TransportError>;
}

/// Errors surfaced by the download transport.
#[derive(Debug, thiserror::Error)]
pub enum TransportError {
    /// A network or HTTP error while fetching `url`.
    #[error("network error fetching {url}: {message}")]
    Network {
        /// The URL that failed.
        url: String,
        /// Human-readable cause.
        message: String,
    },
    /// Downloaded bytes did not match the manifest SHA-256.
    #[error("checksum mismatch for {filename}: expected {expected}, got {actual}")]
    ChecksumMismatch {
        /// File name.
        filename: String,
        /// Expected SHA-256 (lowercase hex).
        expected: String,
        /// Actual SHA-256 (lowercase hex).
        actual: String,
    },
    /// Downloaded size did not match the manifest.
    #[error("size mismatch for {filename}: expected {expected} bytes, got {actual}")]
    SizeMismatch {
        /// File name.
        filename: String,
        /// Expected size in bytes.
        expected: u64,
        /// Actual size in bytes.
        actual: u64,
    },
    /// The target-directory quota would be exceeded.
    #[error("disk quota exceeded for {target}: {used} + {needed} > {limit} bytes")]
    QuotaExceeded {
        /// Target directory.
        target: String,
        /// Bytes already present in the target directory.
        used: u64,
        /// Bytes this fetch would add.
        needed: u64,
        /// Configured limit in bytes.
        limit: u64,
    },
    /// Filesystem error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// Options controlling a [`fetch_models`] run.
#[derive(Debug, Clone)]
pub struct FetchOptions {
    /// Directory model files are written to.
    pub target_dir: PathBuf,
    /// Maximum retries per file after the first attempt (`0` disables retry).
    pub max_retries: u32,
    /// Per-request timeout enforced by the fetcher.
    pub timeout: Duration,
    /// Delay between retry attempts.
    pub retry_delay: Duration,
    /// Maximum total bytes allowed in `target_dir`; `0` means unlimited.
    pub max_total_bytes: u64,
}

impl Default for FetchOptions {
    fn default() -> Self {
        Self {
            target_dir: PathBuf::from("models"),
            max_retries: 2,
            timeout: Duration::from_secs(60),
            retry_delay: Duration::from_millis(100),
            max_total_bytes: 512 * 1024 * 1024,
        }
    }
}

/// Outcome of a [`fetch_models`] run.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FetchReport {
    /// Files already present and verified; skipped.
    pub skipped: Vec<String>,
    /// Files downloaded and verified.
    pub downloaded: Vec<String>,
}

/// Fetch `manifest` into `options.target_dir`, verifying each file.
///
/// A file that already exists and matches its manifest checksum is skipped.
/// Otherwise the file is fetched (with bounded retries), verified against the
/// manifest SHA-256 and size, and written atomically through a temporary
/// `.part` file that is renamed onto the final path only after verification
/// succeeds. An interrupted or corrupt download therefore never leaves a
/// partial file at the final path: the `.part` file is overwritten on the next
/// attempt, so recovery is automatic.
///
/// # Errors
///
/// Returns [`TransportError`] on network failure (after retries), checksum or
/// size mismatch, quota violation, or filesystem error.
pub fn fetch_models(
    fetcher: &dyn HttpFetcher,
    manifest: &[ModelFile],
    options: &FetchOptions,
) -> Result<FetchReport, TransportError> {
    fs::create_dir_all(&options.target_dir)?;
    let mut report = FetchReport::default();

    for entry in manifest {
        let final_path = options.target_dir.join(&entry.filename);

        // Skip files already present and verified.
        if final_path.exists() {
            let verified = crate::acquisition::verify_manifest_entry(entry, &final_path)
                .map_err(|e| TransportError::Io(std::io::Error::other(e.to_string())))?;
            if verified {
                report.skipped.push(entry.filename.clone());
                continue;
            }
        }

        // Enforce the disk quota before fetching.
        if options.max_total_bytes > 0 {
            let used = directory_size(&options.target_dir);
            if used.saturating_add(entry.size_bytes) > options.max_total_bytes {
                return Err(TransportError::QuotaExceeded {
                    target: options.target_dir.display().to_string(),
                    used,
                    needed: entry.size_bytes,
                    limit: options.max_total_bytes,
                });
            }
        }

        let bytes = fetch_with_retry(fetcher, entry, options)?;

        // Verify size and checksum before writing anything to the final path.
        if entry.size_bytes > 0
            && u64::try_from(bytes.len()).unwrap_or(u64::MAX) != entry.size_bytes
        {
            return Err(TransportError::SizeMismatch {
                filename: entry.filename.clone(),
                expected: entry.size_bytes,
                actual: bytes.len() as u64,
            });
        }
        let actual = sha256_hex(&bytes);
        if !entry.sha256.is_empty() && actual != entry.sha256 {
            return Err(TransportError::ChecksumMismatch {
                filename: entry.filename.clone(),
                expected: entry.sha256.clone(),
                actual,
            });
        }

        write_atomic(&final_path, &bytes)?;
        report.downloaded.push(entry.filename.clone());
    }

    Ok(report)
}

/// Fetch `entry.url` with bounded retries, returning the first success.
fn fetch_with_retry(
    fetcher: &dyn HttpFetcher,
    entry: &ModelFile,
    options: &FetchOptions,
) -> Result<Vec<u8>, TransportError> {
    let mut last_err = None;
    for attempt in 0..=options.max_retries {
        match fetcher.fetch(&entry.url) {
            Ok(bytes) => return Ok(bytes),
            Err(err) => {
                last_err = Some(err);
                if attempt < options.max_retries && !options.retry_delay.is_zero() {
                    std::thread::sleep(options.retry_delay);
                }
            }
        }
    }
    Err(last_err.unwrap_or_else(|| TransportError::Network {
        url: entry.url.clone(),
        message: "fetch failed".to_string(),
    }))
}

/// Write `bytes` to `final_path` atomically via a temporary `.part` file.
fn write_atomic(final_path: &Path, bytes: &[u8]) -> Result<(), TransportError> {
    let part_path = part_path(final_path);
    {
        let mut file = fs::File::create(&part_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    fs::rename(&part_path, final_path)?;
    Ok(())
}

/// The temporary path used during an atomic write (`<final>.part`).
fn part_path(final_path: &Path) -> PathBuf {
    let mut os = final_path.as_os_str().to_os_string();
    os.push(".part");
    PathBuf::from(os)
}

/// Total size of regular files in `dir`, saturating at `u64::MAX`.
///
/// Unreadable directories contribute `0`; this is a best-effort quota estimate.
fn directory_size(dir: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    total = total.saturating_add(meta.len());
                }
            }
        }
    }
    total
}

/// SHA-256 of `bytes` as lowercase hex.
fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in &digest {
        let _ = FmtWrite::write_fmt(&mut hex, format_args!("{b:02x}"));
    }
    hex
}

/// Production [`HttpFetcher`] backed by `ureq`.
///
/// Enforces a per-request timeout and treats any non-2xx/3xx status as a
/// network error. Redirects are followed by `ureq` automatically.
#[derive(Debug, Clone)]
pub struct UreqFetcher {
    /// Per-request timeout.
    pub timeout: Duration,
}

impl HttpFetcher for UreqFetcher {
    fn fetch(&self, url: &str) -> Result<Vec<u8>, TransportError> {
        let network_err = |message: String| TransportError::Network {
            url: url.to_string(),
            message,
        };
        let response = ureq::get(url)
            .timeout(self.timeout)
            .call()
            .map_err(|e| network_err(e.to_string()))?;
        let status = response.status();
        if !(200..400).contains(&status) {
            return Err(network_err(format!("unexpected HTTP status {status}")));
        }
        let mut buf = Vec::new();
        response
            .into_reader()
            .read_to_end(&mut buf)
            .map_err(|e| network_err(e.to_string()))?;
        Ok(buf)
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::result_large_err,
    clippy::cast_possible_truncation
)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    type FakeResponses = Mutex<Vec<(String, Result<Vec<u8>, String>)>>;

    /// A fake fetcher serving canned bytes, optionally failing the first N
    /// attempts per URL to exercise retry logic.
    struct FakeFetcher {
        responses: FakeResponses,
        calls: Mutex<Vec<String>>,
    }

    impl FakeFetcher {
        fn new() -> Self {
            Self {
                responses: Mutex::new(Vec::new()),
                calls: Mutex::new(Vec::new()),
            }
        }

        fn serve(self, url: &str, bytes: Vec<u8>) -> Self {
            self.responses
                .lock()
                .unwrap()
                .push((url.to_string(), Ok(bytes)));
            self
        }

        fn fail_then_serve(self, url: &str, failures: usize, bytes: Vec<u8>) -> Self {
            let mut responses = self.responses.lock().unwrap();
            for _ in 0..failures {
                responses.push((url.to_string(), Err("transient".to_string())));
            }
            responses.push((url.to_string(), Ok(bytes)));
            drop(responses);
            self
        }

        fn call_count(&self, url: &str) -> usize {
            self.calls
                .lock()
                .unwrap()
                .iter()
                .filter(|u| u.as_str() == url)
                .count()
        }
    }

    impl HttpFetcher for FakeFetcher {
        fn fetch(&self, url: &str) -> Result<Vec<u8>, TransportError> {
            self.calls.lock().unwrap().push(url.to_string());
            let mut responses = self.responses.lock().unwrap();
            // Pop the first queued response for this URL.
            let idx = responses
                .iter()
                .position(|(u, _)| u == url)
                .ok_or_else(|| TransportError::Network {
                    url: url.to_string(),
                    message: "no canned response".to_string(),
                })?;
            let (_, result) = responses.remove(idx);
            match result {
                Ok(bytes) => Ok(bytes),
                Err(message) => Err(TransportError::Network {
                    url: url.to_string(),
                    message,
                }),
            }
        }
    }

    fn entry(filename: &str, url: &str, bytes: &[u8]) -> ModelFile {
        ModelFile {
            filename: filename.to_string(),
            url: url.to_string(),
            sha256: sha256_hex(bytes),
            size_bytes: bytes.len() as u64,
        }
    }

    fn opts(dir: &Path) -> FetchOptions {
        FetchOptions {
            target_dir: dir.to_path_buf(),
            max_retries: 0,
            timeout: Duration::from_secs(1),
            retry_delay: Duration::from_millis(0),
            max_total_bytes: 0,
        }
    }

    #[test]
    fn downloads_and_verifies_files() {
        let dir = tempfile::TempDir::new().unwrap();
        let a = entry("a.bin", "http://x/a.bin", b"hello");
        let b = entry("b.bin", "http://x/b.bin", b"world");
        let fetcher = FakeFetcher::new()
            .serve("http://x/a.bin", b"hello".to_vec())
            .serve("http://x/b.bin", b"world".to_vec());

        let report = fetch_models(&fetcher, &[a, b], &opts(dir.path())).unwrap();

        assert_eq!(report.downloaded, vec!["a.bin", "b.bin"]);
        assert_eq!(report.skipped.len(), 0);
        assert_eq!(fs::read(dir.path().join("a.bin")).unwrap(), b"hello");
        assert_eq!(fs::read(dir.path().join("b.bin")).unwrap(), b"world");
        // No leftover .part files.
        assert!(!dir.path().join("a.bin.part").exists());
    }

    #[test]
    fn skips_already_verified_files() {
        let dir = tempfile::TempDir::new().unwrap();
        let a = entry("a.bin", "http://x/a.bin", b"hello");
        fs::write(dir.path().join("a.bin"), b"hello").unwrap();
        // No responses queued: if it tried to fetch, the fake would error.
        let fetcher = FakeFetcher::new();

        let report = fetch_models(&fetcher, &[a], &opts(dir.path())).unwrap();

        assert_eq!(report.skipped, vec!["a.bin"]);
        assert_eq!(report.downloaded.len(), 0);
    }

    #[test]
    fn re_downloads_corrupt_existing_file() {
        let dir = tempfile::TempDir::new().unwrap();
        let a = entry("a.bin", "http://x/a.bin", b"hello");
        fs::write(dir.path().join("a.bin"), b"corrupt").unwrap();
        let fetcher = FakeFetcher::new().serve("http://x/a.bin", b"hello".to_vec());

        let report = fetch_models(&fetcher, &[a], &opts(dir.path())).unwrap();

        assert_eq!(report.downloaded, vec!["a.bin"]);
        assert_eq!(fs::read(dir.path().join("a.bin")).unwrap(), b"hello");
    }

    #[test]
    fn checksum_mismatch_is_rejected_and_no_final_file_written() {
        let dir = tempfile::TempDir::new().unwrap();
        let a = entry("a.bin", "http://x/a.bin", b"hello");
        // Serve bytes whose checksum does not match the manifest.
        let fetcher = FakeFetcher::new().serve("http://x/a.bin", b"WRONG".to_vec());

        let err = fetch_models(&fetcher, &[a], &opts(dir.path())).unwrap_err();

        assert!(matches!(err, TransportError::ChecksumMismatch { .. }));
        assert!(!dir.path().join("a.bin").exists());
        assert!(!dir.path().join("a.bin.part").exists());
    }

    #[test]
    fn size_mismatch_is_rejected() {
        let dir = tempfile::TempDir::new().unwrap();
        let mut a = entry("a.bin", "http://x/a.bin", b"hello");
        a.size_bytes = 999; // lie about the size
        let fetcher = FakeFetcher::new().serve("http://x/a.bin", b"hello".to_vec());

        let err = fetch_models(&fetcher, &[a], &opts(dir.path())).unwrap_err();

        assert!(matches!(err, TransportError::SizeMismatch { .. }));
        assert!(!dir.path().join("a.bin").exists());
    }

    #[test]
    fn retries_then_succeeds() {
        let dir = tempfile::TempDir::new().unwrap();
        let a = entry("a.bin", "http://x/a.bin", b"hello");
        let fetcher = FakeFetcher::new().fail_then_serve("http://x/a.bin", 2, b"hello".to_vec());
        let mut options = opts(dir.path());
        options.max_retries = 3;

        let report = fetch_models(&fetcher, &[a], &options).unwrap();

        assert_eq!(report.downloaded, vec!["a.bin"]);
        assert_eq!(fetcher.call_count("http://x/a.bin"), 3);
    }

    #[test]
    fn retries_exhausted_returns_last_error() {
        let dir = tempfile::TempDir::new().unwrap();
        let a = entry("a.bin", "http://x/a.bin", b"hello");
        let fetcher = FakeFetcher::new().fail_then_serve("http://x/a.bin", 5, b"hello".to_vec());
        let mut options = opts(dir.path());
        options.max_retries = 2;

        let err = fetch_models(&fetcher, &[a], &options).unwrap_err();

        assert!(matches!(err, TransportError::Network { .. }));
        assert_eq!(fetcher.call_count("http://x/a.bin"), 3); // 1 + 2 retries
        assert!(!dir.path().join("a.bin").exists());
    }

    #[test]
    fn quota_exceeded_is_rejected() {
        let dir = tempfile::TempDir::new().unwrap();
        let a = entry("a.bin", "http://x/a.bin", b"hello");
        let fetcher = FakeFetcher::new().serve("http://x/a.bin", b"hello".to_vec());
        let mut options = opts(dir.path());
        options.max_total_bytes = 2; // smaller than the 5-byte file

        let err = fetch_models(&fetcher, &[a], &options).unwrap_err();

        assert!(matches!(err, TransportError::QuotaExceeded { .. }));
        assert!(!dir.path().join("a.bin").exists());
    }

    #[test]
    fn interrupted_part_file_is_overwritten_on_retry() {
        let dir = tempfile::TempDir::new().unwrap();
        let a = entry("a.bin", "http://x/a.bin", b"hello");
        // Simulate a leftover partial .part file from an interrupted run.
        fs::write(dir.path().join("a.bin.part"), b"partial").unwrap();
        let fetcher = FakeFetcher::new().serve("http://x/a.bin", b"hello".to_vec());

        let report = fetch_models(&fetcher, &[a], &opts(dir.path())).unwrap();

        assert_eq!(report.downloaded, vec!["a.bin"]);
        assert_eq!(fs::read(dir.path().join("a.bin")).unwrap(), b"hello");
        assert!(!dir.path().join("a.bin.part").exists());
    }
}
