//! `ClearOCR` command-line interface.
//!
//! Provides local deterministic OCR for clean printed Latin text, plus an
//! explicit model manager for the optional neural backend.
//!
//! The default invocation (`clearocr <image>`) performs deterministic OCR and
//! is unchanged for backward compatibility. The `model` subcommand manages
//! neural model acquisition (MOD-005): it never downloads automatically and
//! verifies every artifact against its pinned checksum.

#![deny(missing_docs)]

use clap::{Parser, Subcommand};
use clearocr_app::OcrService;
use clearocr_core::{BinarizationMode, OcrOptions};
use std::io::Read as _;
use std::path::Path;
use std::path::PathBuf;

/// Engine id for the deterministic classical template baseline.
const CLASSICAL_ENGINE_ID: &str = "classical-template-baseline";
/// Engine id for the optional PP-OCRv6 Small neural path.
const NEURAL_ENGINE_ID: &str = "ppocrv6-small-neural";

#[derive(Debug, Parser)]
#[command(
    name = "clearocr",
    version,
    about = "Local deterministic OCR for clean printed Latin text",
    after_help = "\
Examples:
  clearocr scan.png                          Recognize text in an image
  clearocr scan.png --json                   Emit the full structured document as JSON
  cat scan.png | clearocr -                  Recognize an image piped from stdin
  clearocr scan.png --engine ppocrv6-small-neural
                                            Use the optional neural engine (assets required)
  clearocr model fetch                       Download and verify neural model assets
  clearocr model status                      Show model availability and integrity

Exit codes:
  0  success
  2  error (usage, missing or invalid input, validation failure)"
)]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,
    /// Input image (PNG, JPEG, BMP, TIFF, or WebP), or '-' to read from stdin.
    input: Option<PathBuf>,
    /// Minimum template similarity in [0, 1]; not a calibrated probability.
    #[arg(long, default_value_t = 0.66)]
    min_score: f32,
    /// Binarization strategy for the classical engine.
    ///
    /// `otsu` (default) uses a single global threshold; `sauvola` uses local
    /// adaptive thresholding, which is more robust to uneven lighting and
    /// shadows at the cost of extra computation.
    #[arg(long, default_value = "otsu", value_parser = ["otsu", "sauvola"])]
    binarization: String,
    /// Emit complete structured output as JSON.
    #[arg(long)]
    json: bool,
    /// Engine id to dispatch recognition to.
    ///
    /// Defaults to the deterministic classical template baseline. The neural
    /// engine (`ppocrv6-small-neural`) requires explicitly acquired model
    /// assets and is only available when built with the `neural` feature.
    #[arg(long, default_value = CLASSICAL_ENGINE_ID)]
    engine: String,
    /// Directory containing neural model assets (used with --engine).
    #[cfg(feature = "neural")]
    #[arg(long, default_value = "models")]
    model_dir: PathBuf,
    /// Path to the ONNX Runtime shared library (used with --engine).
    #[cfg(feature = "neural")]
    #[arg(long, default_value = "libonnxruntime.so")]
    ort_lib: PathBuf,
    /// Enable the selective router to route uncertain regions to a fallback engine.
    ///
    /// When set, lines with any glyph below the acceptance threshold are routed
    /// to the specified fallback engine. If the fallback engine is configured but
    /// not registered, uncertain lines are marked `fallback_unavailable`. If the
    /// engine runs but fails, they are marked `fallback_failed`. This makes
    /// routing decisions observable end-to-end.
    #[arg(long)]
    router_fallback: Option<String>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Manage optional neural model artifacts (explicit, checksum-verified).
    #[command(after_help = "\
Examples:
  clearocr model fetch                       Download and verify neural model assets
  clearocr model status                      Show model availability and integrity
  clearocr model clear                       Remove downloaded model files
  clearocr model license                     Show the model license and provenance")]
    Model {
        #[command(subcommand)]
        action: ModelAction,
    },
    /// Manage workflow profiles.
    #[command(after_help = "\
