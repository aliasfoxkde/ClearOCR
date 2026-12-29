//! Deterministic detection postprocessing and recognition decoding.
//!
//! These functions are pure: they depend only on their inputs, never on an
//! ONNX session. Extracting them from [`crate::inference::PpOcrV6`] keeps the
//! geometry and CTC decoding logic unit-testable without model weights or a
//! runtime library.

use image::{imageops, RgbImage};
use ndarray::{Array2, Array4};

/// Detection postprocessing thresholds (matching `PaddleOCR`'s `DBPostProcess` class).
///
/// Probability threshold for binarizing the detection probability map.
pub const DET_THRESH: f32 = 0.2;
/// Minimum mean score for a detected box to be accepted.
pub const DET_BOX_THRESH: f32 = 0.45;
/// Ratio for unclipping detected boxes (expanding them outward).
pub const DET_UNCLIP_RATIO: f32 = 1.4;
/// Minimum side length for a detected box to be accepted.
pub const DET_MIN_SIZE: i32 = 3;

/// Recognition preprocessing parameters.
///
/// Target height for recognition input crops.
pub const REC_H: i32 = 48;
/// Maximum width for recognition input crops.
pub const REC_MAX_W: i32 = 3200;

/// A detected text region with its bounding quadrilateral and confidence.
#[derive(Debug, Clone)]
pub struct DetectedRegion {
    /// Quadrilateral points in image coordinates: [TL, TR, BR, BL].
    pub quad: [[f32; 2]; 4],
    /// Detection confidence score.
    pub score: f32,
}

/// Resize for detection: limit long side, round to multiple of 32.
pub fn det_resize(img: &RgbImage, limit_side_len: u32) -> (RgbImage, f32, f32) {
    let (img_w, img_h) = img.dimensions();
    let max_side = img_w.max(img_h);
    let ratio = if max_side > limit_side_len {
        limit_side_len as f32 / max_side as f32
    } else {
        1.0
    };

    let new_w = ((img_w as f32 * ratio / 32.0).round() as u32 * 32).max(32);
    let new_h = ((img_h as f32 * ratio / 32.0).round() as u32 * 32).max(32);

    let resized = imageops::resize(img, new_w, new_h, imageops::FilterType::Triangle);
    let ratio_h = new_h as f32 / img_h as f32;
    let ratio_w = new_w as f32 / img_w as f32;

    (resized, ratio_h, ratio_w)
}

/// Normalize image: (x/255 - 0.5) / 0.5, BGR CHW format.
pub fn normalize(img: &RgbImage) -> Array4<f32> {
    let (img_w, img_h) = img.dimensions();
    let mut data = Array4::<f32>::zeros((1, 3, img_h as usize, img_w as usize));

    for (x, y, pixel) in img.enumerate_pixels() {
        let [r, g, b] = pixel.0;
        // Convert to BGR and normalize (PaddleOCR convention).
        data[[0, 0, y as usize, x as usize]] = (b as f32 / 255.0 - 0.5) / 0.5;
        data[[0, 1, y as usize, x as usize]] = (g as f32 / 255.0 - 0.5) / 0.5;
        data[[0, 2, y as usize, x as usize]] = (r as f32 / 255.0 - 0.5) / 0.5;
    }

    data
}

/// DB postprocess: extract contours, filter by score, unclip, and scale back.
pub fn db_postprocess(
    pred: &Array4<f32>,
    ratio_h: f32,
    ratio_w: f32,
    orig_w: u32,
    orig_h: u32,
) -> Vec<DetectedRegion> {
    // pred shape: [1, 1, H, W]
    let (_, _, h, w) = pred.dim();
    let pred_data = pred.iter();

    // Threshold to binary mask.
    let mut mask = vec![0u8; h * w];
    for (i, &val) in pred_data.enumerate() {
        if val > DET_THRESH {
            mask[i] = 255;
        }
    }

    // Find contours (simplified: use connected components).
    let contours = find_contours(&mask, w, h);

    let mut results = Vec::new();
    for contour in contours {
        if contour.len() < 3 {
            continue;
        }

        // Get minimum area rectangle.
        let (box_points, min_side) = get_mini_boxes(&contour);
        if min_side < DET_MIN_SIZE as f32 {
            continue;
        }

        // Compute box score.
        let score = box_score_fast(pred, &box_points);
        if score < DET_BOX_THRESH {
            continue;
        }

        // Unclip.
        let unclipped = unclip(&box_points, DET_UNCLIP_RATIO);
        let (final_box, final_side) = get_mini_boxes(&unclipped);
        if final_side < (DET_MIN_SIZE + 2) as f32 {
            continue;
        }

        // Scale back to original coordinates.
        let mut quad = [[0.0f32; 2]; 4];
        for i in 0..4 {
            quad[i][0] = (final_box[i][0] / ratio_w)
                .round()
                .clamp(0.0, orig_w as f32 - 1.0);
            quad[i][1] = (final_box[i][1] / ratio_h)
                .round()
                .clamp(0.0, orig_h as f32 - 1.0);
        }

        results.push(DetectedRegion { quad, score });
    }

    // Sort by top-left corner (y, then x).
    results.sort_by(|a, b| {
        let a_min_y = a.quad.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        let b_min_y = b.quad.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        let cmp_y = a_min_y
            .partial_cmp(&b_min_y)
            .unwrap_or(std::cmp::Ordering::Equal);
        if cmp_y.is_ne() {
            cmp_y
        } else {
            let a_min_x = a.quad.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
            let b_min_x = b.quad.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
            a_min_x
                .partial_cmp(&b_min_x)
                .unwrap_or(std::cmp::Ordering::Equal)
        }
    });

    results
}

