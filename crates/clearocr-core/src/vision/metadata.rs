//! Deterministic image metadata.
//!
//! Metadata reports what the decoder actually observed. It never fabricates
//! values that were not extracted (for example DPI or EXIF orientation are
//! reported as unavailable in this build rather than guessed).

use image::{DynamicImage, GenericImageView};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Safe, deterministic facts about a decoded image.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ImageMetadata {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Container format sniffed from the encoded bytes, if recognized.
    pub format: Option<String>,
    /// Pixel layout reported by the decoder (for example `luma8`, `rgb8`).
    pub color_mode: String,
    /// Whether the decoded raster carries an alpha channel.
    pub has_alpha: bool,
    /// EXIF orientation if extracted. `None` means not extracted in this build.
    pub orientation: Option<u8>,
}

impl ImageMetadata {
    /// Width divided by height as a floating-point ratio, or `None` if the
    /// height is zero (defensive; decoders reject zero dimensions upstream).
    pub fn aspect_ratio(&self) -> Option<f32> {
        if self.height == 0 {
            None
        } else {
            Some(self.width as f32 / self.height as f32)
        }
    }

    /// Whether the image is wider than it is tall.
    pub fn is_landscape(&self) -> bool {
        self.width > self.height
    }

    /// Whether the image is taller than it is wide.
    pub fn is_portrait(&self) -> bool {
        self.height > self.width
    }
}

/// Map a decoded image to a stable color-mode name.
pub fn color_mode_name(image: &DynamicImage) -> &'static str {
    match image {
        DynamicImage::ImageLuma8(_) => "luma8",
        DynamicImage::ImageLuma16(_) => "luma16",
        DynamicImage::ImageLumaA8(_) => "luma8a",
        DynamicImage::ImageLumaA16(_) => "luma16a",
        DynamicImage::ImageRgb8(_) => "rgb8",
        DynamicImage::ImageRgb16(_) => "rgb16",
        DynamicImage::ImageRgba8(_) => "rgba8",
        DynamicImage::ImageRgba16(_) => "rgba16",
        _ => "unknown",
    }
}

/// Whether the decoded raster carries an alpha channel.
pub fn has_alpha(image: &DynamicImage) -> bool {
    matches!(
        image,
        DynamicImage::ImageLumaA8(_)
            | DynamicImage::ImageLumaA16(_)
            | DynamicImage::ImageRgba8(_)
            | DynamicImage::ImageRgba16(_)
    )
}

/// Extract deterministic metadata from an already decoded image.
///
/// `format` is the container format sniffed from the encoded bytes by the
/// caller; pass `None` when the format could not be determined.
pub fn extract(image: &DynamicImage, format: Option<String>) -> ImageMetadata {
    let (width, height) = image.dimensions();
    ImageMetadata {
        width,
        height,
        format,
        color_mode: color_mode_name(image).to_string(),
        has_alpha: has_alpha(image),
        // EXIF orientation is not parsed in this build; report it honestly as
        // unavailable rather than fabricating a value.
        orientation: None,
    }
}

/// Sniff the container format from encoded bytes without decoding pixels.
///
/// Returns `None` when the format cannot be recognized. This never trusts the
/// file extension or MIME type.
pub fn sniff_format(bytes: &[u8]) -> Option<String> {
    let format = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .format()?;
    Some(format!("{format:?}").to_lowercase())
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::assert_is_empty,
    clippy::redundant_closure_for_method_calls
)]
mod tests {
    use super::*;
    use image::{GrayImage, ImageFormat, Luma, RgbaImage};
    use std::io::Cursor;

    fn png_bytes(image: &DynamicImage) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    #[test]
    fn extracts_dimensions_and_color_mode() {
        let image = DynamicImage::ImageLuma8(GrayImage::from_pixel(10, 20, Luma([0])));
        let metadata = extract(&image, Some("png".into()));
        assert_eq!(metadata.width, 10);
        assert_eq!(metadata.height, 20);
        assert_eq!(metadata.color_mode, "luma8");
        assert!(!metadata.has_alpha);
        assert!(metadata.orientation.is_none());
    }

    #[test]
    fn detects_alpha_channel() {
        let image =
            DynamicImage::ImageRgba8(RgbaImage::from_pixel(4, 4, image::Rgba([0, 0, 0, 0])));
        let metadata = extract(&image, None);
        assert!(metadata.has_alpha);
        assert_eq!(metadata.color_mode, "rgba8");
    }

    #[test]
    fn aspect_ratio_and_orientation() {
        let image = DynamicImage::ImageLuma8(GrayImage::from_pixel(40, 10, Luma([0])));
        let metadata = extract(&image, None);
        assert!((metadata.aspect_ratio().unwrap() - 4.0).abs() < 1e-6);
        assert!(metadata.is_landscape());
        assert!(!metadata.is_portrait());
    }

    #[test]
    fn sniffs_png_format() {
        let image = DynamicImage::ImageLuma8(GrayImage::from_pixel(2, 2, Luma([0])));
        let bytes = png_bytes(&image);
        assert_eq!(sniff_format(&bytes).as_deref(), Some("png"));
    }

    #[test]
    fn sniff_rejects_non_image() {
        assert!(sniff_format(b"not an image").is_none());
    }
}
