//! P13-015: cross-adapter recognition parity (native CLI path).
//!
//! The CLI adapter is locked against the same canonical `OcrDocument` as the
//! WASM adapter (`fixtures/parity/expected_document.json`, compact form).
//! The CLI emits pretty JSON, so the comparison is structural: parse both
//! sides, normalize the adapter-specific `document_id`, and assert equality.
//! Both this file and `crates/clearocr-wasm/tests/parity.rs` passing
//! demonstrates shared recognition semantics across adapters.

#![allow(clippy::unwrap_used, clippy::print_stdout, clippy::print_stderr)]

use std::path::PathBuf;
use std::process::Command;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/parity")
        .join(name)
}

#[test]
fn cli_recognition_matches_canonical_parity_fixture() {
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(fixture("input.png"))
        .arg("--json")
        .arg("--min-score")
        .arg("0.66")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "CLI failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let cli_json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let expected: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(fixture("expected_document.json")).unwrap())
            .unwrap();

    // The document_id is adapter-specific ("cli-document" vs "wasm-document");
    // normalize it so the structural contract is what is compared.
    let mut cli_normalized = cli_json;
    let mut expected_normalized = expected;
    cli_normalized["document_id"] = serde_json::Value::String("parity".into());
    expected_normalized["document_id"] = serde_json::Value::String("parity".into());

    assert_eq!(cli_normalized, expected_normalized);
}

#[test]
fn cli_error_mapping_is_deterministic() {
    // Non-image input: exit code 2 with a typed error on stderr. The WASM
    // adapter locks its exact decode error message in its parity test; the
    // CLI adapter's contract is the typed exit code + prefixed message.
    let bad_path = std::env::temp_dir().join("clearocr-parity-bad.png");
    std::fs::write(&bad_path, b"not an image").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(&bad_path)
        .arg("--json")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.starts_with("clearocr:"),
        "unexpected stderr: {stderr}"
    );
    assert!(stderr.contains("image"), "unexpected stderr: {stderr}");
    std::fs::remove_file(&bad_path).ok();
}