Examples:
  clearocr profile validate profile.json     Validate a workflow profile
  clearocr profile validate profile.json --json
                                            Emit the validation report as JSON")]
    Profile {
        #[command(subcommand)]
        action: ProfileAction,
    },
    /// Scan folders for images and recognize them (P13-011).
    ///
    /// Designed for OS-scheduler invocation (cron, systemd timer) rather than
    /// a permanent daemon. Scans configured roots, deduplicates by content
    /// hash, processes through a bounded queue, and writes output atomically.
    /// Failed files are quarantined with a reason.
    #[command(after_help = "\
Examples:
  clearocr watch --root /path/to/images --output /path/to/output
  clearocr watch --root /path/to/images --output /path/to/output --recursive
  clearocr watch --root /path/to/images --output /path/to/output --max-files 100
  clearocr watch --root /path/to/images --output /path/to/output --json")]
    Watch {
        /// Root directories to scan (can be specified multiple times).
        #[arg(long = "root", required = true)]
        roots: Vec<PathBuf>,
        /// Output directory for recognized text files.
        #[arg(long, default_value = "output")]
        output: PathBuf,
        /// Quarantine directory for failed files.
        #[arg(long, default_value = "quarantine")]
        quarantine: PathBuf,
        /// State file path for hash dedupe tracking.
        #[arg(long, default_value = ".clearocr-watch-state.json")]
        state_file: PathBuf,
        /// Maximum files to process per run (0 = unlimited).
        #[arg(long, default_value_t = 0)]
        max_files: usize,
        /// Scan directories recursively.
        #[arg(long)]
        recursive: bool,
        /// Emit the run report as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Execute a workflow profile over input files.
    ///
    /// The profile is a versioned `clearocr.workflow` v1 JSON document with
    /// ordered recognize/normalize/export steps and bounded limits. Recognition
    /// runs through the shared service; normalize and export steps are reported
    /// as adapter-executed (the shared service performs no text pipeline or
    /// filesystem I/O).
    #[command(after_help = "\
Examples:
  clearocr workflow --profile profile.json scan.png
  clearocr workflow --profile profile.json --json a.png b.png")]
    Workflow {
        /// Path to the workflow profile JSON file.
        #[arg(long)]
        profile: PathBuf,
        /// Input image files (PNG, JPEG, BMP, TIFF, or WebP).
        inputs: Vec<PathBuf>,
        /// Emit the complete run report as JSON.
        #[arg(long)]
        json: bool,
        /// Directory containing neural model assets (used when a step names the neural engine).
        #[cfg(feature = "neural")]
        #[arg(long, default_value = "models")]
        model_dir: PathBuf,
        /// Path to the ONNX Runtime shared library (used when a step names the neural engine).
        #[cfg(feature = "neural")]
        #[arg(long, default_value = "libonnxruntime.so")]
        ort_lib: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
enum ProfileAction {
    /// Validate a workflow profile without executing it.
    ///
    /// Parses the profile through the shared application service
    /// (`clearocr_app::workflow::parse_profile`) and reports schema, version,
    /// step and limit validation. Exits 0 when valid, 2 when invalid.
    #[command(after_help = "\
Examples:
  clearocr profile validate profile.json
  clearocr profile validate profile.json --json")]
    Validate {
        /// Path to the workflow profile JSON file.
        path: PathBuf,
        /// Emit the validation report as JSON.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
enum ModelAction {
    /// Download and verify the PP-OCRv6 Small detector and recognizer.
    ///
    /// This is an explicit, user-initiated download. Nothing is fetched
    /// automatically. Each artifact is verified against its pinned SHA-256 and
    /// written atomically; an interrupted or corrupt download is safely
    /// recoverable.
    #[command(after_help = "\
Examples:
  clearocr model fetch
  clearocr model fetch --dir /opt/clearocr/models
  clearocr model fetch --dry-run
                                            Show the download plan without fetching")]
    Fetch {
        /// Directory to store model files.
        #[arg(long, default_value = "models")]
        dir: PathBuf,
        /// Maximum retries per file after the first attempt.
        #[arg(long, default_value_t = 2)]
        retries: u32,
        /// Per-request timeout in seconds.
        #[arg(long, default_value_t = 60)]
        timeout_secs: u64,
        /// Maximum total bytes allowed in the target directory (0 = unlimited).
        #[arg(long, default_value_t = 536_870_912)]
        max_bytes: u64,
        /// Preview the download plan without fetching or writing anything.
        #[arg(long)]
        dry_run: bool,
    },
    /// Show the availability and integrity status of configured models.
    #[command(after_help = "\
Examples:
  clearocr model status
  clearocr model status --dir /opt/clearocr/models --json")]
    Status {
        /// Directory to inspect.
        #[arg(long, default_value = "models")]
        dir: PathBuf,
        /// Emit the status report as JSON.
        #[arg(long)]
        json: bool,
    },
    /// Remove downloaded model files from the target directory.
    #[command(after_help = "\
Examples:
  clearocr model clear
  clearocr model clear --dir /opt/clearocr/models")]
    Clear {
        /// Directory to clear.
        #[arg(long, default_value = "models")]
        dir: PathBuf,
    },
    /// Show the license and provenance of the configured models.
    #[command(after_help = "\
Examples:
  clearocr model license")]
    License,
}

#[allow(clippy::print_stdout, clippy::print_stderr)]
fn main() {
    if let Err(error) = run() {
        eprintln!("clearocr: {error}");
        std::process::exit(2);
    }
}

#[allow(clippy::print_stdout, clippy::print_stderr)]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    match args.command {
        Some(Command::Model { action }) => run_model(action),
        Some(Command::Profile { action }) => run_profile(action),
        Some(Command::Watch {
            roots,
            output,
            quarantine,
            state_file,
            max_files,
            recursive,
            json,
        }) => run_watch(
            roots, output, quarantine, state_file, max_files, recursive, json,
        ),
        Some(Command::Workflow {
            profile,
            inputs,
            json,
            #[cfg(feature = "neural")]
            model_dir,
            #[cfg(feature = "neural")]
            ort_lib,
        }) => run_workflow(
            &profile,
            &inputs,
            json,
            #[cfg(feature = "neural")]
            &model_dir,
            #[cfg(feature = "neural")]
            &ort_lib,
        ),
        None => {
            if !args.min_score.is_finite() || !(0.0..=1.0).contains(&args.min_score) {
                return Err("--min-score must be a finite number between 0 and 1".into());
            }
            let options = OcrOptions {
                min_glyph_score: args.min_score,
                binarization: if args.binarization == "sauvola" {
                    BinarizationMode::Sauvola
                } else {
                    BinarizationMode::Otsu
                },
                ..Default::default()
            };
            run_ocr(
                args.input,
                options,
                args.json,
                &args.engine,
                args.router_fallback.as_deref(),
                #[cfg(feature = "neural")]
                &args.model_dir,
                #[cfg(feature = "neural")]
                &args.ort_lib,
            )
        }
    }
}

#[allow(clippy::print_stdout, clippy::print_stderr)]
fn run_ocr(
    input: Option<PathBuf>,
    options: OcrOptions,
    json: bool,
    engine: &str,
    router_fallback: Option<&str>,
    #[cfg(feature = "neural")] model_dir: &std::path::Path,
    #[cfg(feature = "neural")] ort_lib: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(input) = input else {
        return Err(
            "an input image is required.\n  example: clearocr scan.png\n  (or use `clearocr model <action>`)"
                .into(),
        );
    };

    let bytes = if input == Path::new("-") {
        read_stdin_limited()?
    } else {
        let metadata = std::fs::metadata(&input).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => format!(
                "input file {} not found; check the path.\n  example: clearocr scan.png",
                input.display()
            ),
            _ => format!("cannot stat input {}: {e}", input.display()),
        })?;
        if metadata.len() > MAX_INPUT_BYTES {
            return Err(format!("input file {} exceeds the 12 MiB limit", input.display()).into());
        }
        std::fs::read(&input).map_err(|e| format!("cannot read input {}: {e}", input.display()))?
    };
    let accept_threshold = options.min_glyph_score;
    let service = if engine == NEURAL_ENGINE_ID {
        #[cfg(feature = "neural")]
        {
            let registry = clearocr_app::registry_with_neural(model_dir, ort_lib)
                .map_err(|e| format!("neural engine unavailable: {e}"))?;
            let service = OcrService::with_engine(options, registry, NEURAL_ENGINE_ID);
            if let Some(fallback) = router_fallback {
                service.with_router(clearocr_app::router::RouterConfig {
                    accept_threshold,
                    fallback_engine: Some(fallback.to_owned()),
                })
            } else {
                service
            }
        }
        #[cfg(not(feature = "neural"))]
        {
            return Err(format!(
                "engine '{engine}' requires the `neural` feature; rebuild with --features neural"
            )
            .into());
        }
    } else {
        let service = OcrService::with_engine(options, clearocr_app::default_registry(), engine);
        if let Some(fallback) = router_fallback {
            service.with_router(clearocr_app::router::RouterConfig {
                accept_threshold,
                fallback_engine: Some(fallback.to_owned()),
            })
        } else {
            service
        }
    };

    let document = service.recognize_document(&bytes, "cli-document")?;

    if json {
        println!("{}", serde_json::to_string_pretty(&document)?);
    } else {
        println!("{}", document.text());
        if !document.is_fully_accepted() {
            eprintln!(
                "One or more glyphs were rejected. Review the output; do not treat it as verified text."
            );
        }
    }

    Ok(())
}

