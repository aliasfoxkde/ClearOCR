#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
//! Deterministic diagnostics baseline benchmark (VIS-004).
//!
//! Measures the cost of the deterministic metadata + quality-diagnostics path on
//! synthetic images. This is a *contract/performance* baseline, not a semantic
//! accuracy measurement. Record hardware, OS, compiler and command when running.
//!
//! Run: `cargo bench -p clearocr-core --bench diagnostics`

use clearocr_core::vision::{compute_diagnostics, extract_metadata, sniff_format};
use image::{DynamicImage, GrayImage, Luma};
use std::hint::black_box;
use std::time::Instant;

fn synthetic_gray(width: u32, height: u32, seed: u32) -> GrayImage {
    // Deterministic pseudo-random luma so repeated runs are comparable.
    let mut img = GrayImage::new(width, height);
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let v = ((x.wrapping_mul(seed)) ^ (y.wrapping_mul(seed.wrapping_add(7)))) % 256;
        *pixel = Luma([v as u8]);
    }
    img
}

fn main() {
    let sizes = [(64u32, 64u32), (256, 256), (512, 512)];
    let iterations = 200;

    println!("ClearOCR deterministic diagnostics baseline");
    println!("iterations per size: {iterations}");
    println!();

    for (width, height) in sizes {
        let gray = synthetic_gray(width, height, 31);
        let dynamic = DynamicImage::ImageLuma8(gray.clone());

        // Warm-up.
        for _ in 0..10 {
            let format = sniff_format(&[]);
            let _ = extract_metadata(&dynamic, format);
            let _ = compute_diagnostics(&gray);
        }

        let start = Instant::now();
        for _ in 0..iterations {
            let format = sniff_format(&[]);
            let metadata = extract_metadata(&dynamic, format);
            let diagnostics = compute_diagnostics(&gray);
            black_box((metadata, diagnostics));
        }
        let elapsed = start.elapsed();

        let per_call = elapsed.as_secs_f64() / iterations as f64;
        println!(
            "{width}x{height}: total {:.3?}  per-call {:.3?}  ({:.1} calls/s)",
            elapsed,
            per_call,
            1.0 / per_call
        );
    }
}
