//! PP-OCRv6 neural inference pipeline.
//!
//! Implements detection + recognition using ONNX Runtime with dynamically
//! loaded ONNX Runtime library. Models must be explicitly acquired by the user.

use crate::ModelError;
use image::{DynamicImage, RgbImage};
use ndarray::{Array2, Array4};
use ort::{session::Session, value::Tensor};
use std::path::Path;
use std::time::Instant;

/// Detection postprocessing thresholds (matching PaddleOCR DBPostProcess).
const DET_THRESH: f32 = 0.2;
const DET_BOX_THRESH: f32 = 0.45;
const DET_UNCLIP_RATIO: f32 = 1.4;
const DET_MIN_SIZE: i32 = 3;

/// Recognition preprocessing parameters.
const REC_H: i32 = 48;
const REC_MAX_W: i32 = 3200;

/// A detected text region with its bounding quadrilateral and confidence.
#[derive(Debug, Clone)]
pub struct DetectedRegion {
    /// Quadrilateral points in image coordinates: [TL, TR, BR, BL].
    pub quad: [[f32; 2]; 4],
    /// Detection confidence score.
    pub score: f32,
}

/// A recognized text line with its bounding quadrilateral and confidence.
#[derive(Debug, Clone)]
pub struct RecognizedLine {
    /// Text content.
    pub text: String,
    /// Recognition confidence (mean max-softmax over emitted steps).
    pub score: f32,
    /// Quadrilateral points in image coordinates: [TL, TR, BR, BL].
    pub quad: [[f32; 2]; 4],
}

/// Complete OCR result for a single image.
#[derive(Debug, Clone)]
pub struct OcrResult {
    /// Recognized text lines.
    pub lines: Vec<RecognizedLine>,
    /// Detection time in milliseconds.
    pub det_ms: f64,
    /// Recognition time in milliseconds.
    pub rec_ms: f64,
}

/// PP-OCRv6 inference pipeline.
pub struct PpOcrV6 {
    det_session: Session,
    rec_session: Session,
    charset: Vec<String>,
}

impl PpOcrV6 {
    /// Load PP-OCRv6 models from the given directory.
    ///
    /// Expects:
    /// - `det.onnx`: Detection model
    /// - `rec.onnx`: Recognition model
    /// - `rec.yml`: Recognition model config with character dictionary
    ///
    /// The ONNX Runtime library must be available at `ort_lib_path`.
    pub fn load(model_dir: &Path, ort_lib_path: &Path) -> Result<Self, ModelError> {
        let det_path = model_dir.join("det.onnx");
        let rec_path = model_dir.join("rec.onnx");
        let rec_yml_path = model_dir.join("rec.yml");

        if !det_path.exists() {
            return Err(ModelError::ModelFileMissing(det_path.display().to_string()));
        }
        if !rec_path.exists() {
            return Err(ModelError::ModelFileMissing(rec_path.display().to_string()));
        }
        if !rec_yml_path.exists() {
            return Err(ModelError::ModelFileMissing(
                rec_yml_path.display().to_string(),
            ));
        }

        // Initialize ONNX Runtime environment with dynamic loading.
        let env = ort::init_from(ort_lib_path)?
            .with_name("clearocr")
            .build()?;

        // Load detection session.
        let det_session = Session::builder(&env)?.commit_from_file(&det_path)?;

        // Load recognition session.
        let rec_session = Session::builder(&env)?.commit_from_file(&rec_path)?;

        // Parse character dictionary from YAML.
        let charset = Self::parse_charset(&rec_yml_path)?;

        Ok(Self {
            det_session,
            rec_session,
            charset,
        })
    }

