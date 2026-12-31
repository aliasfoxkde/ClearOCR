//! P13-015: cross-adapter recognition parity (WASM native path).
//!
//! The fixture in `fixtures/parity/` is a deterministic synthetic image and
//! the byte-locked expected `OcrDocument` JSON (compact form, as produced by
//! `recognize_image_json`). The CLI adapter is locked against the same
//! canonical document in `crates/clearocr-cli/tests/parity.rs`; both passing
//! demonstrates shared recognition semantics across adapters.

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/parity")
        .join(name)
}

#[test]
fn recognize_image_json_matches_byte_locked_fixture() {
    let bytes = std::fs::read(fixture("input.png")).unwrap();
    let expected = std::fs::read_to_string(fixture("expected_document.json")).unwrap();
    let actual = clearocr_wasm::recognize_image_json(&bytes, 0.66).unwrap();
    assert_eq!(actual, expected.trim_end());
}

#[test]
fn recognize_image_json_rejects_invalid_input_deterministically() {
    // Deterministic error mapping: the same invalid input always produces the
    // same error message across adapters (shared semantics requirement).
    let err = clearocr_wasm::recognize_image_json(b"not an image", 0.66).unwrap_err();
    assert_eq!(
        err,
        "image decoding failed: invalid or unsupported image: The image format could not be determined"
    );

    let err = clearocr_wasm::recognize_image_json(b"", 0.66).unwrap_err();
    assert_eq!(
        err,
        "image decoding failed: invalid or unsupported image: The image format could not be determined"
    );

    let err = clearocr_wasm::recognize_image_json(b"not an image", 2.0).unwrap_err();
    assert_eq!(err, "min_score must be finite and between 0 and 1");
}
