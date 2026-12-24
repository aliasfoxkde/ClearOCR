//! WebAssembly binding for `ClearOCR`.
//!
//! Exposes OCR recognition to JavaScript via `wasm-bindgen`.

#![deny(missing_docs)]

use clearocr_app::OcrService;
use clearocr_core::OcrOptions;
use wasm_bindgen::prelude::*;

/// Recognize encoded image bytes through the shared application service and
/// return the shared versioned `OcrDocument` contract as a JSON string.
///
/// This is the pure, target-independent core of the binding. It is exercised by
/// the native unit tests below; the `#[wasm_bindgen]` wrapper only adapts the
/// error type to `JsValue`, which is unavailable on non-wasm32 targets.
///
/// # Errors
///
/// Returns an error string if the payload is too large, `min_score` is invalid,
/// image decoding fails, OCR recognition fails, or the result violates the
/// shared contract.
pub fn recognize_image_json(bytes: &[u8], min_score: f32) -> Result<String, String> {
    if bytes.len() > 12 * 1024 * 1024 {
        return Err("Image payload exceeds the 12 MiB limit".to_owned());
    }
    if !min_score.is_finite() || !(0.0..=1.0).contains(&min_score) {
        return Err("min_score must be finite and between 0 and 1".to_owned());
    }

    let service = OcrService::new(OcrOptions {
        min_glyph_score: min_score,
        ..Default::default()
    });
    let document = service
        .recognize_document(bytes, "wasm-document")
        .map_err(|error| error.to_string())?;
    serde_json::to_string(&document).map_err(|error| error.to_string())
}

/// Recognize encoded image bytes through the shared application service.
///
/// # Errors
///
/// Returns a `JsValue` error if recognition fails.
#[wasm_bindgen]
pub fn recognize_image(bytes: &[u8], min_score: f32) -> Result<String, JsValue> {
    recognize_image_json(bytes, min_score).map_err(|message| JsValue::from_str(&message))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageFormat, Luma};
    use std::io::Cursor;

    fn png_bytes(width: u32, height: u32) -> Vec<u8> {
        let image =
            DynamicImage::ImageLuma8(image::GrayImage::from_pixel(width, height, Luma([255])));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    #[test]
    fn rejects_oversized_payload() {
        let oversized = vec![0u8; 12 * 1024 * 1024 + 1];
        assert!(recognize_image_json(&oversized, 0.66).is_err());
    }

    #[test]
    fn rejects_non_finite_score() {
        assert!(recognize_image_json(&png_bytes(8, 8), f32::NAN).is_err());
    }

    #[test]
    fn rejects_out_of_range_score() {
        assert!(recognize_image_json(&png_bytes(8, 8), 1.5).is_err());
    }

    #[test]
    fn rejects_negative_score() {
        assert!(recognize_image_json(&png_bytes(8, 8), -0.1).is_err());
    }

    #[test]
    fn rejects_malformed_image() {
        assert!(recognize_image_json(b"not an image", 0.66).is_err());
    }

    #[test]
    fn accepts_valid_image_and_returns_contract_json() {
        let result = recognize_image_json(&png_bytes(16, 16), 0.66);
        assert!(result.is_ok());
        let json: serde_json::Value = serde_json::from_str(&result.unwrap()).unwrap();
        assert_eq!(json["schema_version"], clearocr_core::SCHEMA_VERSION);
        assert_eq!(json["document_id"], "wasm-document");
        assert!(json["pages"].is_array());
        assert!(json["provenance"]["engine"]["calibrated"].is_boolean());
    }
}