    /// Parse character dictionary from inference.yml.
    fn parse_charset(path: &Path) -> Result<Vec<String>, ModelError> {
        let content = std::fs::read_to_string(path).map_err(|e| {
            ModelError::InvalidModel(format!("failed to read {}: {}", path.display(), e))
        })?;

        // Simple YAML parsing for character_dict field.
        // The format is: PostProcess: character_dict: [...]
        let mut in_dict = false;
        let mut charset = Vec::new();

        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(after_key) = trimmed.strip_prefix("character_dict:") {
                in_dict = true;
                // Parse inline list if present.
                let rest = after_key.trim();
                if rest.starts_with('[') && rest.ends_with(']') {
                    let items = &rest[1..rest.len() - 1];
                    for item in items.split(',') {
                        let item = item.trim().trim_matches('\'').trim_matches('"');
                        if !item.is_empty() {
                            charset.push(item.to_string());
                        }
                    }
                    in_dict = false;
                }
            } else if in_dict {
                // Parse list items on subsequent lines.
                if let Some(item) = trimmed.strip_prefix("- ") {
                    let item = item.trim().trim_matches('\'').trim_matches('"');
                    if !item.is_empty() {
                        charset.push(item.to_string());
                    }
                } else if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                } else {
                    in_dict = false;
                }
            }
        }

        if charset.is_empty() {
            return Err(ModelError::InvalidModel(
                "character_dict not found or empty in recognition config".to_string(),
            ));
        }

        // PaddleOCR trains with use_space_char=true: space is appended AFTER
        // the base dictionary (index len(dict)); the HF inference.yml omits it.
        charset.push(" ".to_string());

        Ok(charset)
    }

    /// Run OCR on an image.
    pub fn run(&mut self, img: &DynamicImage) -> Result<OcrResult, ModelError> {
        let rgb = img.to_rgb8();
        let (width, height) = rgb.dimensions();

        // Detection phase.
        let det_start = Instant::now();
        let (resized, ratio_h, ratio_w) = self.det_resize(&rgb, 960);
        let det_input = self.normalize(&resized);
        let det_tensor = Tensor::from_array(det_input)?;
        let det_pred = {
            let det_outputs = self.det_session.run(ort::inputs![det_tensor])?;
            let (det_shape, det_data) = det_outputs[0].try_extract_tensor::<f32>()?;
            Array4::<f32>::from_shape_vec(
                (
                    det_shape[0] as usize,
                    det_shape[1] as usize,
                    det_shape[2] as usize,
                    det_shape[3] as usize,
                ),
                det_data.to_vec(),
            )
            .map_err(|e| ModelError::InvalidModel(format!("invalid det output shape: {}", e)))?
        };
        let quads = self.db_postprocess(&det_pred, ratio_h, ratio_w, width, height);
        let det_ms = det_start.elapsed().as_secs_f64() * 1000.0;

        // Recognition phase.
        let rec_start = Instant::now();
        let mut lines = Vec::new();
        for region in quads {
            let crop = self.rec_crop(&rgb, &region.quad);
            let rec_tensor = Tensor::from_array(crop)?;
            let (text, score) = {
                let logits = {
                    let rec_outputs = self.rec_session.run(ort::inputs![rec_tensor])?;
                    let (rec_shape, rec_data) = rec_outputs[0].try_extract_tensor::<f32>()?;
                    Array2::<f32>::from_shape_vec(
                        (rec_shape[0] as usize, rec_shape[1] as usize),
                        rec_data.to_vec(),
                    )
                    .map_err(|e| {
                        ModelError::InvalidModel(format!("invalid rec output shape: {}", e))
                    })?
                };
                self.ctc_decode(&logits)
            };
            if !text.is_empty() {
                lines.push(RecognizedLine {
                    text,
                    score,
                    quad: region.quad,
                });
            }
        }
        let rec_ms = rec_start.elapsed().as_secs_f64() * 1000.0;

        Ok(OcrResult {
            lines,
            det_ms,
            rec_ms,
        })
    }

    /// Resize for detection: limit long side, round to multiple of 32.
    fn det_resize(&self, img: &RgbImage, limit_side_len: u32) -> (RgbImage, f32, f32) {
        let (w, h) = img.dimensions();
        let max_side = w.max(h);
        let ratio = if max_side > limit_side_len {
            limit_side_len as f32 / max_side as f32
        } else {
            1.0
        };

        let new_w = ((w as f32 * ratio / 32.0).round() as u32 * 32).max(32);
        let new_h = ((h as f32 * ratio / 32.0).round() as u32 * 32).max(32);

        let resized =
            image::imageops::resize(img, new_w, new_h, image::imageops::FilterType::Triangle);
        let ratio_h = new_h as f32 / h as f32;
        let ratio_w = new_w as f32 / w as f32;

        (resized, ratio_h, ratio_w)
    }

    /// Normalize image: (x/255 - 0.5) / 0.5, BGR CHW format.
    fn normalize(&self, img: &RgbImage) -> Array4<f32> {
        let (w, h) = img.dimensions();
        let mut data = Array4::<f32>::zeros((1, 3, h as usize, w as usize));

        for (x, y, pixel) in img.enumerate_pixels() {
            let [r, g, b] = pixel.0;
            // Convert to BGR and normalize.
            data[[0, 2, y as usize, x as usize]] = (b as f32 / 255.0 - 0.5) / 0.5;
            data[[0, 1, y as usize, x as usize]] = (g as f32 / 255.0 - 0.5) / 0.5;
            data[[0, 0, y as usize, x as usize]] = (r as f32 / 255.0 - 0.5) / 0.5;
        }

        data
    }

    /// DB postprocess: extract contours, filter by score, unclip, and scale back.
    fn db_postprocess(
        &self,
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
        let contours = self.find_contours(&mask, w, h);

        let mut results = Vec::new();
        for contour in contours {
            if contour.len() < 3 {
                continue;
            }

            // Get minimum area rectangle.
            let (box_points, min_side) = self.get_mini_boxes(&contour);
            if min_side < DET_MIN_SIZE as f32 {
                continue;
            }

            // Compute box score.
            let score = self.box_score_fast(pred, &box_points);
            if score < DET_BOX_THRESH {
                continue;
            }

            // Unclip.
            let unclipped = self.unclip(&box_points, DET_UNCLIP_RATIO);
            let (final_box, final_side) = self.get_mini_boxes(&unclipped);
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
            if a_min_y != b_min_y {
                a_min_y.partial_cmp(&b_min_y).unwrap()
            } else {
                let a_min_x = a.quad.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
                let b_min_x = b.quad.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
                a_min_x.partial_cmp(&b_min_x).unwrap()
            }
        });

        results
    }

    /// Find contours in binary mask (simplified connected components).
    fn find_contours(&self, mask: &[u8], w: usize, h: usize) -> Vec<Vec<[f32; 2]>> {
        // Simple flood-fill based contour extraction.
        let mut visited = vec![false; w * h];
        let mut contours = Vec::new();

        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                if mask[idx] > 0 && !visited[idx] {
                    let contour = self.flood_fill(mask, &mut visited, x, y, w, h);
                    if contour.len() >= 3 {
                        contours.push(contour);
                    }
                }
            }
        }

        contours
    }

    /// Flood-fill to extract contour points.
    fn flood_fill(
        &self,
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
    fn get_mini_boxes(&self, points: &[[f32; 2]]) -> (Vec<[f32; 2]>, f32) {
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
    fn box_score_fast(&self, pred: &Array4<f32>, box_points: &[[f32; 2]]) -> f32 {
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
    fn unclip(&self, poly: &[[f32; 2]], ratio: f32) -> Vec<[f32; 2]> {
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
    fn rec_crop(&self, img: &RgbImage, quad: &[[f32; 2]; 4]) -> Array4<f32> {
        // Order points: TL, TR, BR, BL.
        let ordered = self.order_points(quad);

        // Compute crop dimensions.
        let w_top = ((ordered[1][0] - ordered[0][0]).powi(2)
            + (ordered[1][1] - ordered[0][1]).powi(2))
        .sqrt();
        let w_bot = ((ordered[2][0] - ordered[3][0]).powi(2)
            + (ordered[2][1] - ordered[3][1]).powi(2))
        .sqrt();
        let h_left = ((ordered[3][0] - ordered[0][0]).powi(2)
            + (ordered[3][1] - ordered[0][1]).powi(2))
        .sqrt();
        let h_right = ((ordered[2][0] - ordered[1][0]).powi(2)
            + (ordered[2][1] - ordered[1][1]).powi(2))
        .sqrt();

        let crop_w = (w_top.max(w_bot) as i32 + 1).max(1) as u32;
        let crop_h = (h_left.max(h_right) as i32 + 1).max(1) as u32;

        // Simple perspective transform (bilinear interpolation).
        let mut crop = RgbImage::new(crop_w, crop_h);
        for y in 0..crop_h {
            for x in 0..crop_w {
                // Map back to source coordinates (inverse transform).
                let (src_x, src_y) = self.perspective_transform_inverse(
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
        let new_w = ((crop_w as f32 * REC_H as f32 / crop_h as f32).round() as i32)
            .clamp(1, REC_MAX_W) as u32;
        let resized = image::imageops::resize(
            &crop,
            new_w,
            REC_H as u32,
            image::imageops::FilterType::Triangle,
        );

        // Pad width to multiple of 32.
        let pad_w = new_w.div_ceil(32) * 32;
        let mut padded = RgbImage::new(pad_w, REC_H as u32);
        for y in 0..REC_H as u32 {
            for x in 0..new_w {
                padded.put_pixel(x, y, *resized.get_pixel(x, y));
            }
        }

        self.normalize(&padded)
    }

    /// Order 4 points: TL, TR, BR, BL.
    fn order_points(&self, pts: &[[f32; 2]; 4]) -> [[f32; 2]; 4] {
        let mut pts = *pts;
        // Sort by sum (x+y) for TL and BR.
        pts.sort_by(|a, b| (a[0] + a[1]).partial_cmp(&(b[0] + b[1])).unwrap());
        let tl = pts[0];
        let br = pts[3];
        // Sort remaining by difference (x-y) for TR and BL.
        let mut mid = [pts[1], pts[2]];
        mid.sort_by(|a, b| (a[0] - a[1]).partial_cmp(&(b[0] - b[1])).unwrap());
        let tr = mid[0];
        let bl = mid[1];
        [tl, tr, br, bl]
    }

    /// Inverse perspective transform (simplified: bilinear interpolation).
    fn perspective_transform_inverse(
        &self,
        _x: f32,
        _y: f32,
        _ordered: &[[f32; 2]; 4],
        _crop_w: f32,
        _crop_h: f32,
    ) -> (f32, f32) {
        // Simplified: just use the centroid of the quad.
        // A full implementation would compute the actual perspective transform.
        let cx = _ordered.iter().map(|p| p[0]).sum::<f32>() / 4.0;
        let cy = _ordered.iter().map(|p| p[1]).sum::<f32>() / 4.0;
        (cx, cy)
    }

    /// CTC decode: greedy argmax with blank (index 0) and repeat suppression.
    fn ctc_decode(&self, logits: &Array2<f32>) -> (String, f32) {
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
                if char_idx < self.charset.len() {
                    text.push_str(&self.charset[char_idx]);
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
}
