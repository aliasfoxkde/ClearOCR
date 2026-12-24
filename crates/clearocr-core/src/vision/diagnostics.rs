//! Deterministic image quality diagnostics.
//!
//! Every signal here is computed from pixel statistics with no learned
//! weights. Estimates are advisory: they are not ground truth and must not be
//! presented as calibrated measurements. Unavailable estimates are reported as
//! `None` rather than fabricated.

use image::GrayImage;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Deterministic quality signals for a decoded image.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct QualityDiagnostics {
    /// Mean luma in `[0, 255]`.
    pub brightness: f32,
    /// Standard deviation of luma; higher means more contrast.
    pub contrast: f32,
    /// Variance of the Laplacian response; higher means sharper.
    pub sharpness: f32,
    /// Fraction of pixels clipped at the extremes (`<= 2` or `>= 253`).
    pub clipping_ratio: f32,
    /// Estimated deskew rotation in degrees, range `[-5, 5]`. `None` when the
    /// estimate is unavailable (e.g. no detectable text structure).
    pub skew_degrees: Option<f32>,
    /// Estimated dominant text height in pixels. `None` when unavailable.
    pub text_scale: Option<f32>,
}

/// Maximum side used for the (expensive) skew search. Keeps the estimate
/// bounded and reproducible regardless of input resolution.
const SKEW_SEARCH_MAX_SIDE: u32 = 128;

/// Skew search range and step, in degrees.
const SKEW_RANGE: f32 = 5.0;
const SKEW_STEP: f32 = 0.5;

/// Compute all deterministic diagnostics from a grayscale raster.
pub fn compute(gray: &GrayImage) -> QualityDiagnostics {
    let (width, height) = gray.dimensions();
    let pixels: Vec<f32> = gray.pixels().map(|p| p[0] as f32).collect();

    let brightness = mean(&pixels);
    let contrast = stddev(&pixels, brightness);
    let sharpness = laplacian_variance(gray);
    let clipping_ratio = clipping(&pixels);

    let threshold = otsu_threshold(gray);
    let binary: Vec<bool> = gray.pixels().map(|p| p[0] <= threshold).collect();

    let skew_degrees = estimate_skew(&binary, width, height);
    let text_scale = estimate_text_scale(&binary, width, height);

    QualityDiagnostics {
        brightness,
        contrast,
        sharpness,
        clipping_ratio,
        skew_degrees,
        text_scale,
    }
}

fn mean(values: &[f32]) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    let sum: f64 = values.iter().map(|&v| v as f64).sum();
    (sum / values.len() as f64) as f32
}

fn stddev(values: &[f32], mean: f32) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    let variance: f64 = values
        .iter()
        .map(|&v| (v as f64 - mean as f64).powi(2))
        .sum::<f64>()
        / values.len() as f64;
    variance.sqrt() as f32
}

/// Variance of the 4-neighbor Laplacian response. A sharpness proxy.
fn laplacian_variance(gray: &GrayImage) -> f32 {
    let (width, height) = gray.dimensions();
    if width < 3 || height < 3 {
        return 0.0;
    }

    let mut responses: Vec<f32> = Vec::with_capacity((width * height) as usize);
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            let center = gray.get_pixel(x, y)[0] as f32;
            let up = gray.get_pixel(x, y - 1)[0] as f32;
            let down = gray.get_pixel(x, y + 1)[0] as f32;
            let left = gray.get_pixel(x - 1, y)[0] as f32;
            let right = gray.get_pixel(x + 1, y)[0] as f32;
            responses.push(up + down + left + right - 4.0 * center);
        }
    }

    let mean = mean(&responses);
    stddev(&responses, mean)
}

fn clipping(pixels: &[f32]) -> f32 {
    if pixels.is_empty() {
        return 0.0;
    }
    let clipped = pixels.iter().filter(|&&v| v <= 2.0 || v >= 253.0).count();
    clipped as f32 / pixels.len() as f32
}

