//! Integration tests for the `ClearOCR` CLI.

#![allow(clippy::unwrap_used, clippy::print_stdout, clippy::print_stderr)]

use image::{DynamicImage, ImageFormat, Luma};
use std::{io::Cursor, process::Command};

fn fixture_path() -> std::path::PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("clearocr-cli-{}-{nonce}.png", std::process::id()))
}

fn write_fixture() -> std::path::PathBuf {
    let image = DynamicImage::ImageLuma8(image::GrayImage::from_pixel(24, 16, Luma([255])));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).unwrap();
    let path = fixture_path();
    std::fs::write(&path, bytes.into_inner()).unwrap();
    path
}

#[test]
fn cli_emits_json_for_valid_image() {
    let path = write_fixture();
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(&path)
        .arg("--json")
        .output()
        .unwrap();
    let _ = std::fs::remove_file(path);

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    // The blank fixture produces no glyphs, so the contract has no pages.
    assert_eq!(json["schema_version"], clearocr_core::SCHEMA_VERSION);
    assert_eq!(json["document_id"], "cli-document");
    assert_eq!(json["pages"].as_array().map(Vec::len), Some(0));
    assert_eq!(json["provenance"]["engine"]["calibrated"], false);
}

#[test]
fn cli_rejects_out_of_range_score() {
    let path = write_fixture();
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(&path)
        .arg("--min-score")
        .arg("1.5")
        .output()
        .unwrap();
    let _ = std::fs::remove_file(path);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--min-score"));
}

#[test]
fn cli_missing_file_exits_with_code_2() {
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("/nonexistent/clearocr-missing-fixture.png")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).starts_with("clearocr:"));
}

#[test]
fn cli_plain_output_prints_text_and_warns_on_stderr() {
    let path = write_fixture();
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(path);

    assert!(output.status.success());
    // Blank fixture: no glyphs, so text is empty and the rejection warning fires.
    assert_eq!(output.stdout, b"\n");
    assert!(String::from_utf8_lossy(&output.stderr).contains("rejected"));
}

#[test]
fn cli_missing_required_argument_exits_with_code_2() {
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn cli_oversized_file_is_rejected() {
    let path = fixture_path();
    let oversized = vec![0u8; 12 * 1024 * 1024 + 1];
    std::fs::write(&path, oversized).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(path);

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("12 MiB"));
}

#[test]
fn cli_missing_file_exits_nonzero() {
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("/nonexistent/clearocr-missing-image.png")
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("clearocr:"));
}

#[test]
fn cli_non_image_file_exits_nonzero() {
    let path = fixture_path();
    std::fs::write(&path, b"this is not an image").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(path);

    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("clearocr:"));
}

#[test]
fn cli_oversized_input_exits_nonzero() {
    // A file larger than the 12 MiB input limit must be rejected before reading.
    let path = fixture_path();
    let huge = vec![0u8; 13 * 1024 * 1024];
    std::fs::write(&path, &huge).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(path);

    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("12 MiB"));
}

#[test]
fn cli_analyze_non_image_exits_nonzero() {
    let path = fixture_path();
    std::fs::write(&path, b"not an image").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("analyze")
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(path);

    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn cli_model_status_reports_unavailable_for_missing_dir() {
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .args([
            "model",
            "status",
            "--dir",
            "/nonexistent/clearocr-model-dir",
        ])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("unavailable"));
    assert!(stdout.contains("det.onnx missing"));
}

