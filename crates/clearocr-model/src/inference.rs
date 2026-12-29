//! PP-OCRv6 neural inference pipeline.
//!
//! Implements detection + recognition using ONNX Runtime with dynamically
//! loaded ONNX Runtime library. Models must be explicitly acquired by the user.
//!
//! The deterministic detection postprocessing and CTC decoding live in
//! [`crate::postprocess`] so they can be unit-tested without model weights.

use crate::postprocess;
use crate::ModelError;
use image::DynamicImage;
use ndarray::{Array2, Array4};
use ort::{session::Session, value::Tensor};
use std::path::Path;
use std::time::Instant;

pub use crate::postprocess::DetectedRegion;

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
#[derive(Debug)]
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
    ///
    /// # Errors
    ///
    /// Returns [`ModelError::ModelFileMissing`] if any required file is absent,
    /// [`ModelError::RuntimeLoad`] if the ONNX Runtime library cannot be loaded,
    /// or [`ModelError::Runtime`] if session creation fails.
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
                // Check for "- " prefix, but also handle "- " followed by any character
                // (including Unicode whitespace like ideographic space U+3000).
                if trimmed.starts_with("- ") {
                    let item = &trimmed[2..];
                    let item = item.trim();
                    // Handle quoted strings: remove matching outer quotes only.
                    let item = if (item.starts_with('\'') && item.ends_with('\'')) || 
                                   (item.starts_with('"') && item.ends_with('"')) {
                        &item[1..item.len()-1]
                    } else {
                        item
                    };
                    if !item.is_empty() {
                        charset.push(item.to_string());
                    }
                } else if trimmed == "-" {
                    // Handle "- " where the character after the space was stripped
                    // (e.g., ideographic space U+3000 which .trim() removes).
                    // Re-read the original line to get the actual character.
                    let original = line.trim_start();
                    if original.starts_with("- ") {
                        let item = &original[2..];
                        let item = item.trim();
                        // Handle quoted strings: remove matching outer quotes only.
                        let item = if (item.starts_with('\'') && item.ends_with('\'')) || 
                                       (item.starts_with('"') && item.ends_with('"')) {
                            &item[1..item.len()-1]
                        } else {
                            item
                        };
                        if !item.is_empty() {
                            charset.push(item.to_string());
                        }
                    }
                } else if trimmed.is_empty() || trimmed.starts_with('#') {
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
    ///
    /// # Errors
    ///
    /// Returns [`ModelError`] if tensor conversion, inference, or output
    /// parsing fails.
    pub fn run(&mut self, img: &DynamicImage) -> Result<OcrResult, ModelError> {
        let rgb = img.to_rgb8();
        let (width, height) = rgb.dimensions();

        // Detection phase.
        let det_start = Instant::now();
        let (resized, ratio_h, ratio_w) = postprocess::det_resize(&rgb, 960);
        let det_input = postprocess::normalize(&resized);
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
            .map_err(|e| ModelError::InvalidModel(format!("invalid det output shape: {e}")))?
        };
        let quads = postprocess::db_postprocess(&det_pred, ratio_h, ratio_w, width, height);
        let det_ms = det_start.elapsed().as_secs_f64() * 1000.0;

        // Recognition phase.
        let rec_start = Instant::now();
        let mut lines = Vec::new();
        for (idx, region) in quads.iter().enumerate() {
            let crop = postprocess::rec_crop(&rgb, &region.quad);
            let rec_tensor = Tensor::from_array(crop)?;
            let (text, score) = {
                let logits = {
                    let rec_outputs = self.rec_session.run(ort::inputs![rec_tensor])?;
                    let (rec_shape, rec_data) = rec_outputs[0].try_extract_tensor::<f32>()?;
                    
                    // PP-OCRv6 rec outputs (batch, seq_len, charset_size) in row-major order.
                    // CTC decode expects (seq_len, charset_size) with charset as the last axis.
                    // Transpose from (batch, seq_len, charset) to (seq_len, charset).
                    if rec_shape.len() != 3 {
                        return Err(ModelError::InvalidModel(format!(
                            "unexpected rec output rank: {}", rec_shape.len()
                        )));
                    }
                    let batch = rec_shape[0] as usize;
                    let seq_len = rec_shape[1] as usize;
                    let charset_size = rec_shape[2] as usize;
                    
                    if batch != 1 {
                        return Err(ModelError::InvalidModel(format!(
                            "unexpected rec batch size: {}", batch
                        )));
                    }
                    
                    // Transpose: data is stored as [seq_len][charset_size] in row-major,
                    // but we need [charset_size][seq_len] for Array2 (rows=charset, cols=seq_len).
                    // Actually, we want (seq_len, charset_size) for CTC decode.
                    // The data is already in (seq_len, charset_size) order, so just reshape.
                    Array2::<f32>::from_shape_vec(
                        (seq_len, charset_size),
                        rec_data.to_vec(),
                    )
                    .map_err(|e| {
                        ModelError::InvalidModel(format!("invalid rec output shape: {e}"))
                    })?
                };
                postprocess::ctc_decode(&logits, &self.charset)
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
    use std::fs;

    /// Create a unique temporary directory for a test.
    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("clearocr-inference-{tag}-{nonce}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn parse_charset_reads_inline_list() {
        let dir = temp_dir("inline");
        let path = dir.join("rec.yml");
        fs::write(&path, "PostProcess:\n  character_dict: ['a', 'b', 'c']\n").unwrap();
        let charset = PpOcrV6::parse_charset(&path).unwrap();
        // Space is appended after the base dictionary (use_space_char=true).
        assert_eq!(charset, vec!["a", "b", "c", " "]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_charset_reads_multiline_list() {
        let dir = temp_dir("multiline");
        let path = dir.join("rec.yml");
        fs::write(
            &path,
            "PostProcess:\n  character_dict:\n    - 'x'\n    - \"y\"\n    - z\n",
        )
        .unwrap();
        let charset = PpOcrV6::parse_charset(&path).unwrap();
        assert_eq!(charset, vec!["x", "y", "z", " "]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_charset_rejects_empty_dictionary() {
        let dir = temp_dir("empty");
        let path = dir.join("rec.yml");
        fs::write(&path, "PostProcess:\n  name: Rec\n").unwrap();
        let err = PpOcrV6::parse_charset(&path).unwrap_err();
        assert!(matches!(err, ModelError::InvalidModel(_)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_charset_rejects_missing_file() {
        let dir = temp_dir("missing");
        let path = dir.join("does-not-exist.yml");
        let err = PpOcrV6::parse_charset(&path).unwrap_err();
        assert!(matches!(err, ModelError::InvalidModel(_)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_reports_missing_detection_model() {
        let dir = temp_dir("no-det");
        let err = PpOcrV6::load(&dir, Path::new("/nonexistent/onnxruntime.so")).unwrap_err();
        assert!(matches!(err, ModelError::ModelFileMissing(_)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_reports_missing_recognition_model() {
        let dir = temp_dir("no-rec");
        fs::write(dir.join("det.onnx"), b"stub").unwrap();
        let err = PpOcrV6::load(&dir, Path::new("/nonexistent/onnxruntime.so")).unwrap_err();
        assert!(matches!(err, ModelError::ModelFileMissing(_)));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_reports_missing_recognition_config() {
        let dir = temp_dir("no-yml");
        fs::write(dir.join("det.onnx"), b"stub").unwrap();
        fs::write(dir.join("rec.onnx"), b"stub").unwrap();
        let err = PpOcrV6::load(&dir, Path::new("/nonexistent/onnxruntime.so")).unwrap_err();
        assert!(matches!(err, ModelError::ModelFileMissing(_)));
        let _ = fs::remove_dir_all(&dir);
    }
}
