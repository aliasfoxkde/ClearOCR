//! Crate-level tests for the optional model boundary.

use super::*;

#[test]
fn default_status_is_unavailable() {
    let status = status();
    assert!(!status.available);
    assert_eq!(status.backend, "onnx");
}

#[test]
fn sha256_is_deterministic() {
    assert_eq!(sha256_hex(b"clearocr"), sha256_hex(b"clearocr"));
    assert_ne!(sha256_hex(b"clearocr"), sha256_hex(b"clearocr2"));
}
