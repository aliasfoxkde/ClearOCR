//! Integration tests for PP-OCRv6 neural inference.
//!
//! These tests require:
//! 1. ONNX Runtime library available at runtime (via `ONNXRUNTIME_LIB` environment variable)
//! 2. PP-OCRv6 Small models downloaded to a test directory
//!
//! Set environment variables:
//! - `ONNXRUNTIME_LIB`: path to libonnxruntime.so (or onnxruntime.dll, libonnxruntime.dylib)
//! - `CLEAROCR_TEST_MODELS`: directory containing det.onnx and rec.onnx
//!
//! Tests are skipped if these are not available.
//!
//! The whole file is gated behind the `inference` feature (off by default), so
//! it compiles to nothing in lean builds that do not enable neural inference.

#![cfg(feature = "inference")]
#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::unwrap_used,
    clippy::expect_used
)]

use clearocr_model::inference::PpOcrV6;
use image::DynamicImage;
use std::path::PathBuf;

fn get_test_paths() -> Option<(PathBuf, PathBuf)> {
    let models_dir = std::env::var("CLEAROCR_TEST_MODELS").ok()?;
    let ort_lib = std::env::var("ONNXRUNTIME_LIB").ok()?;

    let models_path = PathBuf::from(models_dir);
    let det_path = models_path.join("det.onnx");
    let rec_path = models_path.join("rec.onnx");

    if !det_path.exists() || !rec_path.exists() {
        return None;
    }

    Some((models_path, PathBuf::from(ort_lib)))
}

fn create_test_image() -> DynamicImage {
    // Create a simple 320x120 test image with a white background and black rectangle.
    let mut img = image::ImageBuffer::new(320, 120);
    for y in 0..120 {
        for x in 0..320 {
            let pixel = if x > 40 && x < 280 && y > 30 && y < 90 {
                image::Rgb([0, 0, 0])
            } else {
                image::Rgb([255, 255, 255])
            };
            img.put_pixel(x, y, pixel);
        }
    }
    DynamicImage::ImageRgb8(img)
}

#[test]
fn test_neural_ocr_construction() {
    let Some((model_dir, ort_lib)) = get_test_paths() else {
        eprintln!("Skipping test: CLEAROCR_TEST_MODELS or ONNXRUNTIME_LIB not set");
        return;
    };

    let result = PpOcrV6::load(&model_dir, &ort_lib);
    assert!(
        result.is_ok(),
        "Failed to construct PpOcrV6: {:?}",
        result.err()
    );
}

#[test]
fn test_neural_ocr_inference() {
    let Some((model_dir, ort_lib)) = get_test_paths() else {
        eprintln!("Skipping test: CLEAROCR_TEST_MODELS or ONNXRUNTIME_LIB not set");
        return;
    };

    let mut ocr = PpOcrV6::load(&model_dir, &ort_lib).expect("Failed to construct PpOcrV6");
    let img = create_test_image();

    let result = ocr.run(&img);
    assert!(result.is_ok(), "Inference failed: {:?}", result.err());

    let ocr_result = result.unwrap();
    // The test image has no text, so we expect empty or minimal output.
    // The important check is that inference completes without error.
    println!(
        "Inference completed: {} lines detected",
        ocr_result.lines.len()
    );
}

// Note: PpOcrV6 does not expose a status method; construction success implies models are ready.