/// Lightweight Otsu threshold on a grayscale image (local copy to avoid
/// coupling diagnostics to the OCR crate).
fn otsu_threshold(gray: &GrayImage) -> u8 {
    let mut histogram = [0u64; 256];
    for pixel in gray.pixels() {
        histogram[pixel[0] as usize] += 1;
    }

    let total = gray.width() as u64 * gray.height() as u64;
    if total == 0 {
        return 0;
    }
    let sum: f64 = histogram
        .iter()
        .enumerate()
        .map(|(index, count)| index as f64 * *count as f64)
        .sum();

    let mut background_weight = 0u64;
    let mut background_sum = 0.0;
    let mut best_variance = -1.0;
    let mut threshold = 0;

    for (index, count) in histogram.iter().enumerate() {
        background_weight += *count;
        if background_weight == 0 {
            continue;
        }
        let foreground_weight = total - background_weight;
        if foreground_weight == 0 {
            break;
        }
        background_sum += index as f64 * *count as f64;
        let mean_background = background_sum / background_weight as f64;
        let mean_foreground = (sum - background_sum) / foreground_weight as f64;
        let variance = background_weight as f64
            * foreground_weight as f64
            * (mean_background - mean_foreground).powi(2);
        if variance > best_variance {
            best_variance = variance;
            threshold = index as u8;
        }
    }
    threshold
}

/// Downsample a binary mask to at most `max_side` using nearest-neighbor.
fn downsample_binary(
    binary: &[bool],
    width: u32,
    height: u32,
    max_side: u32,
) -> (Vec<bool>, u32, u32) {
    let scale = (width.max(height) as f32 / max_side as f32).max(1.0);
    if scale <= 1.0 {
        return (binary.to_vec(), width, height);
    }
    let new_width = ((width as f32 / scale).floor().max(1.0)) as u32;
    let new_height = ((height as f32 / scale).floor().max(1.0)) as u32;
    let mut out = vec![false; (new_width * new_height) as usize];
    for y in 0..new_height {
        for x in 0..new_width {
            let sx = ((x as f32 * scale) as u32).min(width - 1);
            let sy = ((y as f32 * scale) as u32).min(height - 1);
            out[(y * new_width + x) as usize] = binary[(sy * width + sx) as usize];
        }
    }
    (out, new_width, new_height)
}

/// Estimate the deskew angle by maximizing the variance of the row projection
/// profile over a small angle range. Returns the rotation (degrees) that best
/// aligns the dominant text orientation to horizontal, or `None` when no
/// structure is detected.
fn estimate_skew(binary: &[bool], width: u32, height: u32) -> Option<f32> {
    let (small, sw, sh) = downsample_binary(binary, width, height, SKEW_SEARCH_MAX_SIDE);
    let ink_total: usize = small.iter().filter(|&&b| b).count();
    if ink_total < 8 || sw < 4 || sh < 4 {
        return None;
    }

    let mut best_angle = 0.0f32;
    let mut best_variance = -1.0f32;

    let mut angle = -SKEW_RANGE;
    while angle <= SKEW_RANGE + 1e-6 {
        let variance = projection_variance(&small, sw, sh, angle);
        if variance > best_variance {
            best_variance = variance;
            best_angle = angle;
        }
        angle += SKEW_STEP;
    }

    // A flat profile means no reliable orientation signal.
    if best_variance <= 0.0 {
        return None;
    }
    Some(best_angle)
}

/// Variance of the per-row ink counts after rotating by `angle` degrees
/// (nearest-neighbor sampling around the image center).
fn projection_variance(binary: &[bool], width: u32, height: u32, angle: f32) -> f32 {
    let radians = angle.to_radians();
    let cos = radians.cos();
    let sin = radians.sin();
    let cx = width as f32 / 2.0;
    let cy = height as f32 / 2.0;

    let mut row_sums = vec![0u32; height as usize];
    for y in 0..height {
        for x in 0..width {
            if !binary[(y * width + x) as usize] {
                continue;
            }
            // Inverse-rotate the output coordinate to sample the source.
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let sx = (cos * dx + sin * dy + cx).round() as i32;
            let sy = (-sin * dx + cos * dy + cy).round() as i32;
            if sx >= 0 && sy >= 0 && (sx as u32) < width && (sy as u32) < height {
                row_sums[sy as usize] += 1;
            }
        }
    }

    let total: u64 = row_sums.iter().map(|&v| v as u64).sum();
    if total == 0 {
        return 0.0;
    }
    let mean = total as f32 / row_sums.len() as f32;
    let variance: f32 = row_sums
        .iter()
        .map(|&v| (v as f32 - mean).powi(2))
        .sum::<f32>()
        / row_sums.len() as f32;
    variance
}