/// Maximum accepted input size in bytes (12 MiB), shared by file and stdin paths.
const MAX_INPUT_BYTES: u64 = 12 * 1024 * 1024;

/// Reads stdin up to [`MAX_INPUT_BYTES`], rejecting oversized input.
fn read_stdin_limited() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut buf = Vec::new();
    std::io::stdin().read_to_end(&mut buf)?;
    if buf.len() as u64 > MAX_INPUT_BYTES {
        return Err("stdin input exceeds the 12 MiB limit".into());
    }
    Ok(buf)
}

#[allow(clippy::print_stdout, clippy::print_stderr)]
fn run_workflow(
    profile_path: &std::path::Path,
    inputs: &[PathBuf],
    json: bool,
    #[cfg(feature = "neural")] model_dir: &std::path::Path,
    #[cfg(feature = "neural")] ort_lib: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    if inputs.is_empty() {
        return Err("at least one input file is required".into());
    }

    // Read and parse the profile.
    let profile_text = std::fs::read_to_string(profile_path)
        .map_err(|e| format!("failed to read profile {}: {e}", profile_path.display()))?;
    let profile = clearocr_app::workflow::parse_profile(&profile_text)
        .map_err(|e| format!("invalid profile: {e}"))?;

    // Read input files, enforcing the same per-file limit as the OCR path.
    let mut workflow_inputs = Vec::with_capacity(inputs.len());
    for path in inputs {
        let metadata = std::fs::metadata(path)
            .map_err(|e| format!("failed to stat {}: {e}", path.display()))?;
        if metadata.len() > MAX_INPUT_BYTES {
            return Err(format!("input file {} exceeds the 12 MiB limit", path.display()).into());
        }
        let bytes =
            std::fs::read(path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let document_id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| format!("input path {} has no valid UTF-8 stem", path.display()))?
            .to_owned();
        workflow_inputs.push(clearocr_app::workflow::WorkflowInput { document_id, bytes });
    }

    // Build the service. If any recognize step names the neural engine, use the
    // neural registry; otherwise use the default (classical) registry.
    let needs_neural = profile.steps.iter().any(|step| {
        matches!(
            step,
            clearocr_app::workflow::WorkflowStep::Recognize { engine: Some(id) } if id == NEURAL_ENGINE_ID
        )
    });

    let service = if needs_neural {
        #[cfg(feature = "neural")]
        {
            let registry = clearocr_app::registry_with_neural(model_dir, ort_lib)
                .map_err(|e| format!("neural engine unavailable: {e}"))?;
            OcrService::with_engine(OcrOptions::default(), registry, NEURAL_ENGINE_ID)
        }
        #[cfg(not(feature = "neural"))]
        {
            return Err(format!(
                "workflow names engine '{NEURAL_ENGINE_ID}' which requires the `neural` feature; rebuild with --features neural"
            )
            .into());
        }
    } else {
        OcrService::new(OcrOptions::default())
    };

    // Execute the workflow.
    let cancel = clearocr_app::workflow::CancellationToken::new();
    let report = clearocr_app::workflow::WorkflowRunner::new()
        .run(&profile, &service, &workflow_inputs, &cancel)
        .map_err(|e| format!("workflow execution failed: {e}"))?;

    // Output the report.
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("Workflow: {}", report.profile_name);
        println!(
            "Files: {} succeeded, {} failed, {} cancelled",
            report.succeeded(),
            report.failed(),
            report.cancelled_count()
        );
        if report.cancelled {
            println!("Run was cancelled mid-batch.");
        }
        for file in &report.files {
            println!("  {} — {:?}", file.document_id, file.status);
            if let Some(err) = &file.error {
                println!("    error: {err}");
            }
        }
        for step in &report.steps {
            if let Some(reason) = &step.reason {
                println!("  step {} ({:?}): {reason}", step.index, step.kind);
            }
        }
    }

    Ok(())
}

