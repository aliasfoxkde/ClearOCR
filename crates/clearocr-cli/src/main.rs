use clap::Parser;
use clearocr_core::{recognize, OcrOptions};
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

fn main() {
    if let Err(error) = run() {
        eprintln!("clearocr: {error}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    if !(0.0..=1.0).contains(&args.min_score) {
        return Err("--min-score must be between 0 and 1".into());
    }

    let image = image::open(&args.input)?;
    let result = recognize(
        &image,
        &OcrOptions {
            min_glyph_score: args.min_score,
            ..Default::default()
        },
    )?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&result)?);
    } else {
        println!("{}", result.text);
        if !result.accepted {
            eprintln!(
                "One or more glyphs were rejected. Review the output; do not treat it as verified text."
            );
        }
    }
    Ok(())
}
