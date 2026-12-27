//! Optional native `PDFium` adapter for bounded local PDF inspection and page rendering.
//!
//! Callers must pass an explicit, trusted `PDFium` library path to [`PdfiumRuntime::bind`].
//! This crate never searches writable directories or downloads a library. It returns
//! page data and the shared core geometry contract without exposing `PDFium` handles.

use std::path::Path;

use clearocr_core::{AffineTransform, PageSource, SourceRect};
use pdfium_render::prelude::{PdfRect, PdfRenderConfig, Pdfium, PdfiumError};
use thiserror::Error;

/// Maximum encoded PDF size accepted by this adapter.
pub const MAX_PDF_BYTES: usize = 64 * 1024 * 1024;
/// Maximum number of pages accepted in a single PDF.
pub const MAX_PDF_PAGES: usize = 500;
/// Maximum width or height of a rendered page in pixels.
pub const MAX_RENDER_SIDE: u32 = 12_000;
/// Maximum number of pixels allocated for a rendered page.
pub const MAX_RENDER_PIXELS: u64 = 16_000_000;
/// Minimum render density accepted by the adapter, in pixels per inch.
pub const MIN_RENDER_DPI: u16 = 36;
/// Maximum render density accepted by the adapter, in pixels per inch.
pub const MAX_RENDER_DPI: u16 = 600;

/// Errors returned by the native PDF adapter.
#[derive(Debug, Error)]
pub enum PdfError {
    /// The PDF input contains no bytes.
    #[error("PDF input is empty")]
    EmptyInput,
    /// The PDF exceeds the encoded byte limit.
    #[error("PDF input exceeds the 64 MiB limit")]
    InputTooLarge,
    /// The document exceeds the page limit.
    #[error("PDF page count exceeds the 500 page limit")]
    TooManyPages,
    /// The parsed PDF contains no addressable pages.
    #[error("PDF contains no pages")]
    NoPages,
    /// The requested page number does not exist.
    #[error("PDF page index is out of range")]
    PageOutOfRange,
    /// The requested rendering density is outside the supported range.
    #[error("render density must be between 36 and 600 DPI")]
    InvalidRenderDpi,
    /// Page metadata cannot be represented safely in the shared contract.
    #[error("PDF page geometry is invalid or exceeds the render budget")]
    InvalidPageGeometry,
    /// PDF page boxes are invalid or the `CropBox` lies outside the `MediaBox`.
    #[error("invalid PDF page boxes: media {media_box:?}, crop {crop_box:?}")]
    InvalidPageBoxes {
        /// Full page box.
        media_box: SourceRect,
        /// Visible page box.
        crop_box: SourceRect,
    },
    /// The explicitly configured `PDFium` library could not be loaded or used.
    #[error("PDFium is unavailable or rejected the operation")]
    Pdfium(#[from] PdfiumError),
    /// The explicitly configured `PDFium` path does not name a file.
    #[error("the configured PDFium library file is missing")]
    LibraryNotFound,
    /// The shared core page geometry rejected the adapter transform.
    #[error("shared PDF page geometry validation failed")]
    InvalidSharedGeometry(#[from] clearocr_core::ContractError),
}

/// Explicitly bound, process-local `PDFium` runtime.
pub struct PdfiumRuntime {
    pdfium: Pdfium,
}

impl PdfiumRuntime {
    /// Loads `PDFium` from one explicitly supplied library file.
    ///
    /// # Errors
    ///
    /// Returns [`PdfError::Pdfium`] if the library cannot be loaded or another `PDFium`
    /// binding has already been initialized in this process.
    pub fn bind(library_path: &Path) -> Result<Self, PdfError> {
        if !library_path.is_file() {
            return Err(PdfError::LibraryNotFound);
        }
        let bindings = Pdfium::bind_to_library(library_path)?;
        Ok(Self {
            pdfium: Pdfium::new(bindings),
        })
    }

    /// Opens bounded in-memory PDF bytes with an optional in-memory password.
    ///
    /// The caller owns password prompting and should not persist the supplied password.
    /// The original input buffer is retained by `PDFium` and is never modified.
    ///
    /// # Errors
    ///
    /// Returns a typed error for empty/oversized input, malformed or encrypted files,
    /// `PDFium` failures, and documents that exceed the page limit.
    pub fn open<'runtime>(
        &'runtime self,
        bytes: Vec<u8>,
        password: Option<&str>,
    ) -> Result<NativePdf<'runtime>, PdfError> {
        if bytes.is_empty() {
            return Err(PdfError::EmptyInput);
        }
        if bytes.len() > MAX_PDF_BYTES {
            return Err(PdfError::InputTooLarge);
        }
        let document = self.pdfium.load_pdf_from_byte_vec(bytes, password)?;
        let page_count = usize::try_from(document.pages().len()).map_err(|_| PdfError::NoPages)?;
        if page_count == 0 {
            return Err(PdfError::NoPages);
        }
        if page_count > MAX_PDF_PAGES {
            return Err(PdfError::TooManyPages);
        }
        Ok(NativePdf { document })
    }
}

