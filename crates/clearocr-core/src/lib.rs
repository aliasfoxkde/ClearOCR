//! Shared image decoding and OCR API used by all ClearOCR front ends.

use std::io::Cursor;

pub use clearocr_classical::{GlyphResult, OcrError, OcrOptions, OcrResult};
use image::{DynamicImage, ImageReader};
use thiserror::Error;

const MAX_IMAGE_PIXELS: u64 = 20_000_000;
const MAX_IMAGE_SIDE: u32 = 20_000;

/// Errors returned while inspecting and decoding an untrusted image payload.
#[derive(Debug, Error)]
pub enum ImageDecodeError {
    #[error("invalid image header: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid or unsupported image: {0}")]
    Image(#[from] image::ImageError),
    #[error("image dimensions exceed the configured safety limit")]
    TooLarge,
}

/// Inspect image dimensions before decoding pixels, then decode supported raster formats.
pub fn decode_image(bytes: &[u8]) -> Result<DynamicImage, ImageDecodeError> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let (width, height) = reader.into_dimensions()?;
    if width == 0
        || height == 0
        || width > MAX_IMAGE_SIDE
        || height > MAX_IMAGE_SIDE
        || (width as u64) * (height as u64) > MAX_IMAGE_PIXELS
    {
        return Err(ImageDecodeError::TooLarge);
    }
    Ok(image::load_from_memory(bytes)?)
}

/// Run the deterministic CPU recognizer on an already decoded image.
pub fn recognize(
    image: &DynamicImage,
    options: &OcrOptions,
) -> Result<OcrResult, OcrError> {
    clearocr_classical::recognize(image, options)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_image_bytes() {
        assert!(decode_image(b"not an image").is_err());
    }
}