/// Find contours in binary mask (simplified connected components).
pub fn find_contours(mask: &[u8], w: usize, h: usize) -> Vec<Vec<[f32; 2]>> {
    // Simple flood-fill based contour extraction.
    let mut visited = vec![false; w * h];
    let mut contours = Vec::new();

    for y in 0..h {
        for x in 0..w {
            let idx = y * w + x;
            if mask[idx] > 0 && !visited[idx] {
                let contour = flood_fill(mask, &mut visited, x, y, w, h);
                if contour.len() >= 3 {
                    contours.push(contour);
                }
            }
        }
    }

    contours
}

/// Flood-fill to extract contour points.
pub fn flood_fill(
    mask: &[u8],
    visited: &mut [bool],
    start_x: usize,
    start_y: usize,
    w: usize,
    h: usize,
) -> Vec<[f32; 2]> {
    let mut stack = vec![(start_x, start_y)];
    let mut points = Vec::new();

    while let Some((x, y)) = stack.pop() {
        let idx = y * w + x;
        if visited[idx] || mask[idx] == 0 {
            continue;
        }
        visited[idx] = true;
        points.push([x as f32, y as f32]);

        // 4-connected neighbors.
        if x > 0 {
            stack.push((x - 1, y));
        }
        if x < w - 1 {
            stack.push((x + 1, y));
        }
        if y > 0 {
            stack.push((x, y - 1));
        }
        if y < h - 1 {
            stack.push((x, y + 1));
        }
    }

    points
}

/// Get minimum area bounding box (simplified: axis-aligned bounding box).
pub fn get_mini_boxes(points: &[[f32; 2]]) -> (Vec<[f32; 2]>, f32) {
    if points.is_empty() {
        return (vec![], 0.0);
    }

    let min_x = points.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
    let max_x = points.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
    let min_y = points.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
    let max_y = points.iter().map(|p| p[1]).fold(f32::MIN, f32::max);

    let box_points = vec![
        [min_x, min_y],
        [max_x, min_y],
        [max_x, max_y],
        [min_x, max_y],
    ];

    let min_side = (max_x - min_x).min(max_y - min_y);
    (box_points, min_side)
}

/// Compute box score (mean probability inside the box).
pub fn box_score_fast(pred: &Array4<f32>, box_points: &[[f32; 2]]) -> f32 {
    let (_, _, pred_h, pred_w) = pred.dim();
    let mut sum = 0.0;
    let mut count = 0;

    let min_x = box_points.iter().map(|p| p[0] as usize).min().unwrap_or(0);
    let max_x = box_points.iter().map(|p| p[0] as usize).max().unwrap_or(0);
    let min_y = box_points.iter().map(|p| p[1] as usize).min().unwrap_or(0);
    let max_y = box_points.iter().map(|p| p[1] as usize).max().unwrap_or(0);

    for y in min_y..=max_y.min(pred_h - 1) {
        for x in min_x..=max_x.min(pred_w - 1) {
            // Simple check: is point inside the bounding box?
            if x >= min_x && x <= max_x && y >= min_y && y <= max_y {
                sum += pred[[0, 0, y, x]];
                count += 1;
            }
        }
    }

    if count == 0 {
        0.0
    } else {
        sum / count as f32
    }
}