#[test]
fn cli_model_status_flags_checksum_mismatch_for_corrupt_files() {
    let dir = std::env::temp_dir().join(format!("clearocr-model-corrupt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // Present files with wrong content must be flagged as checksum mismatches.
    for name in ["det.onnx", "rec.onnx", "rec.yml"] {
        std::fs::write(dir.join(name), b"corrupt").unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .args(["model", "status", "--dir"])
        .arg(&dir)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.matches("checksum_mismatch").count(), 3);
}

#[test]
fn cli_model_fetch_help_documents_explicit_download() {
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .args(["model", "fetch", "--help"])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("explicit"));
    assert!(stdout.contains("SHA-256"));
}

#[test]
fn cli_model_license_displays_apache_provenance() {
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .args(["model", "license"])
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Apache-2.0"));
    assert!(stdout.contains("PaddlePaddle"));
    assert!(stdout.contains("huggingface.co"));
}

#[test]
fn cli_model_clear_removes_present_files() {
    let dir = std::env::temp_dir().join(format!("clearocr-model-clear-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["det.onnx", "rec.onnx", "rec.yml"] {
        std::fs::write(dir.join(name), b"x").unwrap();
    }

    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .args(["model", "clear", "--dir"])
        .arg(&dir)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Removed 3 model file(s)"));
    assert!(!dir.join("det.onnx").exists());
    assert!(!dir.join("rec.onnx").exists());
    assert!(!dir.join("rec.yml").exists());
}

#[test]
fn cli_model_clear_on_empty_dir_reports_none() {
    let dir =
        std::env::temp_dir().join(format!("clearocr-model-clear-empty-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .args(["model", "clear", "--dir"])
        .arg(&dir)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("No model files present"));
}

#[test]
fn cli_explicit_classical_engine_id_succeeds() {
    let path = write_fixture();
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(&path)
        .arg("--engine")
        .arg("classical-template-baseline")
        .arg("--json")
        .output()
        .unwrap();
    let _ = std::fs::remove_file(path);

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        json["provenance"]["engine"]["id"],
        "classical-template-baseline"
    );
}

#[test]
fn cli_unknown_engine_id_is_rejected() {
    let path = write_fixture();
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(&path)
        .arg("--engine")
        .arg("nonexistent-engine")
        .output()
        .unwrap();
    let _ = std::fs::remove_file(path);

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("nonexistent-engine"), "stderr: {stderr}");
}

fn write_profile_json(name: &str, body: &str) -> std::path::PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("clearocr-workflow-{name}-{nonce}.json"));
    std::fs::write(&path, body).unwrap();
    path
}

fn valid_profile_json() -> String {
    r#"{
        "profile_schema": "clearocr.workflow",
        "profile_version": 1,
        "name": "CLI Test Workflow",
        "steps": [{"kind": "recognize"}],
        "limits": {"max_files": 20, "max_pages_per_file": 64}
    }"#
    .to_owned()
}

/// Write a fixture PNG inside a uniquely named directory so two calls can
/// produce files with the same stem (for duplicate-id testing).
fn write_fixture_in(dir_name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("clearocr-wf-{}-{dir_name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let image = DynamicImage::ImageLuma8(image::GrayImage::from_pixel(24, 16, Luma([255])));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).unwrap();
    let path = dir.join("same-stem.png");
    std::fs::write(&path, bytes.into_inner()).unwrap();
    path
}

#[test]
fn cli_workflow_runs_valid_profile_and_emits_json_report() {
    let image = write_fixture();
    let profile = write_profile_json("valid", &valid_profile_json());
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("workflow")
        .arg("--profile")
        .arg(&profile)
        .arg(&image)
        .arg("--json")
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&image);
    let _ = std::fs::remove_file(&profile);

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["profile_name"], "CLI Test Workflow");
    assert_eq!(json["files"].as_array().map(Vec::len), Some(1));
    assert_eq!(json["files"][0]["status"], "recognized");
    assert_eq!(json["cancelled"], false);
}

#[test]
fn cli_workflow_rejects_invalid_profile() {
    let image = write_fixture();
    let profile = write_profile_json(
        "invalid",
        r#"{"profile_schema": "wrong", "profile_version": 1, "name": "X", "steps": [], "limits": {"max_files": 1, "max_pages_per_file": 1}}"#,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("workflow")
        .arg("--profile")
        .arg(&profile)
        .arg(&image)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&image);
    let _ = std::fs::remove_file(&profile);

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("invalid profile"), "stderr: {stderr}");
}

