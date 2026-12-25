//! WebAssembly binding for `ClearOCR`.
//!
//! Exposes OCR recognition to JavaScript via `wasm-bindgen`.

#![deny(missing_docs)]

use clearocr_app::OcrService;
use clearocr_core::{decode_image, AffineTransform, OcrOptions, PageSource};
use image::{DynamicImage, GenericImageView, ImageFormat};
use std::io::Cursor;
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
    recognize_image_prepared_json(bytes, min_score, 0, 0, -1)
}

/// Recognize encoded image bytes with bounded, dimension-preserving tonal preparation.
///
/// Brightness and contrast use signed integer adjustments in `[-100, 100]`.
/// A threshold of `-1` disables fixed thresholding; `0..=255` applies it after
/// luma conversion. The original bytes remain caller-owned and unchanged.
/// Preparation preserves image dimensions and therefore keeps the raster-to-
/// source coordinate mapping unchanged.
///
/// # Errors
///
/// Returns an error if the image, recognition score, brightness, contrast or
/// threshold is invalid, or if preprocessing/recognition fails.
pub fn recognize_image_prepared_json(
    bytes: &[u8],
    min_score: f32,
    brightness: i16,
    contrast: i16,
    threshold: i16,
) -> Result<String, String> {
    recognize_image_prepared_with_rotation_json(
        bytes, min_score, brightness, contrast, threshold, 0,
    )
}

/// Recognize encoded image bytes with tonal preparation and reversible right-angle rotation.
///
/// `rotation_degrees` is clockwise and must be one of `0`, `90`, `180` or `270`.
/// Recognition regions are mapped back to the original source raster using the
/// existing schema-v2 affine source mapping. The caller's bytes remain unchanged.
///
/// # Errors
///
/// Returns an error when any preparation value is invalid, image decoding or
/// recognition fails, or the resulting source mapping is invalid.
pub fn recognize_image_prepared_with_rotation_json(
    bytes: &[u8],
    min_score: f32,
    brightness: i16,
    contrast: i16,
    threshold: i16,
    rotation_degrees: u16,
) -> Result<String, String> {
    if bytes.len() > 12 * 1024 * 1024 {
        return Err("Image payload exceeds the 12 MiB limit".to_owned());
    }
    if !min_score.is_finite() || !(0.0..=1.0).contains(&min_score) {
        return Err("min_score must be finite and between 0 and 1".to_owned());
    }
    if !(-100..=100).contains(&brightness) || !(-100..=100).contains(&contrast) {
        return Err("brightness and contrast must be between -100 and 100".to_owned());
    }
    if !(-1..=255).contains(&threshold) {
        return Err("threshold must be -1 or between 0 and 255".to_owned());
    }
    if !matches!(rotation_degrees, 0 | 90 | 180 | 270) {
        return Err("rotation_degrees must be 0, 90, 180 or 270".to_owned());
    }

    let prepared;
    let input = if brightness != 0 || contrast != 0 || threshold >= 0 {
        prepared = prepare_image(bytes, brightness, contrast, threshold, rotation_degrees)?;
        prepared.as_slice()
    } else if rotation_degrees != 0 {
        prepared = rotate_image(bytes, rotation_degrees)?;
        prepared.as_slice()
    } else {
        bytes
    };

    let service = OcrService::new(OcrOptions {
        min_glyph_score: min_score,
        ..Default::default()
    });
    let mut document = service
        .recognize_document(input, "wasm-document")
        .map_err(|error| error.to_string())?;
    if rotation_degrees != 0 {
        map_document_to_source(&mut document, bytes, rotation_degrees)?;
    }
    if brightness != 0 || contrast != 0 || threshold >= 0 {
        document.provenance.transforms.push("grayscale".to_owned());
        if brightness != 0 {
            document
                .provenance
                .transforms
                .push(format!("brightness:{brightness}"));
        }
        if contrast != 0 {
            document
                .provenance
                .transforms
                .push(format!("contrast:{contrast}"));
        }
        if threshold >= 0 {
            document
                .provenance
                .transforms
                .push(format!("threshold:{threshold}"));
        }
    }
    if rotation_degrees != 0 {
        document
            .provenance
            .transforms
            .push(format!("rotate_clockwise:{rotation_degrees}"));
    }
    document
        .validate()
        .map_err(|error| format!("prepared result violates the document contract: {error}"))?;
    serde_json::to_string(&document).map_err(|error| error.to_string())
}

fn map_document_to_source(
    document: &mut clearocr_core::OcrDocument,
    bytes: &[u8],
    rotation_degrees: u16,
) -> Result<(), String> {
    let (width, height) = decode_image(bytes)
        .map_err(|error| error.to_string())?
        .dimensions();
    let raster_to_source = rotation_transform(rotation_degrees, width, height)?;
    for page in &mut document.pages {
        page.source = PageSource::Raster {
            source_width: width,
            source_height: height,
            raster_to_source,
        };
    }
    Ok(())
}

