//! P13-015: byte-locked workflow profile contract fixtures.
//!
//! The fixtures in `fixtures/profiles/` are versioned profile JSON files
//! (valid and invalid) plus their expected validation outcomes. Both the CLI
//! (`profile validate`) and the Web adapter (`workflow-runner.ts`) parse
//! profiles through this shared service, so locking the contract here locks
//! it for every adapter.

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use clearocr_app::workflow::{parse_profile, WorkflowError};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/profiles")
        .join(name)
}

fn read_fixture(name: &str) -> String {
    std::fs::read_to_string(fixture(name)).unwrap()
}

#[test]
fn valid_minimal_profile_parses() {
    let profile = parse_profile(&read_fixture("valid_minimal.json")).unwrap();
    assert_eq!(profile.name, "Minimal recognize");
    assert_eq!(profile.steps.len(), 1);
    assert_eq!(profile.limits.max_files, 20);
    assert_eq!(profile.limits.max_pages_per_file, 64);
}

#[test]
fn valid_full_profile_parses() {
    let profile = parse_profile(&read_fixture("valid_full.json")).unwrap();
    assert_eq!(profile.name, "Full pipeline");
    assert_eq!(profile.steps.len(), 3);
    assert_eq!(profile.limits.max_files, 5);
    assert_eq!(profile.limits.max_pages_per_file, 10);
}

#[test]
fn invalid_schema_is_rejected_with_locked_message() {
    let err = parse_profile(&read_fixture("invalid_schema.json")).unwrap_err();
    assert_eq!(
        err.to_string(),
        "invalid profile: schema must be 'clearocr.workflow' (got 'clearocr.workflow-v0')"
    );
}

#[test]
fn invalid_version_is_rejected_with_locked_message() {
    let err = parse_profile(&read_fixture("invalid_version.json")).unwrap_err();
    assert_eq!(
        err.to_string(),
        "invalid profile: version must be 1 (got 2)"
    );
}

#[test]
fn invalid_limits_are_rejected_with_locked_message() {
    let err = parse_profile(&read_fixture("invalid_limits.json")).unwrap_err();
    assert_eq!(
        err.to_string(),
        "invalid profile: max_files must be 1..=100"
    );
}

#[test]
fn invalid_export_target_is_rejected_with_locked_message() {
    let err = parse_profile(&read_fixture("invalid_export_target.json")).unwrap_err();
    assert_eq!(
        err.to_string(),
        "invalid profile: step 0: unknown export target 'pdf'"
    );
}

#[test]
fn unknown_step_kind_is_rejected_as_json_parse_error() {
    // Tagged-enum deserialization rejects unknown `kind` values before
    // semantic validation; the error is still a typed InvalidProfile.
    let err = parse_profile(&read_fixture("invalid_unknown_step.json")).unwrap_err();
    assert!(
        matches!(err, WorkflowError::InvalidProfile(_)),
        "got {err:?}"
    );
    assert!(err
        .to_string()
        .starts_with("invalid profile: JSON parse error:"));
}
