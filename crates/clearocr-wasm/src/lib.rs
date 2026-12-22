use clearocr_core::{recognize, OcrOptions};
use wasm_bindgen::prelude::*;
/// Recognize an encoded image and return structured output as JSON. No network access.
#[wasm_bindgen]
pub fn recognize_image(bytes: &[u8], min_score: f32) -> Result<String, JsValue> {
    if bytes.len() > 12 * 1024 * 1024 { return Err(JsValue::from_str("Image payload exceeds the 12 MiB limit")); }
    if !(0.0..=1.0).contains(&min_score) { return Err(JsValue::from_str("min_score must be between 0 and 1")); }
    let image = image::load_from_memory(bytes).map_err(|e| JsValue::from_str(&format!("Invalid or unsupported image: {e}")))?;
    let result = recognize(&image, &OcrOptions { min_glyph_score: min_score, ..Default::default() }).map_err(|e| JsValue::from_str(&e.to_string()))?;
    serde_json::to_string(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}