fn rotation_transform(
    rotation_degrees: u16,
    width: u32,
    height: u32,
) -> Result<AffineTransform, String> {
    Ok(match rotation_degrees {
        90 => AffineTransform {
            xx: 0.0,
            xy: 1.0,
            yx: -1.0,
            yy: 0.0,
            x0: 0.0,
            y0: f64::from(height),
        },
        180 => AffineTransform {
            xx: -1.0,
            xy: 0.0,
            yx: 0.0,
            yy: -1.0,
            x0: f64::from(width),
            y0: f64::from(height),
        },
        270 => AffineTransform {
            xx: 0.0,
            xy: -1.0,
            yx: 1.0,
            yy: 0.0,
            x0: f64::from(width),
            y0: 0.0,
        },
        _ => return Err("rotation_degrees must be 90, 180 or 270".to_owned()),
    })
}

fn prepare_image(
    bytes: &[u8],
    brightness: i16,
    contrast: i16,
    threshold: i16,
    rotation_degrees: u16,
) -> Result<Vec<u8>, String> {
    let tonal = if brightness != 0 || contrast != 0 || threshold >= 0 {
        prepare_tonal_image(bytes, brightness, contrast, threshold)?
    } else {
        bytes.to_vec()
    };
    if rotation_degrees == 0 {
        return Ok(tonal);
    }
    rotate_image(&tonal, rotation_degrees)
}

fn rotate_image(bytes: &[u8], rotation_degrees: u16) -> Result<Vec<u8>, String> {
    let image = decode_image(bytes).map_err(|error| error.to_string())?;
    let rotated = match rotation_degrees {
        90 => image.rotate90(),
        180 => image.rotate180(),
        270 => image.rotate270(),
        _ => return Err("rotation_degrees must be 0, 90, 180 or 270".to_owned()),
    };
    let mut output = Cursor::new(Vec::new());
    rotated
        .write_to(&mut output, ImageFormat::Png)
        .map_err(|error| error.to_string())?;
    let prepared = output.into_inner();
    if prepared.len() > 12 * 1024 * 1024 {
        return Err("Prepared image exceeds the 12 MiB processing limit".to_owned());
    }
    Ok(prepared)
}