#[allow(clippy::print_stdout, clippy::print_stderr)]
fn run_profile(action: ProfileAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        ProfileAction::Validate { path, json } => run_profile_validate(&path, json),
    }
}

#[allow(clippy::print_stdout, clippy::print_stderr)]
fn run_profile_validate(
    path: &std::path::Path,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read profile {}: {e}", path.display()))?;

    match clearocr_app::workflow::parse_profile(&text) {
        Ok(profile) => {
            if json {
                let report = serde_json::json!({
                    "valid": true,
                    "name": profile.name,
                    "schema": profile.profile_schema,
                    "version": profile.profile_version,
                    "steps": profile.steps.len(),
                    "limits": {
                        "max_files": profile.limits.max_files,
                        "max_pages_per_file": profile.limits.max_pages_per_file,
                    },
                });
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!("Profile '{}' is valid.", profile.name);
                println!(
                    "  schema: {} v{}",
                    profile.profile_schema, profile.profile_version
                );
                println!("  steps:  {}", profile.steps.len());
                println!(
                    "  limits: max_files={}, max_pages_per_file={}",
                    profile.limits.max_files, profile.limits.max_pages_per_file
                );
            }
            Ok(())
        }
        Err(e) => {
            if json {
                let report = serde_json::json!({
                    "valid": false,
                    "error": e.to_string(),
                });
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                eprintln!("clearocr: {e}");
            }
            std::process::exit(2);
        }
    }
}

