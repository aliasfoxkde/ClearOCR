use clearocr_core::{recognize, OcrOptions};
use wasm_bindgen::prelude::*;

/// Recognize an encoded image and return structured output as JSON.
/// No network requests or model downloads are performed.
#[wasm_bindgen]
pub fn recognize_image(bytes: &[u8], min_score: f32) -> Result<String, JsValue> {
    if bytes.len() > 12 * 1024 * 1024 {
        return Err(JsValue::from_str("Image payload exceeds the 12 MiB limit"));
    }
    if !(0.0..=1.0).contains(&min_score) {
        return Err(JsValue::from_str("min_score must be between 0 and 1"));
    }

    let image = image::load_from_memory(bytes)
        .map_err(|error| JsValue::from_str(&format!("Invalid or unsupported image: {error}")))?;
    let result = recognize(
        &image,
        &OcrOptions {
            min_glyph_score: min_score,
            ..Default::default()
        },
    )
    .map_err(|error| JsValue::from_str(&error.to_string()))?;

    serde_json::to_string(&result).map_err(|error| JsValue::from_str(&error.to_string()))
}