#[test]
fn cli_workflow_requires_at_least_one_input() {
    let profile = write_profile_json("noinput", &valid_profile_json());
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("workflow")
        .arg("--profile")
        .arg(&profile)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&profile);

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("at least one input"), "stderr: {stderr}");
}

#[test]
fn cli_workflow_rejects_duplicate_document_ids() {
    let a = write_fixture_in("dup-a");
    let b = write_fixture_in("dup-b");
    let profile = write_profile_json("dup", &valid_profile_json());
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("workflow")
        .arg("--profile")
        .arg(&profile)
        .arg(&a)
        .arg(&b)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&a);
    let _ = std::fs::remove_file(&b);
    let _ = std::fs::remove_file(&profile);
    let _ = std::fs::remove_dir_all(a.parent().unwrap());
    let _ = std::fs::remove_dir_all(b.parent().unwrap());

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("same-stem") || stderr.contains("duplicate"),
        "stderr: {stderr}"
    );
}

#[test]
fn cli_workflow_reports_normalize_step_skipped_with_reason() {
    let image = write_fixture();
    let profile = write_profile_json(
        "normalize",
        r#"{
            "profile_schema": "clearocr.workflow",
            "profile_version": 1,
            "name": "Normalize Test",
            "steps": [
                {"kind": "recognize"},
                {"kind": "normalize", "rules": ["whitespace"]}
            ],
            "limits": {"max_files": 20, "max_pages_per_file": 64}
        }"#,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("workflow")
        .arg("--profile")
        .arg(&profile)
        .arg(&image)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&image);
    let _ = std::fs::remove_file(&profile);

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("normalize") && stdout.contains("adapter"),
        "stdout: {stdout}"
    );
}

#[test]
fn cli_profile_validate_accepts_valid_profile() {
    let profile = write_profile_json("validate-ok", &valid_profile_json());
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("profile")
        .arg("validate")
        .arg(&profile)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&profile);

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("valid"), "stdout: {stdout}");
    assert!(stdout.contains("CLI Test Workflow"), "stdout: {stdout}");
}

#[test]
fn cli_profile_validate_emits_json_report() {
    let profile = write_profile_json("validate-json", &valid_profile_json());
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("profile")
        .arg("validate")
        .arg(&profile)
        .arg("--json")
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&profile);

    assert!(output.status.success());
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["valid"], true);
    assert_eq!(json["name"], "CLI Test Workflow");
    assert_eq!(json["schema"], "clearocr.workflow");
    assert_eq!(json["version"], 1);
    assert_eq!(json["steps"], 1);
}

#[test]
fn cli_profile_validate_rejects_invalid_profile() {
    let profile = write_profile_json(
        "validate-bad",
        r#"{"profile_schema": "wrong", "profile_version": 1, "name": "X", "steps": [], "limits": {"max_files": 1, "max_pages_per_file": 1}}"#,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("profile")
        .arg("validate")
        .arg(&profile)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&profile);

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("invalid profile"), "stderr: {stderr}");
}

#[test]
fn cli_profile_validate_json_reports_invalid() {
    let profile = write_profile_json(
        "validate-json-bad",
        r#"{"profile_schema": "wrong", "profile_version": 1, "name": "X", "steps": [], "limits": {"max_files": 1, "max_pages_per_file": 1}}"#,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("profile")
        .arg("validate")
        .arg(&profile)
        .arg("--json")
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&profile);

    assert!(!output.status.success());
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["valid"], false);
    assert!(json["error"].is_string());
}

#[test]
fn cli_profile_validate_missing_file_exits_nonzero() {
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("profile")
        .arg("validate")
        .arg("/nonexistent/clearocr-profile-missing.json")
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("failed to read profile"),
        "stderr: {stderr}"
    );
}

