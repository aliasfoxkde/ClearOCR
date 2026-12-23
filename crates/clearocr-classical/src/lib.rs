//! Classical OCR primitives for clean, high-contrast printed Latin text.
//! The first version uses a fixed 5x7 template alphabet and explicitly abstains.

use image::{DynamicImage, GrayImage};
use serde::Serialize;
use std::collections::VecDeque;
use thiserror::Error;

const W: usize = 5;
const H: usize = 7;
const CELLS: usize = W * H;

/// Configuration options for the classical OCR recognizer.
#[derive(Debug, Clone)]
pub struct OcrOptions {
    /// Template similarity threshold; not a calibrated probability.
    pub min_glyph_score: f32,
    /// Minimum connected-component area in pixels to consider as a glyph.
    pub min_component_area: u32,
}

impl Default for OcrOptions {
    fn default() -> Self {
        Self {
            min_glyph_score: 0.66,
            min_component_area: 3,
        }
    }
}

/// Result of recognizing a single glyph (connected component).
#[derive(Debug, Clone, Serialize)]
pub struct GlyphResult {
    /// The recognized character (or replacement character if below threshold).
    pub character: char,
    /// Template similarity score in [0, 1]; not a calibrated probability.
    pub score: f32,
    /// X coordinate of the glyph bounding box.
    pub x: u32,
    /// Y coordinate of the glyph bounding box.
    pub y: u32,
    /// Width of the glyph bounding box.
    pub width: u32,
    /// Height of the glyph bounding box.
    pub height: u32,
    /// Whether the glyph score met the acceptance threshold.
    pub accepted: bool,
}

/// Complete OCR result with text, threshold, and per-glyph diagnostics.
#[derive(Debug, Clone, Serialize)]
pub struct OcrResult {
    /// Recognized text with lines separated by newlines.
    pub text: String,
    /// Otsu threshold used for binarization.
    pub threshold: u8,
    /// Whether all glyphs met the acceptance threshold.
    pub accepted: bool,
    /// Per-glyph recognition results with bounding boxes and scores.
    pub glyphs: Vec<GlyphResult>,
}

/// Errors that can occur during classical OCR processing.
#[derive(Debug, Error)]
pub enum OcrError {
    /// The input image has zero width or height.
    #[error("image is empty")]
    EmptyImage,
    /// The input image exceeds the maximum supported dimensions.
    #[error("image dimensions exceed the supported safety limit")]
    ImageTooLarge,
}

#[derive(Debug, Clone, Copy)]
struct Component {
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
    area: u32,
}

impl Component {
    fn width(self) -> u32 {
        self.x1 - self.x0 + 1
    }

    fn height(self) -> u32 {
        self.y1 - self.y0 + 1
    }

    fn center_y(self) -> f32 {
        (self.y0 + self.y1) as f32 / 2.0
    }
}

/// Recognize printed Latin text in the given image using classical OCR.
///
/// Binarizes with Otsu thresholding, segments connected components, groups
/// them into lines, and matches each component against a 5x7 template
/// alphabet. Glyphs below the acceptance threshold are replaced with the
/// Unicode replacement character.
///
/// # Errors
///
/// Returns [`OcrError::EmptyImage`] if the image has zero dimensions, or
/// [`OcrError::ImageTooLarge`] if dimensions exceed the safety limit.
#[allow(clippy::too_many_lines)]
pub fn recognize(image: &DynamicImage, options: &OcrOptions) -> Result<OcrResult, OcrError> {
    let gray = image.to_luma8();
    let (width, height) = gray.dimensions();

    if width == 0 || height == 0 {
        return Err(OcrError::EmptyImage);
    }
    if width > 20_000 || height > 20_000 || (width as u64) * (height as u64) > 100_000_000 {
        return Err(OcrError::ImageTooLarge);
    }

    let threshold = otsu_threshold(&gray);
    let binary: Vec<bool> = gray.pixels().map(|pixel| pixel[0] <= threshold).collect();
    let mut components = connected_components(&binary, width, height);
    components.retain(|component| {
        component.area >= options.min_component_area
            && component.width() >= 2
            && component.height() >= 3
    });

    if components.is_empty() {
        return Ok(OcrResult {
            text: String::new(),
            threshold,
            accepted: false,
            glyphs: Vec::new(),
        });
    }

    components.sort_by(|a, b| a.center_y().total_cmp(&b.center_y()));
    let median_height = median(
        components
            .iter()
            .map(|component| component.height() as f32)
            .collect(),
    );
    let tolerance = (median_height * 0.65).max(3.0);
    let mut lines: Vec<Vec<Component>> = Vec::new();
    let mut centers: Vec<f32> = Vec::new();

    for component in components {
        if let Some(index) = centers
            .iter()
            .position(|center| (component.center_y() - center).abs() <= tolerance)
        {
            lines[index].push(component);
            let count = lines[index].len() as f32;
            centers[index] += (component.center_y() - centers[index]) / count;
        } else {
            centers.push(component.center_y());
            lines.push(vec![component]);
        }
    }

    let mut ordered: Vec<(f32, Vec<Component>)> = centers.into_iter().zip(lines).collect();
    ordered.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut output_lines = Vec::new();
    let mut glyphs = Vec::new();

    for (_, mut line) in ordered {
        line.sort_by_key(|component| component.x0);
        let typical_width = median(
            line.iter()
                .map(|component| component.width() as f32)
                .collect(),
        )
        .max(1.0);
        let mut line_text = String::new();
        let mut previous_right = None;

        for component in line {
            if let Some(right) = previous_right {
                if component.x0.saturating_sub(right) as f32 > typical_width * 0.75 {
                    line_text.push(' ');
                }
            }

            let (character, score) = classify(&binary, width, component);
            let accepted = score >= options.min_glyph_score;
            line_text.push(if accepted { character } else { '�' });
            glyphs.push(GlyphResult {
                character,
                score,
                x: component.x0,
                y: component.y0,
                width: component.width(),
                height: component.height(),
                accepted,
            });
            previous_right = Some(component.x1);
        }
        output_lines.push(line_text);
    }

    let accepted = !glyphs.is_empty() && glyphs.iter().all(|glyph| glyph.accepted);
    Ok(OcrResult {
        text: output_lines.join("\n"),
        threshold,
        accepted,
        glyphs,
    })
}