fn prepare_tonal_image(
    bytes: &[u8],
    brightness: i16,
    contrast: i16,
    threshold: i16,
) -> Result<Vec<u8>, String> {
    let image = decode_image(bytes).map_err(|error| error.to_string())?;
    let (width, height) = image.dimensions();
    let mut gray = image.to_luma8();
    let contrast = f64::from(contrast);
    let factor = (259.0 * (contrast + 255.0)) / (255.0 * (259.0 - contrast));
    for pixel in gray.pixels_mut() {
        let adjusted = (factor * (f64::from(pixel[0]) - 128.0) + 128.0 + f64::from(brightness))
            .round()
            .clamp(0.0, 255.0) as u8;
        pixel[0] = if threshold >= 0 {
            if adjusted < threshold as u8 {
                0
            } else {
                255
            }
        } else {
            adjusted
        };
    }
    if gray.dimensions() != (width, height) {
        return Err("Image preparation changed source dimensions".to_owned());
    }
    let mut output = Cursor::new(Vec::new());
    DynamicImage::ImageLuma8(gray)
        .write_to(&mut output, ImageFormat::Png)
        .map_err(|error| error.to_string())?;
    let prepared = output.into_inner();
    if prepared.len() > 12 * 1024 * 1024 {
        return Err("Prepared image exceeds the 12 MiB processing limit".to_owned());
    }
    Ok(prepared)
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

/// Recognize encoded image bytes with tonal preparation through the shared service.
///
/// # Errors
///
/// Returns a `JsValue` error if preparation or recognition fails.
#[wasm_bindgen]
pub fn recognize_image_prepared(
    bytes: &[u8],
    min_score: f32,
    brightness: i16,
    contrast: i16,
    threshold: i16,
) -> Result<String, JsValue> {
    recognize_image_prepared_json(bytes, min_score, brightness, contrast, threshold)
        .map_err(|message| JsValue::from_str(&message))
}

/// Recognize encoded image bytes with tonal preparation and right-angle rotation.
///
/// # Errors
///
/// Returns a `JsValue` error if preparation, source mapping or recognition fails.
#[wasm_bindgen]
pub fn recognize_image_prepared_with_rotation(
    bytes: &[u8],
    min_score: f32,
    brightness: i16,
    contrast: i16,
    threshold: i16,
    rotation_degrees: u16,
) -> Result<String, JsValue> {
    recognize_image_prepared_with_rotation_json(
        bytes,
        min_score,
        brightness,
        contrast,
        threshold,
        rotation_degrees,
    )
    .map_err(|message| JsValue::from_str(&message))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use clearocr_core::Coordinate;
    use image::{DynamicImage, ImageFormat, Luma};
    use std::io::Cursor;

    fn png_bytes(width: u32, height: u32) -> Vec<u8> {
        let image =
            DynamicImage::ImageLuma8(image::GrayImage::from_pixel(width, height, Luma([255])));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    fn template_a_png() -> Vec<u8> {
        let mut image = image::GrayImage::from_pixel(16, 16, Luma([255]));
        let rows = [
            "01110", "10001", "10001", "11111", "10001", "10001", "10001",
        ];
        for (y, row) in rows.iter().enumerate() {
            for (x, value) in row.chars().enumerate() {
                if value == '1' {
                    image.put_pixel(x as u32 + 2, y as u32 + 2, Luma([0]));
                }
            }
        }
        let mut bytes = Cursor::new(Vec::new());
        DynamicImage::ImageLuma8(image)
            .write_to(&mut bytes, ImageFormat::Png)
            .unwrap();
        bytes.into_inner()
    }

    fn landscape_template_a_png() -> Vec<u8> {
        let mut image = image::GrayImage::from_pixel(20, 16, Luma([255]));
        let rows = [
            "01110", "10001", "10001", "11111", "10001", "10001", "10001",
        ];
        for (y, row) in rows.iter().enumerate() {
            for (x, value) in row.chars().enumerate() {
                if value == '1' {
                    image.put_pixel(x as u32 + 2, y as u32 + 2, Luma([0]));
                }
            }
        }
        let mut bytes = Cursor::new(Vec::new());
        DynamicImage::ImageLuma8(image)
            .write_to(&mut bytes, ImageFormat::Png)
            .unwrap();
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

    #[test]
    fn preparation_preserves_dimensions_and_records_transform_order() {
        let bytes = template_a_png();
        let original = bytes.clone();
        let result = recognize_image_prepared_json(&bytes, 0.66, 12, -8, 128);
        let json: serde_json::Value = serde_json::from_str(&result.unwrap()).unwrap();
        assert_eq!(json["pages"][0]["width"], 16);
        assert_eq!(json["pages"][0]["height"], 16);
        assert_eq!(json["pages"][0]["source"]["source_width"], 16);
        assert_eq!(json["pages"][0]["source"]["source_height"], 16);
        assert_eq!(
            json["provenance"]["transforms"],
            serde_json::json!(["grayscale", "brightness:12", "contrast:-8", "threshold:128"])
        );
        assert_eq!(bytes, original);
    }

    #[test]
    fn rejects_out_of_range_preparation_values() {
        let bytes = png_bytes(8, 8);
        assert!(recognize_image_prepared_json(&bytes, 0.66, 101, 0, -1).is_err());
        assert!(recognize_image_prepared_json(&bytes, 0.66, 0, -101, -1).is_err());
        assert!(recognize_image_prepared_json(&bytes, 0.66, 0, 0, 256).is_err());
    }

    #[test]
    fn rotation_swaps_raster_dimensions_and_maps_back_to_original_pixels() {
        let bytes = landscape_template_a_png();
        let result = recognize_image_prepared_with_rotation_json(&bytes, 0.66, 0, 0, -1, 90);
        let json: serde_json::Value = serde_json::from_str(&result.unwrap()).unwrap();
        let page = &json["pages"][0];
        assert_eq!(page["width"], 16);
        assert_eq!(page["height"], 20);
        assert_eq!(page["source"]["source_width"], 20);
        assert_eq!(page["source"]["source_height"], 16);
        assert_eq!(page["source"]["raster_to_source"]["xy"], 1.0);
        assert_eq!(page["source"]["raster_to_source"]["yx"], -1.0);
        assert_eq!(page["source"]["raster_to_source"]["y0"], 16.0);
        assert_eq!(
            json["provenance"]["transforms"],
            serde_json::json!(["rotate_clockwise:90"])
        );
    }

    #[test]
    fn rejects_non_right_angle_rotation() {
        assert!(
            recognize_image_prepared_with_rotation_json(&png_bytes(8, 8), 0.66, 0, 0, -1, 45)
                .is_err()
        );
    }

    #[test]
    fn rotation_transforms_round_trip_all_source_corners() {
        for rotation in [90, 180, 270] {
            let transform = rotation_transform(rotation, 20, 16).unwrap();
            for point in [
                Coordinate { x: 0.0, y: 0.0 },
                Coordinate { x: 20.0, y: 0.0 },
                Coordinate { x: 0.0, y: 16.0 },
                Coordinate { x: 20.0, y: 16.0 },
            ] {
                let round_trip = transform
                    .inverse_map(transform.map(point).unwrap())
                    .unwrap();
                assert!((round_trip.x - point.x).abs() < 1e-9);
                assert!((round_trip.y - point.y).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn tonal_preparation_applies_brightness_and_fixed_threshold() {
        let mut image = image::GrayImage::new(2, 1);
        image.put_pixel(0, 0, Luma([100]));
        image.put_pixel(1, 0, Luma([200]));
        let mut input = Cursor::new(Vec::new());
        DynamicImage::ImageLuma8(image)
            .write_to(&mut input, ImageFormat::Png)
            .unwrap();

        let prepared = prepare_tonal_image(input.get_ref(), 10, 0, 128).unwrap();
        let result = decode_image(&prepared).unwrap().to_luma8();
        assert_eq!(result.dimensions(), (2, 1));
        assert_eq!(result.get_pixel(0, 0)[0], 0);
        assert_eq!(result.get_pixel(1, 0)[0], 255);
    }
}
