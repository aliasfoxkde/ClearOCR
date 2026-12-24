//! `ClearOCR` command-line interface.
//!
//! Provides local deterministic OCR for clean printed Latin text.

#![deny(missing_docs)]

use clap::Parser;
use clearocr_app::OcrService;
use clearocr_core::OcrOptions;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "clearocr",
    version,
    about = "Local deterministic OCR for clean printed Latin text"
)]
struct Args {
    /// Input image (PNG, JPEG, BMP, TIFF, or WebP).
    input: PathBuf,
    /// Minimum template similarity in [0, 1]; not a calibrated probability.
    #[arg(long, default_value_t = 0.66)]
    min_score: f32,
    /// Emit complete structured output as JSON.
    #[arg(long)]
    json: bool,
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
    if !args.min_score.is_finite() || !(0.0..=1.0).contains(&args.min_score) {
        return Err("--min-score must be a finite number between 0 and 1".into());
    }

    let metadata = std::fs::metadata(&args.input)?;
    if metadata.len() > 12 * 1024 * 1024 {
        return Err("input file exceeds the 12 MiB limit".into());
    }

    let bytes = std::fs::read(&args.input)?;
    let service = OcrService::new(OcrOptions {
        min_glyph_score: args.min_score,
        ..Default::default()
    });
    let document = service.recognize_document(&bytes, "cli-document")?;

    if args.json {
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