/// Unclip polygon (offset outward).
pub fn unclip(poly: &[[f32; 2]], ratio: f32) -> Vec<[f32; 2]> {
    if poly.len() < 3 {
        return poly.to_vec();
    }

    // Compute area and perimeter.
    let mut area = 0.0;
    let mut perimeter = 0.0;
    let n = poly.len();

    for i in 0..n {
        let j = (i + 1) % n;
        area += poly[i][0] * poly[j][1];
        area -= poly[j][0] * poly[i][1];
        let dx = poly[j][0] - poly[i][0];
        let dy = poly[j][1] - poly[i][1];
        perimeter += (dx * dx + dy * dy).sqrt();
    }
    area = (area / 2.0).abs();

    if area <= 0.0 || perimeter <= 0.0 {
        return poly.to_vec();
    }

    let distance = area * ratio / perimeter;

    // Outward normals.
    let mut normals = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        let dx = poly[j][0] - poly[i][0];
        let dy = poly[j][1] - poly[i][1];
        let len = (dx * dx + dy * dy).sqrt();
        if len > 1e-9 {
            normals.push([dy / len, -dx / len]);
        } else {
            normals.push([0.0, 0.0]);
        }
    }

    // Offset each vertex.
    let mut result = Vec::new();
    for i in 0..n {
        let prev = (i + n - 1) % n;
        let bisector = [
            normals[prev][0] + normals[i][0],
            normals[prev][1] + normals[i][1],
        ];
        let denom = bisector[0] * normals[i][0] + bisector[1] * normals[i][1];

        if denom.abs() < 1e-6 {
            result.push([
                poly[i][0] + distance * normals[i][0],
                poly[i][1] + distance * normals[i][1],
            ]);
        } else {
            result.push([
                poly[i][0] + distance * bisector[0] / denom,
                poly[i][1] + distance * bisector[1] / denom,
            ]);
        }
    }

    result
}

/// Perspective-crop a quad, resize to height 48, pad to multiple of 32.
pub fn rec_crop(img: &RgbImage, quad: &[[f32; 2]; 4]) -> Array4<f32> {
    // Order points: TL, TR, BR, BL.
    let ordered = order_points(quad);

    // Compute crop dimensions.
    let w_top =
        ((ordered[1][0] - ordered[0][0]).powi(2) + (ordered[1][1] - ordered[0][1]).powi(2)).sqrt();
    let w_bot =
        ((ordered[2][0] - ordered[3][0]).powi(2) + (ordered[2][1] - ordered[3][1]).powi(2)).sqrt();
    let h_left =
        ((ordered[3][0] - ordered[0][0]).powi(2) + (ordered[3][1] - ordered[0][1]).powi(2)).sqrt();
    let h_right =
        ((ordered[2][0] - ordered[1][0]).powi(2) + (ordered[2][1] - ordered[1][1]).powi(2)).sqrt();

    let crop_w = (w_top.max(w_bot) as i32 + 1).max(1) as u32;
    let crop_h = (h_left.max(h_right) as i32 + 1).max(1) as u32;

    // Simple perspective transform (bilinear interpolation).
    let mut crop = RgbImage::new(crop_w, crop_h);
    for y in 0..crop_h {
        for x in 0..crop_w {
            // Map back to source coordinates (inverse transform).
            let (src_x, src_y) = perspective_transform_inverse(
                x as f32,
                y as f32,
                &ordered,
                crop_w as f32,
                crop_h as f32,
            );

            let px = src_x.round().clamp(0.0, img.width() as f32 - 1.0) as u32;
            let py = src_y.round().clamp(0.0, img.height() as f32 - 1.0) as u32;
            crop.put_pixel(x, y, *img.get_pixel(px, py));
        }
    }

    // Resize to height 48, preserving aspect ratio.
    let new_w =
        ((crop_w as f32 * REC_H as f32 / crop_h as f32).round() as i32).clamp(1, REC_MAX_W) as u32;
    let resized = imageops::resize(&crop, new_w, REC_H as u32, imageops::FilterType::Triangle);

    // Pad width to multiple of 32.
    let pad_w = new_w.div_ceil(32) * 32;
    let mut padded = RgbImage::new(pad_w, REC_H as u32);
    for y in 0..REC_H as u32 {
        for x in 0..new_w {
            padded.put_pixel(x, y, *resized.get_pixel(x, y));
        }
    }

    normalize(&padded)
}

