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
use clearocr_core::OcrOptions;
use std::path::PathBuf;

/// Engine id for the deterministic classical template baseline.
const CLASSICAL_ENGINE_ID: &str = "classical-template-baseline";
/// Engine id for the optional PP-OCRv6 Small neural path.
const NEURAL_ENGINE_ID: &str = "ppocrv6-small-neural";

#[derive(Debug, Parser)]
#[command(
    name = "clearocr",
    version,
    about = "Local deterministic OCR for clean printed Latin text"
)]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,
    /// Input image (PNG, JPEG, BMP, TIFF, or WebP).
    input: Option<PathBuf>,
    /// Minimum template similarity in [0, 1]; not a calibrated probability.
    #[arg(long, default_value_t = 0.66)]
    min_score: f32,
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
    Model {
        #[command(subcommand)]
        action: ModelAction,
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
    },
    /// Show the availability and integrity status of configured models.
    Status {
        /// Directory to inspect.
        #[arg(long, default_value = "models")]
        dir: PathBuf,
    },
    /// Remove downloaded model files from the target directory.
    Clear {
        /// Directory to clear.
        #[arg(long, default_value = "models")]
        dir: PathBuf,
    },
    /// Show the license and provenance of the configured models.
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
        None => run_ocr(
            args.input,
            args.min_score,
            args.json,
            &args.engine,
            args.router_fallback.as_deref(),
            #[cfg(feature = "neural")]
            &args.model_dir,
            #[cfg(feature = "neural")]
            &args.ort_lib,
        ),
    }
}

#[allow(clippy::print_stdout, clippy::print_stderr)]
fn run_ocr(
    input: Option<PathBuf>,
    min_score: f32,
    json: bool,
    engine: &str,
    router_fallback: Option<&str>,
    #[cfg(feature = "neural")] model_dir: &std::path::Path,
    #[cfg(feature = "neural")] ort_lib: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(input) = input else {
        return Err("an input image is required (or use `clearocr model <action>`)".into());
    };
    if !min_score.is_finite() || !(0.0..=1.0).contains(&min_score) {
        return Err("--min-score must be a finite number between 0 and 1".into());
    }

    let metadata = std::fs::metadata(&input)?;
    if metadata.len() > 12 * 1024 * 1024 {
        return Err("input file exceeds the 12 MiB limit".into());
    }

    let bytes = std::fs::read(&input)?;
    let options = OcrOptions {
        min_glyph_score: min_score,
        ..Default::default()
    };

    let service = if engine == NEURAL_ENGINE_ID {
        #[cfg(feature = "neural")]
        {
            let registry = clearocr_app::registry_with_neural(model_dir, ort_lib)
                .map_err(|e| format!("neural engine unavailable: {e}"))?;
            let service = OcrService::with_engine(options, registry, NEURAL_ENGINE_ID);
            if let Some(fallback) = router_fallback {
                service.with_router(clearocr_app::router::RouterConfig {
                    accept_threshold: min_score,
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
                accept_threshold: min_score,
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

#[allow(clippy::print_stdout, clippy::print_stderr)]
fn run_model(action: ModelAction) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        ModelAction::Fetch {
            dir,
            retries,
            timeout_secs,
            max_bytes,
        } => {
            let manifest = clearocr_model::acquisition::ppocrv6_small_manifest();
            let options = clearocr_model::transport::FetchOptions {
                target_dir: dir.clone(),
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
        }
        ModelAction::Status { dir } => {
            let status = clearocr_model::status_with_models(&dir);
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
            let manifest = clearocr_model::acquisition::ppocrv6_small_manifest();
            for entry in &manifest {
                let path = dir.join(&entry.filename);
                if !path.exists() {
                    println!("  {} missing", entry.filename);
                    continue;
                }
                match clearocr_model::acquisition::verify_manifest_entry(entry, &path) {
                    Ok(true) => println!("  {} verified", entry.filename),
                    Ok(false) => println!("  {} CHECKSUM MISMATCH", entry.filename),
                    Err(e) => println!("  {} error: {e}", entry.filename),
                }
            }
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