/// Per-file state of a manifest entry on disk.
fn manifest_file_state(entry: &clearocr_model::acquisition::ModelFile, dir: &Path) -> String {
    let path = dir.join(&entry.filename);
    if !path.exists() {
        return "missing".to_owned();
    }
    match clearocr_model::acquisition::verify_manifest_entry(entry, &path) {
        Ok(true) => "verified".to_owned(),
        Ok(false) => "checksum_mismatch".to_owned(),
        Err(e) => format!("error: {e}"),
    }
}

#[allow(clippy::print_stdout)]
fn print_fetch_dry_run(dir: &Path) {
    let manifest = clearocr_model::acquisition::ppocrv6_small_manifest();
    println!(
        "Download plan for {} (dry run, nothing fetched):",
        dir.display()
    );
    for entry in &manifest {
        match manifest_file_state(entry, dir).as_str() {
            "missing" => println!(
                "  would download {} ({} bytes)",
                entry.filename, entry.size_bytes
            ),
            "verified" => println!("  present and verified {}", entry.filename),
            "checksum_mismatch" => {
                println!(
                    "  present but CORRUPT (checksum mismatch) {}",
                    entry.filename
                );
            }
            state => println!("  present but unreadable {}: {state}", entry.filename),
        }
    }
}

#[allow(clippy::print_stdout)]
fn fetch_models(
    dir: &Path,
    retries: u32,
    timeout_secs: u64,
    max_bytes: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    let manifest = clearocr_model::acquisition::ppocrv6_small_manifest();
    let options = clearocr_model::transport::FetchOptions {
        target_dir: dir.to_path_buf(),
        max_retries: retries,
        timeout: std::time::Duration::from_secs(timeout_secs),
        retry_delay: std::time::Duration::from_millis(500),
        max_total_bytes: max_bytes,
    };
    let fetcher = clearocr_model::transport::UreqFetcher {
        timeout: options.timeout,
    };
    let report = clearocr_model::transport::fetch_models(&fetcher, &manifest, &options)?;
    println!(
        "PP-OCRv6 Small models verified in {} ({} downloaded, {} already present).",
        dir.display(),
        report.downloaded.len(),
        report.skipped.len()
    );
    for name in &report.downloaded {
        println!("  downloaded {name}");
    }
    for name in &report.skipped {
        println!("  already present {name}");
    }
    Ok(())
}

