//! Shared OCR API used by all ClearOCR front ends.
pub use clearocr_classical::{GlyphResult, OcrError, OcrOptions, OcrResult};

/// Run the deterministic CPU recognizer on an already decoded image.
pub fn recognize(image: &image::DynamicImage, options: &OcrOptions) -> Result<OcrResult, OcrError> {
    clearocr_classical::recognize(image, options)
}