/// Estimate the dominant text height as the median length of contiguous rows
/// containing ink. Returns `None` when no structure is detected.
fn estimate_text_scale(binary: &[bool], width: u32, height: u32) -> Option<f32> {
    if width == 0 || height == 0 {
        return None;
    }

    let mut runs: Vec<u32> = Vec::new();
    let mut current = 0u32;
    for y in 0..height {
        let row_ink = (0..width)
            .filter(|&x| binary[(y * width + x) as usize])
            .count();
        if row_ink > 0 {
            current += 1;
        } else if current > 0 {
            runs.push(current);
            current = 0;
        }
    }
    if current > 0 {
        runs.push(current);
    }

    // Ignore single-row runs (noise) and require a minimum sample.
    runs.retain(|&run| run >= 2);
    if runs.len() < 2 {
        return None;
    }
    runs.sort_unstable();
    Some(runs[runs.len() / 2] as f32)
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
    use image::Luma;

    fn gray_from_fn(width: u32, height: u32, f: impl Fn(u32, u32) -> u8) -> GrayImage {
        GrayImage::from_fn(width, height, |x, y| Luma([f(x, y)]))
    }

    #[test]
    fn brightness_and_contrast_track_input() {
        let dark = compute(&gray_from_fn(16, 16, |_, _| 10));
        let bright = compute(&gray_from_fn(16, 16, |_, _| 240));
        assert!(dark.brightness < bright.brightness);

        let flat = compute(&gray_from_fn(16, 16, |_, _| 128));
        let varied = compute(&gray_from_fn(
            16,
            16,
            |x, _| if x % 2 == 0 { 0 } else { 255 },
        ));
        assert!(flat.contrast < varied.contrast);
    }

    #[test]
    fn sharpness_higher_for_edges() {
        let flat = compute(&gray_from_fn(32, 32, |_, _| 128));
        let edges = compute(&gray_from_fn(32, 32, |x, y| {
            if (x + y) % 2 == 0 {
                0
            } else {
                255
            }
        }));
        assert!(edges.sharpness > flat.sharpness);
    }

    #[test]
    fn clipping_detects_extremes() {
        let mid = compute(&gray_from_fn(16, 16, |_, _| 128));
        assert_eq!(mid.clipping_ratio, 0.0);
        let clipped = compute(&gray_from_fn(16, 16, |x, _| if x < 8 { 0 } else { 255 }));
        assert!(clipped.clipping_ratio > 0.9);
    }

    #[test]
    fn horizontal_text_has_near_zero_skew() {
        // Three horizontal dark bars on a light background.
        let image = gray_from_fn(64, 48, |_, y| {
            if y == 12 || y == 24 || y == 36 {
                0
            } else {
                255
            }
        });
        let diagnostics = compute(&image);
        let skew = diagnostics.skew_degrees.expect("skew should be estimated");
        assert!(skew.abs() <= 1.0, "skew was {skew}");
    }

    #[test]
    fn blank_image_reports_unavailable_estimates() {
        let image = gray_from_fn(32, 32, |_, _| 255);
        let diagnostics = compute(&image);
        assert!(diagnostics.skew_degrees.is_none());
        assert!(diagnostics.text_scale.is_none());
    }

    #[test]
    fn text_scale_estimates_bar_height() {
        // Bars 4px tall, spaced apart.
        let image = gray_from_fn(32, 40, |_, y| {
            if (10..14).contains(&y) || (20..24).contains(&y) {
                0
            } else {
                255
            }
        });
        let diagnostics = compute(&image);
        let scale = diagnostics
            .text_scale
            .expect("text scale should be estimated");
        assert!((scale - 4.0).abs() <= 1.0, "text_scale was {scale}");
    }

    #[test]
    fn diagnostics_are_deterministic() {
        let image = gray_from_fn(24, 24, |x, y| ((x * 7 + y * 13) % 256) as u8);
        let first = compute(&image);
        let second = compute(&image);
        assert_eq!(first, second);
    }
}