#[cfg(feature = "neural")]
#[test]
fn cli_neural_engine_without_models_reports_unavailable() {
    let path = write_fixture();
    let dir = std::env::temp_dir().join(format!("clearocr-neural-empty-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(&path)
        .arg("--engine")
        .arg("ppocrv6-small-neural")
        .arg("--model-dir")
        .arg(&dir)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_dir_all(&dir);

    // The neural engine requires model assets; with an empty dir it must fail
    // with a clear error rather than silently falling back.
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("neural engine unavailable") || stderr.contains("neural"),
        "stderr: {stderr}"
    );
}

// ---------------------------------------------------------------------------
// Success-metric regressions (docs/standards/SUCCESS_METRICS.md)
// ---------------------------------------------------------------------------

#[test]
fn cli_reads_image_from_stdin() {
    let path = write_fixture();
    let bytes = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(path);

    let mut child = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("-")
        .arg("--json")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        child.stdin.as_mut().unwrap().write_all(&bytes).unwrap();
    }
    let output = child.wait_with_output().unwrap();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["schema_version"], clearocr_core::SCHEMA_VERSION);
}

#[test]
fn cli_stdin_oversized_is_rejected() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("-")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        let oversized = vec![0u8; 12 * 1024 * 1024 + 1];
        child.stdin.as_mut().unwrap().write_all(&oversized).unwrap();
    }
    let output = child.wait_with_output().unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("12 MiB"));
}

#[test]
fn cli_missing_file_error_is_actionable() {
    let missing = std::env::temp_dir().join("clearocr-definitely-missing-fixture.png");
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(&missing)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    // The error must name the offending path and show a correct invocation.
    assert!(
        stderr.contains("clearocr-definitely-missing-fixture.png"),
        "stderr: {stderr}"
    );
    assert!(stderr.contains("example: clearocr"), "stderr: {stderr}");
}

#[test]
fn cli_missing_input_error_shows_example() {
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("example: clearocr scan.png"),
        "stderr: {stderr}"
    );
}

#[test]
fn cli_help_includes_examples_and_exit_codes() {
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout);
    assert!(help.contains("Examples:"), "help: {help}");
    assert!(help.contains("clearocr scan.png"), "help: {help}");
    assert!(help.contains("Exit codes:"), "help: {help}");
}

#[test]
fn cli_subcommand_help_includes_examples() {
    for args in [
        vec!["model", "fetch", "--help"],
        vec!["model", "status", "--help"],
        vec!["model", "clear", "--help"],
        vec!["profile", "validate", "--help"],
        vec!["workflow", "--help"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
            .args(&args)
            .output()
            .unwrap();
        assert!(output.status.success(), "failed: {args:?}");
        let help = String::from_utf8_lossy(&output.stdout);
        assert!(
            help.contains("Examples:"),
            "missing examples in help for {args:?}: {help}"
        );
    }
}

#[test]
fn cli_model_fetch_dry_run_makes_no_writes() {
    let dir = std::env::temp_dir().join(format!(
        "clearocr-dryrun-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&dir);

    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .args(["model", "fetch", "--dry-run", "--dir"])
        .arg(&dir)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Empty dir: every artifact must be reported as a planned download.
    assert!(
        stdout.contains("would download det.onnx"),
        "stdout: {stdout}"
    );
    assert!(stdout.contains("dry run"), "stdout: {stdout}");
    // Nothing may be written: the directory must not have been created.
    assert!(!dir.exists(), "dry run created {}", dir.display());
}

#[test]
fn cli_model_status_json_is_machine_readable() {
    let dir = std::env::temp_dir().join(format!(
        "clearocr-status-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .args(["model", "status", "--json", "--dir"])
        .arg(&dir)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(json["available"].is_boolean());
    assert!(json["backend"].is_string());
    let files = json["files"].as_array().unwrap();
    assert_eq!(files.len(), 3);
    for file in files {
        assert!(file["filename"].is_string());
        assert_eq!(file["state"], "missing");
        assert!(file["sha256"].is_string());
    }
}