/// Open native PDF with page access kept behind the adapter.
pub struct NativePdf<'runtime> {
    document: pdfium_render::prelude::PdfDocument<'runtime>,
}

impl NativePdf<'_> {
    /// Returns the document page count.
    pub fn page_count(&self) -> usize {
        self.document.pages().len().max(0) as usize
    }

    /// Extracts page text in `PDFium`'s content order, without OCR confidence.
    ///
    /// # Errors
    ///
    /// Returns [`PdfError::PageOutOfRange`] or a typed `PDFium` error.
    pub fn extract_embedded_text(&self, page_index: usize) -> Result<String, PdfError> {
        let page = self.page(page_index)?;
        let crop = source_rect(crop_box_rect(&page)?);
        let crop_rect = PdfRect::new_from_values(
            crop.y as f32,
            crop.x as f32,
            (crop.y + crop.height) as f32,
            (crop.x + crop.width) as f32,
        );
        let text = page.text()?;
        Ok(text.inside_rect(crop_rect))
    }

    /// Renders one page to bounded RGBA pixels and returns reversible PDF geometry.
    ///
    /// # Errors
    ///
    /// Returns a typed error for page index, invalid geometry, excessive resource
    /// requirements, unsupported DPI, or `PDFium` rendering failure.
    pub fn render_page(&self, page_index: usize, dpi: u16) -> Result<RenderedPage, PdfError> {
        if !(MIN_RENDER_DPI..=MAX_RENDER_DPI).contains(&dpi) {
            return Err(PdfError::InvalidRenderDpi);
        }
        let page = self.page(page_index)?;
        let metadata = page_metadata(&page)?;
        let (render_width, render_height) =
            bounded_render_size(metadata.crop_box, metadata.rotation_degrees, dpi)?;
        let target_width =
            i32::try_from(render_width).map_err(|_| PdfError::InvalidPageGeometry)?;
        let target_height =
            i32::try_from(render_height).map_err(|_| PdfError::InvalidPageGeometry)?;
        let bitmap = page.render_with_config(
            &PdfRenderConfig::new().set_fixed_size(target_width, target_height),
        )?;
        let image = bitmap.as_image()?.to_rgba8();
        let width = image.width();
        let height = image.height();
        let source = pdf_source(metadata, width, height, dpi)?;
        Ok(RenderedPage {
            width,
            height,
            rgba: image.into_raw(),
            source,
        })
    }

    fn page(&self, page_index: usize) -> Result<pdfium_render::prelude::PdfPage<'_>, PdfError> {
        if page_index >= self.page_count() {
            return Err(PdfError::PageOutOfRange);
        }
        let page_index = i32::try_from(page_index).map_err(|_| PdfError::PageOutOfRange)?;
        Ok(self.document.pages().get(page_index)?)
    }
}

