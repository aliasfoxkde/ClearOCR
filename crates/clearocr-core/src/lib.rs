//! Shared image decoding and OCR API used by all `ClearOCR` front ends.

use std::io::Cursor;

pub use clearocr_classical::{GlyphResult, OcrError, OcrOptions, OcrResult};
use image::{DynamicImage, ImageReader};
use thiserror::Error;

const MAX_IMAGE_PIXELS: u64 = 20_000_000;
const MAX_IMAGE_SIDE: u32 = 20_000;

/// Errors returned while inspecting and decoding an untrusted image payload.
#[derive(Debug, Error)]
pub enum ImageDecodeError {
    /// I/O error while reading the image header or data.
    #[error("invalid image header: {0}")]
    Io(#[from] std::io::Error),
    /// The image data is invalid or in an unsupported format.
    #[error("invalid or unsupported image: {0}")]
    Image(#[from] image::ImageError),
    /// The image dimensions exceed the configured safety limit.
    #[error("image dimensions exceed the configured safety limit")]
    TooLarge,
}

/// Inspect image dimensions before decoding pixels, then decode supported raster formats.
///
/// # Errors
///
/// Returns [`ImageDecodeError`] if the image cannot be read, is in an
/// unsupported format, or exceeds the configured dimension/pixel limits.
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
///
/// # Errors
///
/// Returns [`OcrError`] if the image is empty or exceeds size limits.
pub fn recognize(image: &DynamicImage, options: &OcrOptions) -> Result<OcrResult, OcrError> {
    clearocr_classical::recognize(image, options)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use image::{GrayImage, Luma};
    use std::io::Cursor;

    fn png_bytes(width: u32, height: u32) -> Vec<u8> {
        let image = DynamicImage::ImageLuma8(GrayImage::from_pixel(width, height, Luma([255])));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    #[test]
    fn rejects_non_image_bytes() {
        assert!(decode_image(b"not an image").is_err());
    }

    #[test]
    fn accepts_small_valid_image() {
        assert!(decode_image(&png_bytes(16, 16)).is_ok());
    }

    #[test]
    fn rejects_side_over_safety_limit() {
        // 20_001 exceeds MAX_IMAGE_SIDE; header inspection rejects before pixel decode.
        let result = decode_image(&png_bytes(20_001, 8));
        assert!(matches!(result, Err(ImageDecodeError::TooLarge)));
    }

    #[test]
    fn rejects_pixel_count_over_safety_limit() {
        // 5_000 x 5_000 = 25M pixels exceeds MAX_IMAGE_PIXELS (20M).
        let result = decode_image(&png_bytes(5_000, 5_000));
        assert!(matches!(result, Err(ImageDecodeError::TooLarge)));
    }
}
