use clearocr_app::OcrService;
use clearocr_core::OcrOptions;
use wasm_bindgen::prelude::*;

/// Recognize encoded image bytes through the shared application service.
#[wasm_bindgen]
pub fn recognize_image(bytes: &[u8], min_score: f32) -> Result<String, JsValue> {
    if bytes.len() > 12 * 1024 * 1024 {
        return Err(JsValue::from_str("Image payload exceeds the 12 MiB limit"));
    }
    if !min_score.is_finite() || !(0.0..=1.0).contains(&min_score) {
        return Err(JsValue::from_str(
            "min_score must be finite and between 0 and 1",
        ));
    }

    let service = OcrService::new(OcrOptions {
        min_glyph_score: min_score,
        ..Default::default()
    });
    let result = service
        .recognize_bytes(bytes)
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
    serde_json::to_string(&result).map_err(|error| JsValue::from_str(&error.to_string()))
}