/// Bounded rendered pixels and their validated mapping to the original PDF page.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderedPage {
    /// Raster width in pixels.
    pub width: u32,
    /// Raster height in pixels.
    pub height: u32,
    /// RGBA8 pixels in row-major order.
    pub rgba: Vec<u8>,
    /// Shared PDF source metadata and raster-to-PDF transform.
    pub source: PageSource,
}

#[derive(Debug, Clone, Copy)]
struct PageMetadata {
    media_box: SourceRect,
    crop_box: SourceRect,
    rotation_degrees: u16,
}

/// Returns the page crop box, falling back to the media box when the page
/// declares no explicit `/CropBox`.
///
/// Per the PDF specification the crop box defaults to the media box; `PDFium`'s
/// `FPDF_GetPageCropBox` reports an error for pages without an explicit crop
/// box, which must not be treated as a fatal document error.
fn crop_box_rect(
    page: &pdfium_render::prelude::PdfPage<'_>,
) -> Result<pdfium_render::prelude::PdfRect, PdfError> {
    match page.boundaries().crop() {
        Ok(crop) => Ok(crop.bounds),
        Err(_) => Ok(page.boundaries().media()?.bounds),
    }
}

fn page_metadata(page: &pdfium_render::prelude::PdfPage<'_>) -> Result<PageMetadata, PdfError> {
    let media_box = source_rect(page.boundaries().media()?.bounds);
    let rotation_degrees = page.rotation()?.as_degrees() as u16;
    let mut crop_box = source_rect(crop_box_rect(page)?);
    // PDFium exposes the crop boundary in displayed orientation, while the media
    // boundary and the shared contract use the PDF's unrotated page coordinate space.
    if matches!(rotation_degrees, 90 | 270) {
        std::mem::swap(&mut crop_box.width, &mut crop_box.height);
    }
    if !media_box.is_valid() || !crop_box.is_valid() || !media_box_contains(media_box, crop_box) {
        return Err(PdfError::InvalidPageBoxes {
            media_box,
            crop_box,
        });
    }
    if !matches!(rotation_degrees, 0 | 90 | 180 | 270) {
        return Err(PdfError::InvalidPageGeometry);
    }
    Ok(PageMetadata {
        media_box,
        crop_box,
        rotation_degrees,
    })
}

fn source_rect(rect: pdfium_render::prelude::PdfRect) -> SourceRect {
    let left = f64::from(rect.left().value);
    let bottom = f64::from(rect.bottom().value);
    let right = f64::from(rect.right().value);
    let top = f64::from(rect.top().value);
    SourceRect {
        x: left,
        y: bottom,
        width: right - left,
        height: top - bottom,
    }
}

fn media_box_contains(media: SourceRect, crop: SourceRect) -> bool {
    let epsilon = 1e-4;
    crop.x >= media.x - epsilon
        && crop.y >= media.y - epsilon
        && crop.x + crop.width <= media.x + media.width + epsilon
        && crop.y + crop.height <= media.y + media.height + epsilon
}

fn bounded_render_size(crop: SourceRect, rotation: u16, dpi: u16) -> Result<(u32, u32), PdfError> {
    if !crop.is_valid() || !matches!(rotation, 0 | 90 | 180 | 270) {
        return Err(PdfError::InvalidPageGeometry);
    }
    let (width_points, height_points) = if matches!(rotation, 90 | 270) {
        (crop.height, crop.width)
    } else {
        (crop.width, crop.height)
    };
    let pixels_per_point = f64::from(dpi) / 72.0;
    let area_scale = (MAX_RENDER_PIXELS as f64 / (width_points * height_points)).sqrt();
    let side_scale = f64::from(MAX_RENDER_SIDE) / width_points.max(height_points);
    let scale = pixels_per_point.min(area_scale).min(side_scale);
    let width = (width_points * scale).floor().max(1.0) as u32;
    let height = (height_points * scale).floor().max(1.0) as u32;
    if u64::from(width) * u64::from(height) > MAX_RENDER_PIXELS
        || width > MAX_RENDER_SIDE
        || height > MAX_RENDER_SIDE
    {
        return Err(PdfError::InvalidPageGeometry);
    }
    Ok((width, height))
}