fn median(mut values: Vec<f32>) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(f32::total_cmp);
    values[values.len() / 2]
}

fn otsu_threshold(gray: &GrayImage) -> u8 {
    let mut histogram = [0u64; 256];
    for pixel in gray.pixels() {
        histogram[pixel[0] as usize] += 1;
    }

    let total = gray.width() as u64 * gray.height() as u64;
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

fn connected_components(binary: &[bool], width: u32, height: u32) -> Vec<Component> {
    let mut seen = vec![false; binary.len()];
    let mut found = Vec::new();

    for start in 0..binary.len() {
        if !binary[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        let mut queue = VecDeque::from([start]);
        let (mut x0, mut y0, mut x1, mut y1, mut area) = (width, height, 0, 0, 0);

        while let Some(index) = queue.pop_front() {
            let x = index as u32 % width;
            let y = index as u32 / width;
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
            area += 1;

            for next_y in y.saturating_sub(1)..=(y + 1).min(height - 1) {
                for next_x in x.saturating_sub(1)..=(x + 1).min(width - 1) {
                    let next = (next_y * width + next_x) as usize;
                    if binary[next] && !seen[next] {
                        seen[next] = true;
                        queue.push_back(next);
                    }
                }
            }
        }

        found.push(Component {
            x0,
            y0,
            x1,
            y1,
            area,
        });
    }
    found
}

fn classify(binary: &[bool], image_width: u32, component: Component) -> (char, f32) {
    let mut pattern = [false; CELLS];

    for target_y in 0..H {
        for target_x in 0..W {
            let x0 = component.x0 + target_x as u32 * component.width() / W as u32;
            let x1 =
                component.x0 + (((target_x + 1) as u32 * component.width() / W as u32).max(1) - 1);
            let y0 = component.y0 + target_y as u32 * component.height() / H as u32;
            let y1 =
                component.y0 + (((target_y + 1) as u32 * component.height() / H as u32).max(1) - 1);
            let (mut dark, mut count) = (0u32, 0u32);

            for y in y0..=y1.min(component.y1) {
                for x in x0..=x1.min(component.x1) {
                    if binary[(y * image_width + x) as usize] {
                        dark += 1;
                    }
                    count += 1;
                }
            }
            pattern[target_y * W + target_x] = count > 0 && dark * 2 >= count;
        }
    }
    classify_pattern(&pattern)
}

fn classify_pattern(pattern: &[bool; CELLS]) -> (char, f32) {
    let mut best = ('?', -1.0f32);
    for (character, template) in templates() {
        let distance = pattern
            .iter()
            .zip(template.iter())
            .filter(|(actual, expected)| actual != expected)
            .count();
        let score = 1.0 - distance as f32 / CELLS as f32;
        if score > best.1 {
            best = (character, score);
        }
    }
    best
}

/// Return the 5x7 template alphabet (A-Z, 0-9) as bit patterns.
#[allow(clippy::too_many_lines)]
fn templates() -> Vec<(char, [bool; CELLS])> {
    let rows: [(char, [&str; H]); 36] = [
        (
            'A',
            [
                "01110", "10001", "10001", "11111", "10001", "10001", "10001",
            ],
        ),
        (
            'B',
            [
                "11110", "10001", "10001", "11110", "10001", "10001", "11110",
            ],
        ),
        (
            'C',
            [
                "01111", "10000", "10000", "10000", "10000", "10000", "01111",
            ],
        ),
        (
            'D',
            [
                "11110", "10001", "10001", "10001", "10001", "10001", "11110",
            ],
        ),
        (
            'E',
            [
                "11111", "10000", "10000", "11110", "10000", "10000", "11111",
            ],
        ),
        (
            'F',
            [
                "11111", "10000", "10000", "11110", "10000", "10000", "10000",
            ],
        ),
        (
            'G',
            [
                "01111", "10000", "10000", "10111", "10001", "10001", "01111",
            ],
        ),
        (
            'H',
            [
                "10001", "10001", "10001", "11111", "10001", "10001", "10001",
            ],
        ),
        (
            'I',
            [
                "11111", "00100", "00100", "00100", "00100", "00100", "11111",
            ],
        ),
        (
            'J',
            [
                "00111", "00010", "00010", "00010", "10010", "10010", "01100",
            ],
        ),
        (
            'K',
            [
                "10001", "10010", "10100", "11000", "10100", "10010", "10001",
            ],
        ),
        (
            'L',
            [
                "10000", "10000", "10000", "10000", "10000", "10000", "11111",
            ],
        ),
        (
            'M',
            [
                "10001", "11011", "10101", "10101", "10001", "10001", "10001",
            ],
        ),
        (
            'N',
            [
                "10001", "11001", "10101", "10011", "10001", "10001", "10001",
            ],
        ),
        (
            'O',
            [
                "01110", "10001", "10001", "10001", "10001", "10001", "01110",
            ],
        ),
        (
            'P',
            [
                "11110", "10001", "10001", "11110", "10000", "10000", "10000",
            ],
        ),
        (
            'Q',
            [
                "01110", "10001", "10001", "10001", "10101", "10010", "01101",
            ],
        ),
        (
            'R',
            [
                "11110", "10001", "10001", "11110", "10100", "10010", "10001",
            ],
        ),
        (
            'S',
            [
                "01111", "10000", "10000", "01110", "00001", "00001", "11110",
            ],
        ),
        (
            'T',
            [
                "11111", "00100", "00100", "00100", "00100", "00100", "00100",
            ],
        ),
        (
            'U',
            [
                "10001", "10001", "10001", "10001", "10001", "10001", "01110",
            ],
        ),
        (
            'V',
            [
                "10001", "10001", "10001", "10001", "10001", "01010", "00100",
            ],
        ),
        (
            'W',
            [
                "10001", "10001", "10001", "10101", "10101", "10101", "01010",
            ],
        ),
        (
            'X',
            [
                "10001", "10001", "01010", "00100", "01010", "10001", "10001",
            ],
        ),
        (
            'Y',
            [
                "10001", "10001", "01010", "00100", "00100", "00100", "00100",
            ],
        ),
        (
            'Z',
            [
                "11111", "00001", "00010", "00100", "01000", "10000", "11111",
            ],
        ),
        (
            '0',
            [
                "01110", "10001", "10011", "10101", "11001", "10001", "01110",
            ],
        ),
        (
            '1',
            [
                "00100", "01100", "00100", "00100", "00100", "00100", "01110",
            ],
        ),
        (
            '2',
            [
                "01110", "10001", "00001", "00010", "00100", "01000", "11111",
            ],
        ),
        (
            '3',
            [
                "11110", "00001", "00001", "01110", "00001", "00001", "11110",
            ],
        ),
        (
            '4',
            [
                "00010", "00110", "01010", "10010", "11111", "00010", "00010",
            ],
        ),
        (
            '5',
            [
                "11111", "10000", "10000", "11110", "00001", "00001", "11110",
            ],
        ),
        (
            '6',
            [
                "01110", "10000", "10000", "11110", "10001", "10001", "01110",
            ],
        ),
        (
            '7',
            [
                "11111", "00001", "00010", "00100", "01000", "01000", "01000",
            ],
        ),
        (
            '8',
            [
                "01110", "10001", "10001", "01110", "10001", "10001", "01110",
            ],
        ),
        (
            '9',
            [
                "01110", "10001", "10001", "01111", "00001", "00001", "01110",
            ],
        ),
    ];

    rows.iter()
        .map(|(character, glyph_rows)| {
            let mut bits = [false; CELLS];
            for (y, row) in glyph_rows.iter().enumerate() {
                for (x, byte) in row.bytes().enumerate() {
                    bits[y * W + x] = byte == b'1';
                }
            }
            (*character, bits)
        })
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::assertions_on_constants)]
mod tests {
    use super::*;
    use image::Luma;

    #[test]
    fn otsu_separates_black_and_white() {
        let image = GrayImage::from_fn(20, 10, |x, _| if x < 10 { Luma([0]) } else { Luma([255]) });
        assert!(otsu_threshold(&image) < 255);
    }

    #[test]
    fn alphabet_contains_letters_and_digits() {
        assert_eq!(templates().len(), 36);
    }

    #[test]
    fn exact_template_is_recognized() {
        let pattern = templates()
            .into_iter()
            .find(|(character, _)| *character == 'A')
            .unwrap()
            .1;
        let (character, score) = classify_pattern(&pattern);
        assert_eq!(character, 'A');
        assert_eq!(score, 1.0);
    }

    #[test]
    fn synthetic_render_runs_through_full_pipeline() {
        let pattern = templates()
            .into_iter()
            .find(|(character, _)| *character == 'A')
            .unwrap()
            .1;
        let mut image = GrayImage::from_pixel(W as u32, H as u32, Luma([255]));
        for y in 0..H {
            for x in 0..W {
                if pattern[y * W + x] {
                    image.put_pixel(x as u32, y as u32, Luma([0]));
                }
            }
        }
        let result = recognize(&DynamicImage::ImageLuma8(image), &OcrOptions::default()).unwrap();
        assert_eq!(result.text, "A");
        assert!(result.accepted);
    }

    #[test]
    fn blank_image_abstains() {
        let image = DynamicImage::ImageLuma8(GrayImage::from_pixel(32, 16, Luma([255])));
        let result = recognize(&image, &OcrOptions::default()).unwrap();
        assert!(!result.accepted);
        assert_eq!(result.text, "");
    }

    #[test]
    fn empty_image_is_rejected() {
        let image = DynamicImage::ImageLuma8(GrayImage::new(0, 0));
        assert!(matches!(
            recognize(&image, &OcrOptions::default()),
            Err(OcrError::EmptyImage)
        ));
    }

    #[test]
    fn oversized_image_is_rejected() {
        // 20_001 exceeds the 20_000 side limit.
        let image = DynamicImage::ImageLuma8(GrayImage::new(20_001, 8));
        assert!(matches!(
            recognize(&image, &OcrOptions::default()),
            Err(OcrError::ImageTooLarge)
        ));
    }

    #[test]
    fn two_vertically_separated_blobs_form_two_lines() {
        // Two 5x7 'A' glyphs stacked with a vertical gap produce two lines.
        let pattern = templates()
            .into_iter()
            .find(|(character, _)| *character == 'A')
            .unwrap()
            .1;
        let mut image = GrayImage::from_pixel(16, 32, Luma([255]));
        for (base_y, base_x) in [(0u32, 0u32), (16, 8)] {
            for y in 0..H {
                for x in 0..W {
                    if pattern[y * W + x] {
                        image.put_pixel(base_x + x as u32, base_y + y as u32, Luma([0]));
                    }
                }
            }
        }
        let result = recognize(&DynamicImage::ImageLuma8(image), &OcrOptions::default()).unwrap();
        assert_eq!(result.text, "A\nA");
        assert!(result.accepted);
    }

    #[test]
    fn two_horizontally_separated_blobs_insert_space() {
        // Two 'A' glyphs on the same line with a wide gap insert a space.
        let pattern = templates()
            .into_iter()
            .find(|(character, _)| *character == 'A')
            .unwrap()
            .1;
        let mut image = GrayImage::from_pixel(32, 16, Luma([255]));
        for base_x in [0u32, 16] {
            for y in 0..H {
                for x in 0..W {
                    if pattern[y * W + x] {
                        image.put_pixel(base_x + x as u32, y as u32, Luma([0]));
                    }
                }
            }
        }
        let result = recognize(&DynamicImage::ImageLuma8(image), &OcrOptions::default()).unwrap();
        assert_eq!(result.text, "A A");
        assert!(result.accepted);
    }

    #[test]
    fn low_score_glyph_is_replaced_with_replacement_char() {
        // A 3x3 blob passes the area filter but scores below min_glyph_score.
        let mut image = GrayImage::from_pixel(16, 16, Luma([255]));
        for y in 4..7 {
            for x in 4..7 {
                image.put_pixel(x, y, Luma([0]));
            }
        }
        let result = recognize(&DynamicImage::ImageLuma8(image), &OcrOptions::default()).unwrap();
        assert!(!result.accepted);
        assert!(result.text.contains('\u{fffd}'));
    }
}