#[allow(clippy::print_stdout)]
fn print_model_status(dir: &Path, json: bool) -> Result<(), Box<dyn std::error::Error>> {
    let status = clearocr_model::status_with_models(dir);
    let manifest = clearocr_model::acquisition::ppocrv6_small_manifest();
    let mut files = Vec::with_capacity(manifest.len());
    for entry in &manifest {
        files.push(serde_json::json!({
            "filename": entry.filename,
            "state": manifest_file_state(entry, dir),
            "sha256": entry.sha256,
            "size_bytes": entry.size_bytes,
        }));
    }
    if json {
        let report = serde_json::json!({
            "available": status.available,
            "backend": status.backend,
            "reason": status.reason,
            "dir": dir.display().to_string(),
            "files": files,
        });
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "neural backend: {} ({})",
            if status.available {
                "available"
            } else {
                "unavailable"
            },
            status.backend
        );
        println!("  {}", status.reason);
        for file in &files {
            println!(
                "  {} {}",
                file["filename"].as_str().unwrap_or("?"),
                file["state"].as_str().unwrap_or("?")
            );
        }
    }
    Ok(())
}

#[allow(clippy::print_stdout, clippy::print_stderr)]
fn run_model(action: ModelAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        ModelAction::Fetch {
            dir,
            retries,
            timeout_secs,
            max_bytes,
            dry_run,
        } => {
            if dry_run {
                print_fetch_dry_run(&dir);
            } else {
                fetch_models(&dir, retries, timeout_secs, max_bytes)?;
            }
        }
        ModelAction::Status { dir, json } => {
            print_model_status(&dir, json)?;
        }
        ModelAction::Clear { dir } => {
            let manifest = clearocr_model::acquisition::ppocrv6_small_manifest();
            let mut removed = 0;
            for entry in &manifest {
                let path = dir.join(&entry.filename);
                match std::fs::remove_file(&path) {
                    Ok(()) => {
                        println!("  removed {}", entry.filename);
                        removed += 1;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => {
                        return Err(format!("failed to remove {}: {e}", entry.filename).into())
                    }
                }
            }
            if removed == 0 {
                println!("No model files present in {}.", dir.display());
            } else {
                println!("Removed {removed} model file(s) from {}.", dir.display());
            }
        }
        ModelAction::License => {
            let license = clearocr_model::acquisition::ppocrv6_small_license();
            println!("PP-OCRv6 Small model license");
            println!("  SPDX:      {}", license.spdx);
            println!("  Publisher: {}", license.publisher);
            println!("  Source:    {}", license.source);
            println!("  Notice:    {}", license.notice);
        }
    }
    Ok(())
}

#[allow(clippy::print_stdout, clippy::print_stderr)]
fn run_watch(
    roots: Vec<PathBuf>,
    output: PathBuf,
    quarantine: PathBuf,
    state_file: PathBuf,
    max_files: usize,
    recursive: bool,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    use clearocr_app::watch::{run_watch as watch_run, WatchConfig};

    let config = WatchConfig {
        roots,
        output_dir: output,
        quarantine_dir: quarantine,
        state_file,
        max_files,
        recursive,
    };

    let service = OcrService::new(OcrOptions::default());
    let cancel = clearocr_app::workflow::CancellationToken::new();

    let report = watch_run(&config, &service, &cancel).map_err(|e| format!("watch failed: {e}"))?;

    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("Watch run complete:");
        println!("  Files found:   {}", report.files_found);
        println!("  Processed:     {}", report.processed);
        println!("  Skipped:       {}", report.skipped);
        println!("  Failed:        {}", report.failed);
        println!("  Duration:      {}ms", report.duration_ms);

        if report.has_failures() {
            eprintln!("\nFailed files:");
            for outcome in &report.outcomes {
                if let Some(error) = &outcome.error {
                    eprintln!("  {}: {}", outcome.source.display(), error);
                }
            }
        }
    }

    Ok(())
}
