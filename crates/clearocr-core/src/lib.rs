//! Shared image decoding and OCR API used by all `ClearOCR` front ends.

pub mod contract;
pub mod export;
pub mod extraction;
pub mod extraction_engine;
pub mod extraction_review;
pub mod ir;
pub mod table_provider;

use std::io::Cursor;

pub use clearocr_classical::{BinarizationMode, GlyphResult, OcrError, OcrOptions, OcrResult};
pub use contract::{
    from_classical_result, read_document_json, AcceptanceState, AffineTransform, BoundingBox,
    ContractError, ContractMigrationError, Coordinate, EngineAttempt, EngineDescriptor,
    GlyphRegion, OcrDocument, PageResult, PageSource, Point, Provenance, RouteReason,
    RoutingDecision, SourceRect, TextLine, TextOrigin, Warning, SCHEMA_VERSION,
};
use image::{DynamicImage, ImageReader};
use thiserror::Error;

pub mod vision;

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

    /// Build a structurally valid PNG whose IHDR claims `width` x `height` while
    /// carrying only a minimal (empty) IDAT payload. This mimics a decompression
    /// bomb: a tiny file that would expand to a huge raster if the decoder
    /// trusted the header and allocated pixels before checking the limits.
    fn png_bomb(width: u32, height: u32) -> Vec<u8> {
        fn crc32(data: &[u8]) -> u32 {
            let mut crc = !0u32;
            for &byte in data {
                crc ^= byte as u32;
                for _ in 0..8 {
                    crc = if crc & 1 != 0 {
                        (crc >> 1) ^ 0xEDB8_8320
                    } else {
                        crc >> 1
                    };
                }
            }
            !crc
        }

        let mut bytes = Vec::new();
        bytes.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);

        let mut ihdr = Vec::with_capacity(13);
        ihdr.extend_from_slice(&width.to_be_bytes());
        ihdr.extend_from_slice(&height.to_be_bytes());
        ihdr.push(8); // bit depth
        ihdr.push(0); // color type: grayscale
        ihdr.push(0); // compression
        ihdr.push(0); // filter
        ihdr.push(0); // interlace
        bytes.extend_from_slice(&13u32.to_be_bytes());
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&ihdr);
        let mut crc_input = Vec::with_capacity(17);
        crc_input.extend_from_slice(b"IHDR");
        crc_input.extend_from_slice(&ihdr);
        bytes.extend_from_slice(&crc32(&crc_input).to_be_bytes());

        // Minimal zlib stream (empty stored block) so the PNG is structurally
        // valid enough for header inspection without carrying real pixels.
        let idat: [u8; 6] = [0x78, 0x01, 0x03, 0x00, 0x00, 0x01];
        bytes.extend_from_slice(&(idat.len() as u32).to_be_bytes());
        bytes.extend_from_slice(b"IDAT");
        bytes.extend_from_slice(&idat);
        let mut crc_input = Vec::with_capacity(10);
        crc_input.extend_from_slice(b"IDAT");
        crc_input.extend_from_slice(&idat);
        bytes.extend_from_slice(&crc32(&crc_input).to_be_bytes());

        bytes.extend_from_slice(&0u32.to_be_bytes());
        bytes.extend_from_slice(b"IEND");
        bytes.extend_from_slice(&crc32(b"IEND").to_be_bytes());
        bytes
    }

    #[test]
    fn rejects_decompression_bomb_header_without_allocating() {
        // A 65535 x 65535 header in a ~63-byte file. The dimension guard must
        // reject from the header alone, before any pixel buffer is allocated.
        let bomb = png_bomb(65_535, 65_535);
        assert!(bomb.len() < 128, "bomb header should be tiny");
        let result = decode_image(&bomb);
        assert!(matches!(result, Err(ImageDecodeError::TooLarge)));
    }

    #[test]
    fn rejects_side_over_limit_with_minimal_payload() {
        // Width over MAX_IMAGE_SIDE with a structurally valid minimal payload.
        let result = decode_image(&png_bomb(20_001, 8));
        assert!(matches!(result, Err(ImageDecodeError::TooLarge)));
    }

    #[test]
    fn rejects_pixel_count_over_limit_with_minimal_payload() {
        // 5_000 x 5_000 = 25M pixels exceeds MAX_IMAGE_PIXELS (20M).
        let result = decode_image(&png_bomb(5_000, 5_000));
        assert!(matches!(result, Err(ImageDecodeError::TooLarge)));
    }
}