fn pdf_source(
    metadata: PageMetadata,
    width: u32,
    height: u32,
    dpi: u16,
) -> Result<PageSource, PdfError> {
    if width == 0 || height == 0 {
        return Err(PdfError::InvalidPageGeometry);
    }
    let crop = metadata.crop_box;
    let raster_width = f64::from(width);
    let raster_height = f64::from(height);
    let transform = match metadata.rotation_degrees {
        0 => AffineTransform {
            xx: crop.width / raster_width,
            xy: 0.0,
            x0: crop.x,
            yx: 0.0,
            yy: -crop.height / raster_height,
            y0: crop.y + crop.height,
        },
        90 => AffineTransform {
            xx: 0.0,
            xy: crop.height / raster_width,
            x0: crop.x,
            yx: crop.width / raster_height,
            yy: 0.0,
            y0: crop.y,
        },
        180 => AffineTransform {
            xx: -crop.width / raster_width,
            xy: 0.0,
            x0: crop.x + crop.width,
            yx: 0.0,
            yy: crop.height / raster_height,
            y0: crop.y,
        },
        270 => AffineTransform {
            xx: 0.0,
            xy: -crop.height / raster_width,
            x0: crop.x + crop.width,
            yx: -crop.width / raster_height,
            yy: 0.0,
            y0: crop.y + crop.height,
        },
        _ => return Err(PdfError::InvalidPageGeometry),
    };
    let source = PageSource::Pdf {
        media_box: metadata.media_box,
        crop_box: crop,
        rotation_degrees: metadata.rotation_degrees,
        render_dpi: dpi,
        raster_to_pdf: transform,
    };
    source.validate(width, height)?;
    Ok(source)
}

#[cfg(test)]
mod tests {
    use super::{
        bounded_render_size, pdf_source, PageMetadata, PdfError, PdfiumRuntime, MAX_RENDER_PIXELS,
    };
    use clearocr_core::SourceRect;
    use std::path::Path;

    #[test]
    fn scales_large_pages_to_render_budget() {
        let page = SourceRect {
            x: 0.0,
            y: 0.0,
            width: 20_000.0,
            height: 20_000.0,
        };
        let (width, height) = bounded_render_size(page, 0, 300).unwrap_or_default();
        assert!(width > 0 && height > 0);
        assert!(u64::from(width) * u64::from(height) <= MAX_RENDER_PIXELS);
        assert!(width <= super::MAX_RENDER_SIDE && height <= super::MAX_RENDER_SIDE);
    }

    #[test]
    fn rotation_transforms_map_raster_corners_to_crop_box() {
        let media = SourceRect {
            x: 0.0,
            y: 0.0,
            width: 500.0,
            height: 800.0,
        };
        let crop = SourceRect {
            x: 20.0,
            y: 30.0,
            width: 400.0,
            height: 700.0,
        };
        for rotation in [0, 90, 180, 270] {
            let width = if matches!(rotation, 90 | 270) {
                700
            } else {
                400
            };
            let height = if matches!(rotation, 90 | 270) {
                400
            } else {
                700
            };
            let source = pdf_source(
                PageMetadata {
                    media_box: media,
                    crop_box: crop,
                    rotation_degrees: rotation,
                },
                width,
                height,
                144,
            );
            assert!(source.is_ok());
            if let Ok(source) = source {
                assert!(source.validate(width, height).is_ok());
            }
        }
    }

    #[test]
    fn missing_explicit_library_is_a_clear_runtime_error() {
        let result = PdfiumRuntime::bind(Path::new("/path/that/does/not/exist/pdfium"));
        assert!(matches!(result, Err(PdfError::LibraryNotFound)));
    }
}