/// Order 4 points: TL, TR, BR, BL.
///
/// # Panics
///
/// Panics if `partial_cmp` returns `None` (only possible with NaN coordinates).
pub fn order_points(pts: &[[f32; 2]; 4]) -> [[f32; 2]; 4] {
    let mut pts = *pts;
    // Sort by sum (x+y) for TL and BR.
    pts.sort_by(|a, b| {
        (a[0] + a[1])
            .partial_cmp(&(b[0] + b[1]))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let tl = pts[0];
    let br = pts[3];
    // Sort remaining by difference (x-y): TR has the largest x-y, BL the smallest.
    let mut mid = [pts[1], pts[2]];
    mid.sort_by(|a, b| {
        (a[0] - a[1])
            .partial_cmp(&(b[0] - b[1]))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let bl = mid[0];
    let tr = mid[1];
    [tl, tr, br, bl]
}

/// Solve an 8x8 linear system `A * h = b` with Gaussian elimination.
///
/// Returns `None` when the matrix is singular (degenerate quad), so callers
/// can fall back instead of dividing by zero. Partial pivoting keeps the
/// solve stable for the small crop-sized quads used here.
fn solve_8x8(a: &[[f64; 8]; 8], b: &[f64; 8]) -> Option<[f64; 8]> {
    // Augmented matrix [A | b].
    let mut m = [[0.0f64; 9]; 8];
    for row in 0..8 {
        m[row][..8].copy_from_slice(&a[row]);
        m[row][8] = b[row];
    }
    for col in 0..8 {
        // Partial pivot: find the row with the largest magnitude in this column.
        let mut pivot = col;
        for row in col + 1..8 {
            if m[row][col].abs() > m[pivot][col].abs() {
                pivot = row;
            }
        }
        if m[pivot][col].abs() < 1e-12 {
            return None;
        }
        m.swap(col, pivot);
        // Eliminate below the pivot.
        for row in col + 1..8 {
            let factor = m[row][col] / m[col][col];
            for k in col..9 {
                m[row][k] -= factor * m[col][k];
            }
        }
    }
    // Back substitution.
    let mut h = [0.0f64; 8];
    for row in (0..8).rev() {
        let mut sum = m[row][8];
        for k in row + 1..8 {
            sum -= m[row][k] * h[k];
        }
        h[row] = sum / m[row][row];
    }
    Some(h)
}

/// Inverse perspective transform: map a destination crop pixel back to the
/// source image through the homography defined by the ordered quad.
///
/// `ordered` is `[TL, TR, BR, BL]` in source coordinates and the crop spans
/// `[0, crop_w) x [0, crop_h)`. The 8-DOF homography (with `h22 = 1`) is
/// solved once per call from the four corner correspondences (direct linear
/// transform); a singular (degenerate) quad falls back to the quad centroid so
/// the caller still receives a finite coordinate.
pub fn perspective_transform_inverse(
    x: f32,
    y: f32,
    ordered: &[[f32; 2]; 4],
    crop_w: f32,
    crop_h: f32,
) -> (f32, f32) {
    // Destination corners of the crop rectangle, matched to the source quad
    // corners TL, TR, BR, BL. Four correspondences give eight equations that
    // fix the eight unknowns (h0..h7, with h8 = 1).
    // Use (crop_w - 1, crop_h - 1) to match OpenCV's getPerspectiveTransform.
    let dst = [
        [0.0f64, 0.0],
        [(crop_w - 1.0) as f64, 0.0],
        [(crop_w - 1.0) as f64, (crop_h - 1.0) as f64],
        [0.0, (crop_h - 1.0) as f64],
    ];
    let mut a = [[0.0f64; 8]; 8];
    let mut bx = [0.0f64; 8];
    let mut by = [0.0f64; 8];
    for (row, dst_pt) in dst.iter().enumerate() {
        let (dx, dy) = (dst_pt[0], dst_pt[1]);
        let src = ordered[row];
        let (sx, sy) = (src[0] as f64, src[1] as f64);
        // x constraint: dx*h0 + dy*h1 + h2 - dx*sx*h6 - dy*sx*h7 = sx
        a[row] = [dx, dy, 1.0, 0.0, 0.0, 0.0, -dx * sx, -dy * sx];
        bx[row] = sx;
        // y constraint: dx*h3 + dy*h4 + h5 - dx*sy*h6 - dy*sy*h7 = sy
        a[row + 4] = [0.0, 0.0, 0.0, dx, dy, 1.0, -dx * sy, -dy * sy];
        by[row] = sy;
    }
    let (Some(hx), Some(hy)) = (solve_8x8(&a, &bx), solve_8x8(&a, &by)) else {
        let cx = ordered.iter().map(|p| p[0]).sum::<f32>() / 4.0;
        let cy = ordered.iter().map(|p| p[1]).sum::<f32>() / 4.0;
        return (cx, cy);
    };
    let xf = x as f64;
    let yf = y as f64;
    let denom = hx[6] * xf + hx[7] * yf + 1.0;
    if denom.abs() < 1e-12 {
        let cx = ordered.iter().map(|p| p[0]).sum::<f32>() / 4.0;
        let cy = ordered.iter().map(|p| p[1]).sum::<f32>() / 4.0;
        return (cx, cy);
    }
    let src_x = (hx[0] * xf + hx[1] * yf + hx[2]) / denom;
    let src_y = (hy[0] * xf + hy[1] * yf + hy[2]) / denom;
    (src_x as f32, src_y as f32)
}

/// CTC decode: greedy argmax with blank (index 0) and repeat suppression.
pub fn ctc_decode(logits: &Array2<f32>, charset: &[String]) -> (String, f32) {
    let (_, num_classes) = logits.dim();
    let seq_len = logits.len_of(ndarray::Axis(0));

    let mut text = String::new();
    let mut confs = Vec::new();
    let mut prev = -1i32;

    for t in 0..seq_len {
        // Find argmax.
        let mut max_idx = 0;
        let mut max_val = f32::MIN;
        for c in 0..num_classes {
            let val = logits[[t, c]];
            if val > max_val {
                max_val = val;
                max_idx = c;
            }
        }

        // Compute softmax for confidence.
        let mut sum_exp = 0.0;
        let mut max_logit = f32::MIN;
        for c in 0..num_classes {
            let val = logits[[t, c]];
            if val > max_logit {
                max_logit = val;
            }
        }
        for c in 0..num_classes {
            sum_exp += (logits[[t, c]] - max_logit).exp();
        }
        // The max logit contributes exp(0) = 1 to sum_exp.
        let prob = 1.0 / sum_exp;

        if max_idx as i32 > 0 && max_idx as i32 != prev {
            let char_idx = max_idx - 1;
            if char_idx < charset.len() {
                text.push_str(&charset[char_idx]);
                confs.push(prob);
            }
        }
        prev = max_idx as i32;
    }

    let mean_conf = if confs.is_empty() {
        0.0
    } else {
        confs.iter().sum::<f32>() / confs.len() as f32
    };

    (text, mean_conf)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::assertions_on_constants,
    clippy::result_large_err
)]
mod tests {
    use super::*;

    #[test]
    fn test_rec_crop_values() {
        // Create a simple test image with known values.
        let mut img = RgbImage::new(100, 100);
        for y in 0..100 {
            for x in 0..100 {
                img.put_pixel(x, y, image::Rgb([255, 255, 255]));
            }
        }

        // Simple axis-aligned quad.
        let quad = [[10.0, 10.0], [50.0, 10.0], [50.0, 30.0], [10.0, 30.0]];

        let crop = rec_crop(&img, &quad);

        // Should be (1, 3, 48, pad_w) where pad_w is multiple of 32.
        // Quad is 40px wide, 20px tall. Resize to height 48: width = 40 * 48 / 20 = 96.
        // 96 is already a multiple of 32, so no padding needed.
        assert_eq!(crop.dim(), (1, 3, 48, 96));

        // White image should normalize to (1.0 - 0.5) / 0.5 = 1.0
        let min_val = crop.iter().fold(f32::INFINITY, |a, &b| a.min(b));
        let max_val = crop.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));

        // The crop should be mostly white (1.0) with some black padding (0.0).
        assert!(max_val > 0.9, "Expected mostly white, got max {}", max_val);
        assert!(
            min_val < -0.9,
            "Expected some black padding, got min {}",
            min_val
        );
    }

    #[test]
    fn det_resize_limits_long_side_and_rounds_to_32() {
        let img = RgbImage::new(1000, 100);
        let (resized, ratio_h, ratio_w) = det_resize(&img, 320);
        assert!(resized.width() <= 320);
        assert_eq!(resized.width() % 32, 0);
        assert_eq!(resized.height() % 32, 0);
        assert!(ratio_w > 0.0 && ratio_w <= 1.0);
        assert!(ratio_h > 0.0 && ratio_h <= 1.0);
    }

    #[test]
    fn det_resize_keeps_small_image() {
        let img = RgbImage::new(64, 64);
        let (resized, _, _) = det_resize(&img, 960);
        assert_eq!(resized.dimensions(), (64, 64));
    }

    #[test]
    fn normalize_converts_to_bgr_chw() {
        let mut img = RgbImage::new(2, 2);
        img.put_pixel(0, 0, image::Rgb([255, 0, 0])); // red
        let data = normalize(&img);
        assert_eq!(data.dim(), (1, 3, 2, 2));
        // BGR order: Blue channel (index 0) at (0,0) should be (0/255 - 0.5)/0.5 = -1.0
        assert!((data[[0, 0, 0, 0]] + 1.0).abs() < 1e-6);
        // Red channel (index 2) at (0,0) should be (255/255 - 0.5)/0.5 = 1.0
        assert!((data[[0, 2, 0, 0]] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn order_points_sorts_corners() {
        let pts = [[10.0, 10.0], [0.0, 0.0], [10.0, 0.0], [0.0, 10.0]];
        let ordered = order_points(&pts);
        // Layout is [TL, TR, BR, BL].
        assert_eq!(ordered[0], [0.0, 0.0]); // TL
        assert_eq!(ordered[1], [10.0, 0.0]); // TR
        assert_eq!(ordered[2], [10.0, 10.0]); // BR
        assert_eq!(ordered[3], [0.0, 10.0]); // BL
    }

    #[test]
    fn perspective_inverse_maps_axis_aligned_quad_corners() {
        // An axis-aligned quad [TL, TR, BR, BL] = [(10,10),(90,10),(90,40),(10,40)]
        // with a crop of the same size must map each crop corner back to the
        // matching source corner.
        // Note: We use (crop_w - 1, crop_h - 1) to match OpenCV's convention.
        let ordered = [[10.0, 10.0], [90.0, 10.0], [90.0, 40.0], [10.0, 40.0]];
        let crop_w = 80.0;
        let crop_h = 30.0;
        // TL of crop -> TL of quad.
        let (sx, sy) = perspective_transform_inverse(0.0, 0.0, &ordered, crop_w, crop_h);
        assert!((sx - 10.0).abs() < 0.5, "TL x: {sx}");
        assert!((sy - 10.0).abs() < 0.5, "TL y: {sy}");
        // TR of crop (at crop_w - 1) -> TR of quad.
        let (sx, sy) = perspective_transform_inverse(crop_w - 1.0, 0.0, &ordered, crop_w, crop_h);
        assert!((sx - 90.0).abs() < 0.5, "TR x: {sx}");
        assert!((sy - 10.0).abs() < 0.5, "TR y: {sy}");
        // BL of crop (at crop_h - 1) -> BL of quad.
        let (sx, sy) = perspective_transform_inverse(0.0, crop_h - 1.0, &ordered, crop_w, crop_h);
        assert!((sx - 10.0).abs() < 0.5, "BL x: {sx}");
        assert!((sy - 40.0).abs() < 0.5, "BL y: {sy}");
    }

    #[test]
    fn perspective_inverse_maps_interior_point() {
        // The centre of an axis-aligned crop maps to the centre of the quad.
        // Crop spans [0, crop_w-1] x [0, crop_h-1], so centre is at ((crop_w-1)/2, (crop_h-1)/2).
        let ordered = [[10.0, 10.0], [90.0, 10.0], [90.0, 40.0], [10.0, 40.0]];
        let (sx, sy) = perspective_transform_inverse(39.5, 14.5, &ordered, 80.0, 30.0);
        assert!((sx - 50.0).abs() < 0.5, "centre x: {sx}");
        assert!((sy - 25.0).abs() < 0.5, "centre y: {sy}");
    }

    #[test]
    fn perspective_inverse_handles_perspective_quad() {
        // A trapezoid (top wider than bottom) must still map corners correctly.
        // Note: We use (crop_w - 1, crop_h - 1) to match OpenCV's convention.
        let ordered = [[20.0, 10.0], [80.0, 10.0], [70.0, 40.0], [30.0, 40.0]];
        let crop_w = 60.0;
        let crop_h = 30.0;
        let (sx, sy) = perspective_transform_inverse(0.0, 0.0, &ordered, crop_w, crop_h);
        assert!((sx - 20.0).abs() < 0.5, "TL x: {sx}");
        assert!((sy - 10.0).abs() < 0.5, "TL y: {sy}");
        let (sx, sy) = perspective_transform_inverse(crop_w - 1.0, 0.0, &ordered, crop_w, crop_h);
        assert!((sx - 80.0).abs() < 0.5, "TR x: {sx}");
        assert!((sy - 10.0).abs() < 0.5, "TR y: {sy}");
    }

    #[test]
    fn perspective_inverse_degenerate_quad_falls_back_to_centroid() {
        // A fully collapsed quad (all points identical) is singular; the
        // transform must fall back to the centroid rather than panic or NaN.
        let ordered = [[50.0, 50.0], [50.0, 50.0], [50.0, 50.0], [50.0, 50.0]];
        let (sx, sy) = perspective_transform_inverse(10.0, 10.0, &ordered, 20.0, 20.0);
        assert!((sx - 50.0).abs() < 0.5, "centroid x: {sx}");
        assert!((sy - 50.0).abs() < 0.5, "centroid y: {sy}");
        assert!(sx.is_finite() && sy.is_finite());
    }

    #[test]
    fn get_mini_boxes_empty_returns_zero() {
        let (box_points, min_side) = get_mini_boxes(&[]);
        assert_eq!(box_points.len(), 0);
        assert_eq!(min_side, 0.0);
    }

    #[test]
    fn get_mini_boxes_computes_bounds() {
        let points = [[1.0, 2.0], [5.0, 3.0], [3.0, 8.0]];
        let (box_points, min_side) = get_mini_boxes(&points);
        assert_eq!(box_points.len(), 4);
        assert_eq!(min_side, 4.0); // min(5-1, 8-2) = min(4, 6) = 4
    }

    #[test]
    fn unclip_expands_polygon() {
        let poly = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let unclipped = unclip(&poly, 1.0);
        assert_eq!(unclipped.len(), 4);
        // Unclipped should be larger than original
        let orig_area = 100.0;
        let unclipped_area = {
            let mut area = 0.0;
            for i in 0..4 {
                let j = (i + 1) % 4;
                area += unclipped[i][0] * unclipped[j][1];
                area -= unclipped[j][0] * unclipped[i][1];
            }
            (area / 2.0).abs()
        };
        assert!(unclipped_area > orig_area);
    }

    #[test]
    fn unclip_returns_input_for_degenerate() {
        let poly = [[0.0, 0.0], [1.0, 1.0]]; // fewer than 3 points
        assert_eq!(unclip(&poly, 1.0), poly);
    }

    #[test]
    fn ctc_decode_suppresses_repeats_and_blanks() {
        // charset: index 0 = blank, 1 = 'A', 2 = 'B'
        let charset: Vec<String> = vec!["A".to_owned(), "B".to_owned()];
        // logits: [seq_len, num_classes]; class 0 = blank, 1 = A, 2 = B
        let logits = Array2::from_shape_vec(
            (4, 3),
            vec![
                // t=0: A wins
                -1.0, 5.0, -1.0, // t=1: A again (should be suppressed)
                -1.0, 5.0, -1.0, // t=2: blank (separator)
                5.0, -1.0, -1.0, // t=3: B wins
                -1.0, -1.0, 5.0,
            ],
        )
        .unwrap();
        let (text, conf) = ctc_decode(&logits, &charset);
        assert_eq!(text, "AB");
        assert!(conf > 0.0);
    }

    #[test]
    fn ctc_decode_empty_returns_empty() {
        let charset: Vec<String> = vec!["A".to_owned()];
        let logits = Array2::from_shape_vec((1, 2), vec![5.0, -1.0]).unwrap(); // blank wins
        let (text, conf) = ctc_decode(&logits, &charset);
        assert_eq!(text, "");
        assert_eq!(conf, 0.0);
    }

    #[test]
    fn find_contours_detects_blob() {
        let w = 10;
        let h = 10;
        let mut mask = vec![0u8; w * h];
        // Fill a 3x3 block
        for y in 2..5 {
            for x in 2..5 {
                mask[y * w + x] = 255;
            }
        }
        let contours = find_contours(&mask, w, h);
        assert_eq!(contours.len(), 1);
        assert_eq!(contours[0].len(), 9);
    }

    #[test]
    fn db_postprocess_finds_high_score_region() {
        // Build a prediction where a central block has high probability.
        let h = 32;
        let w = 32;
        let mut data = vec![0.0f32; h * w];
        for y in 8..24 {
            for x in 8..24 {
                data[y * w + x] = 0.9;
            }
        }
        let pred = Array4::from_shape_vec((1, 1, h, w), data).unwrap();
        let regions = db_postprocess(&pred, 1.0, 1.0, w as u32, h as u32);
        assert!(!regions.is_empty());
        assert!(regions[0].score >= DET_BOX_THRESH);
    }

    #[test]
    fn rec_crop_produces_expected_shape() {
        let img = RgbImage::new(100, 100);
        let quad = [[10.0, 10.0], [90.0, 10.0], [90.0, 40.0], [10.0, 40.0]];
        let cropped = rec_crop(&img, &quad);
        let (_, _, ch, cw) = cropped.dim();
        assert_eq!(ch, REC_H as usize);
        assert_eq!(cw % 32, 0);
    }

    #[test]
    fn flood_fill_covers_all_neighbor_branches() {
        // A fully-set 2x2 mask forces every neighbor guard (x>0, x<w-1, y>0,
        // y<h-1) to be exercised in both directions.
        let mask = vec![255u8; 4];
        let mut visited = vec![false; 4];
        let points = flood_fill(&mask, &mut visited, 0, 0, 2, 2);
        assert_eq!(points.len(), 4);
        assert!(visited.iter().all(|&v| v));
    }

    #[test]
    fn find_contours_ignores_tiny_blobs() {
        // A two-pixel blob yields fewer than 3 contour points and is dropped.
        let w = 5;
        let h = 5;
        let mut mask = vec![0u8; w * h];
        mask[0] = 255;
        mask[1] = 255;
        let contours = find_contours(&mask, w, h);
        assert_eq!(contours.len(), 0);
    }

    #[test]
    fn db_postprocess_filters_small_regions() {
        // A 2x2 blob has min_side 1 < DET_MIN_SIZE and is filtered out.
        let h = 32;
        let w = 32;
        let mut data = vec![0.0f32; h * w];
        for y in 4..6 {
            for x in 4..6 {
                data[y * w + x] = 0.9;
            }
        }
        let pred = Array4::from_shape_vec((1, 1, h, w), data).unwrap();
        let regions = db_postprocess(&pred, 1.0, 1.0, w as u32, h as u32);
        assert_eq!(regions.len(), 0);
    }

    #[test]
    fn db_postprocess_filters_low_score_regions() {
        // Values just above DET_THRESH but below DET_BOX_THRESH are rejected.
        let h = 32;
        let w = 32;
        let mut data = vec![0.0f32; h * w];
        for y in 8..14 {
            for x in 8..14 {
                data[y * w + x] = 0.3;
            }
        }
        let pred = Array4::from_shape_vec((1, 1, h, w), data).unwrap();
        let regions = db_postprocess(&pred, 1.0, 1.0, w as u32, h as u32);
        assert_eq!(regions.len(), 0);
    }

    #[test]
    fn db_postprocess_sorts_regions_by_position() {
        // Three blobs: one on top, two on the same lower row (different x) to
        // exercise both the y-then-x comparator branches.
        let h = 64;
        let w = 64;
        let mut data = vec![0.0f32; h * w];
        for y in 4..12 {
            for x in 4..12 {
                data[y * w + x] = 0.9;
            }
        }
        for y in 40..48 {
            for x in 4..12 {
                data[y * w + x] = 0.9;
            }
        }
        for y in 40..48 {
            for x in 40..48 {
                data[y * w + x] = 0.9;
            }
        }
        let pred = Array4::from_shape_vec((1, 1, h, w), data).unwrap();
        let regions = db_postprocess(&pred, 1.0, 1.0, w as u32, h as u32);
        assert_eq!(regions.len(), 3);
        let first_min_y = regions[0]
            .quad
            .iter()
            .map(|p| p[1])
            .fold(f32::MAX, f32::min);
        assert!(first_min_y < 20.0);
    }

    #[test]
    fn box_score_fast_returns_zero_for_out_of_bounds_box() {
        // A box whose y range lies entirely below the prediction produces an
        // empty loop range, so the count==0 branch returns 0.0.
        let pred = Array4::from_shape_vec((1, 1, 2, 2), vec![0.5; 4]).unwrap();
        let box_points = vec![[0.0, 10.0], [1.0, 10.0], [1.0, 11.0], [0.0, 11.0]];
        let score = box_score_fast(&pred, &box_points);
        assert_eq!(score, 0.0);
    }

    #[test]
    fn unclip_returns_input_for_zero_area() {
        // Collinear points have zero area and are returned unchanged.
        let poly = [[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]];
        assert_eq!(unclip(&poly, 1.0), poly);
    }

    #[test]
    fn unclip_handles_duplicate_vertices() {
        // A repeated vertex creates a zero-length edge (len <= 1e-9).
        let poly = [[0.0, 0.0], [0.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
        let unclipped = unclip(&poly, 1.0);
        assert_eq!(unclipped.len(), 4);
    }

    #[test]
    fn unclip_handles_spike_vertex() {
        // A 180-degree spike makes the bisector vanish (denom < 1e-6), taking
        // the normal-offset branch.
        let poly = [
            [0.0, 0.0],
            [10.0, 0.0],
            [5.0, 0.0],
            [5.0, 10.0],
            [0.0, 10.0],
        ];
        let unclipped = unclip(&poly, 1.0);
        assert_eq!(unclipped.len(), 5);
    }

    #[test]
    fn ctc_decode_skips_out_of_range_classes() {
        // charset has one entry; class index 2 wins but char_idx=1 is out of
        // range, so nothing is emitted.
        let charset: Vec<String> = vec!["A".to_owned()];
        let logits = Array2::from_shape_vec((1, 3), vec![-1.0, -1.0, 5.0]).unwrap();
        let (text, conf) = ctc_decode(&logits, &charset);
        assert_eq!(text, "");
        assert_eq!(conf, 0.0);
    }
}
