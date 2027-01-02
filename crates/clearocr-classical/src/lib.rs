//! Classical OCR primitives for clean, high-contrast printed Latin text.
//! The first version uses a fixed 5x7 template alphabet and explicitly abstains.

use image::{DynamicImage, GrayImage};
use serde::Serialize;
use std::collections::VecDeque;
use thiserror::Error;

const W: usize = 5;
const H: usize = 7;
const CELLS: usize = W * H;

/// Binarization strategy used before segmentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BinarizationMode {
    /// Single global threshold from Otsu's method.
    #[default]
    Otsu,
    /// Local adaptive threshold (Sauvola), robust to uneven lighting.
    Sauvola,
}

/// Sauvola local binarization parameters.
///
/// `SAUVOLA_WINDOW` is the side length (in pixels) of the local neighborhood
/// used for mean/stddev estimation; `SAUVOLA_K` scales the stddev term. The
/// values follow the classical Sauvola formulation tuned for printed text at
/// typical scan resolutions.
const SAUVOLA_WINDOW: usize = 25;
const SAUVOLA_K: f32 = 0.2;

/// Configuration options for the classical OCR recognizer.
#[derive(Debug, Clone)]
pub struct OcrOptions {
    /// Template similarity threshold; not a calibrated probability.
    pub min_glyph_score: f32,
    /// Minimum connected-component area in pixels to consider as a glyph.
    pub min_component_area: u32,
    /// Binarization strategy; defaults to the global Otsu threshold.
    pub binarization: BinarizationMode,
}

impl Default for OcrOptions {
    fn default() -> Self {
        Self {
            min_glyph_score: 0.66,
            min_component_area: 3,
            binarization: BinarizationMode::default(),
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
    /// Index of the text line this glyph belongs to, in reading order.
    pub line: usize,
    /// Whether a space was inserted before this glyph within its line.
    pub space_before: bool,
}

/// Complete OCR result with text, threshold, and per-glyph diagnostics.
#[derive(Debug, Clone, Serialize)]
pub struct OcrResult {
    /// Recognized text with lines separated by newlines.
    pub text: String,
    /// Global Otsu threshold of the image (diagnostic; the active
    /// binarization may be local Sauvola, which has no single threshold).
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
}

/// A vertical band of components treated as one text line.
#[derive(Debug)]
struct LineGroup {
    top: u32,
    bottom: u32,
    items: Vec<LineItem>,
}

/// A component placed on a text line.
#[derive(Debug, Clone, Copy)]
struct LineItem {
    component: Component,
}

/// Recognize printed Latin text in the given image using classical OCR.
///
/// Binarizes with the configured strategy (global Otsu by default, or local
/// Sauvola), segments connected components, groups them into lines, and
/// matches each component against a 5x7 template alphabet. Glyphs below the
/// acceptance threshold are replaced with the Unicode replacement character.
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
    let binary = match options.binarization {
        BinarizationMode::Otsu => gray.pixels().map(|pixel| pixel[0] <= threshold).collect(),
        BinarizationMode::Sauvola => sauvola_binary(&gray, SAUVOLA_WINDOW, SAUVOLA_K),
    };
    let mut components = connected_components(&binary, width, height);
    components = merge_vertical_marks(components);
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

    let median_width = median(
        components
            .iter()
            .map(|component| component.width() as f32)
            .collect(),
    );
    let mut split = Vec::new();
    for component in components {
        split.extend(split_wide_component(
            &binary,
            width,
            component,
            median_width,
        ));
    }
    components = split;

    let mut lines = group_lines(components);
    lines.sort_by_key(|line| line.top);

    let mut output_lines = Vec::new();
    let mut glyphs = Vec::new();

    for (line_index, line) in lines.iter().enumerate() {
        let mut items = line.items.clone();
        items.sort_by_key(|item| item.component.x0);
        let typical_width = median(
            items
                .iter()
                .map(|item| item.component.width() as f32)
                .collect(),
        )
        .max(1.0);
        let mut line_text = String::new();
        let mut previous_right = None;

        for item in items {
            let space_before = match previous_right {
                Some(right) => {
                    item.component.x0.saturating_sub(right) as f32 > typical_width * 0.75
                }
                None => false,
            };
            if space_before {
                line_text.push(' ');
            }

            let (character, score) = classify(&binary, width, item.component);
            let accepted = score >= options.min_glyph_score;
            line_text.push(if accepted { character } else { '\u{fffd}' });
            glyphs.push(GlyphResult {
                character,
                score,
                x: item.component.x0,
                y: item.component.y0,
                width: item.component.width(),
                height: item.component.height(),
                accepted,
                line: line_index,
                space_before,
            });
            previous_right = Some(item.component.x1);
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

/// Group components into text lines by vertical-range overlap.
///
/// A component joins the line with the maximum vertical overlap when that
/// overlap is at least half the component's height; otherwise it starts a new
/// line. This keeps ascenders, descenders and baseline marks with their line
/// instead of relying on center proximity.
fn group_lines(components: Vec<Component>) -> Vec<LineGroup> {
    let mut lines: Vec<LineGroup> = Vec::new();
    let mut sorted = components;
    sorted.sort_by_key(|component| component.y0);

    for component in sorted {
        let best = lines
            .iter()
            .enumerate()
            .filter_map(|(index, line)| {
                let overlap = line
                    .bottom
                    .saturating_sub(component.y0)
                    .min(component.y1.saturating_sub(line.top))
                    .saturating_add(1);
                (overlap > 0).then_some((index, overlap))
            })
            .max_by_key(|(_, overlap)| *overlap);

        match best {
            Some((index, overlap)) if overlap as f32 >= component.height() as f32 / 2.0 => {
                let line = &mut lines[index];
                line.top = line.top.min(component.y0);
                line.bottom = line.bottom.max(component.y1);
                line.items.push(LineItem { component });
            }
            _ => lines.push(LineGroup {
                top: component.y0,
                bottom: component.y1,
                items: vec![LineItem { component }],
            }),
        }
    }
    lines
}

/// Split a component that is much wider than the median glyph width.
///
/// Touching glyphs create a narrow valley in the column-wise dark-pixel
/// profile. When the deepest interior valley is at most a third of the median
/// profile count and at most a third of the component height, the component
/// is split at the valley and each part is split recursively (depth-limited).
fn split_wide_component(
    binary: &[bool],
    image_width: u32,
    component: Component,
    median_width: f32,
) -> Vec<Component> {
    split_wide_component_inner(binary, image_width, component, median_width, 0)
}

fn split_wide_component_inner(
    binary: &[bool],
    image_width: u32,
    component: Component,
    median_width: f32,
    depth: u32,
) -> Vec<Component> {
    if depth >= 3 || (component.width() as f32) < median_width * 1.8 {
        return vec![component];
    }

    let mut profile = vec![0u32; component.width() as usize];
    for y in component.y0..=component.y1 {
        for x in component.x0..=component.x1 {
            if binary[(y * image_width + x) as usize] {
                profile[(x - component.x0) as usize] += 1;
            }
        }
    }

    let median_count = median(profile.iter().map(|&count| count as f32).collect());
    let interior_start = (component.width() as f32 * 0.2) as usize;
    let interior_end = component.width() as usize - interior_start.max(1);
    let mut best_col = None;
    let mut best_count = f32::MAX;
    for (index, &count) in profile
        .iter()
        .enumerate()
        .take(interior_end)
        .skip(interior_start)
    {
        let count = count as f32;
        if count < best_count {
            best_count = count;
            best_col = Some(index);
        }
    }

    let valley_limit = (median_count / 3.0)
        .max(1.0)
        .min(component.height() as f32 / 3.0);
    let Some(valley) = best_col else {
        return vec![component];
    };
    if best_count > valley_limit {
        return vec![component];
    }

    let valley_x = component.x0 + valley as u32;
    let left = Component {
        x0: component.x0,
        y0: component.y0,
        x1: valley_x.saturating_sub(1),
        y1: component.y1,
        area: 0,
    };
    let right = Component {
        x0: valley_x + 1,
        y0: component.y0,
        x1: component.x1,
        y1: component.y1,
        area: 0,
    };
    if left.width() < 2 || right.width() < 2 {
        return vec![component];
    }

    let mut parts = Vec::new();
    parts.extend(split_wide_component_inner(
        binary,
        image_width,
        left,
        median_width,
        depth + 1,
    ));
    parts.extend(split_wide_component_inner(
        binary,
        image_width,
        right,
        median_width,
        depth + 1,
    ));
    parts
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

/// Binarizes with Sauvola local adaptive thresholding.
///
/// For each pixel the threshold is `mean * (1 + k * (stddev / 128 - 1))`
/// over a `window x window` neighborhood (clamped at borders). This keeps
/// ink separable from paper under uneven lighting or shadows, where a single
/// global threshold merges dark paper into the ink class.
///
/// Summed-area tables make the whole image O(width * height).
fn sauvola_binary(gray: &GrayImage, window: usize, k: f32) -> Vec<bool> {
    let width = gray.width() as usize;
    let height = gray.height() as usize;
    let stride = width + 1;
    // Summed-area tables of intensity and squared intensity.
    let mut sum = vec![0u64; stride * (height + 1)];
    let mut sum_sq = vec![0u64; stride * (height + 1)];
    for y in 0..height {
        let mut row_sum = 0u64;
        let mut row_sq = 0u64;
        for x in 0..width {
            let value = gray.get_pixel(x as u32, y as u32)[0] as u64;
            row_sum += value;
            row_sq += value * value;
            sum[(y + 1) * stride + x + 1] = sum[y * stride + x + 1] + row_sum;
            sum_sq[(y + 1) * stride + x + 1] = sum_sq[y * stride + x + 1] + row_sq;
        }
    }
    let radius = window / 2;
    let mut binary = vec![false; width * height];
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(width);
            let count = ((x1 - x0) * (y1 - y0)) as f64;
            // Inclusion-exclusion in i64: the intermediate difference can be
            // negative (bright rows above the window), so u64 saturating
            // arithmetic would silently corrupt the window sums.
            let total = sum[y1 * stride + x1] as i64
                - sum[y0 * stride + x1] as i64
                - sum[y1 * stride + x0] as i64
                + sum[y0 * stride + x0] as i64;
            let total_sq = sum_sq[y1 * stride + x1] as i64
                - sum_sq[y0 * stride + x1] as i64
                - sum_sq[y1 * stride + x0] as i64
                + sum_sq[y0 * stride + x0] as i64;
            let mean = total as f64 / count;
            let variance = (total_sq as f64 / count - mean * mean).max(0.0);
            let stddev = variance.sqrt();
            let threshold = mean * (1.0 + k as f64 * (stddev / 128.0 - 1.0));
            binary[y * width + x] = gray.get_pixel(x as u32, y as u32)[0] as f64 <= threshold;
        }
    }
    binary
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

/// Merge small disconnected marks (the dot of `i`/`j`, accents) into the glyph
/// body directly beneath them.
///
/// Fonts frequently render the dot of `i` and `j` as a separate connected
/// component. Left alone, the dot is segmented as its own glyph — and, because
/// it does not vertically overlap the text band, often as its own line — which
/// injects spurious characters and stray lines into the output. A mark is
/// merged into the component below it when the mark sits directly above with a
/// small vertical gap, overlaps it horizontally, and is much smaller than the
/// body. Merging is iterative so stacked marks (e.g. a diaeresis) collapse too.
///
/// Merge order is deterministic: the lowest-indexed mark that can merge merges
/// first, and among that mark's candidate bodies the lowest-indexed one wins.
/// `is_mark_above` requires horizontal overlap and a body top edge below the
/// mark's bottom edge, so candidate bodies are restricted to a uniform grid
/// over x- and y-ranges. That keeps the repeated first-pair search near-linear
/// in the component count instead of quadratic, which matters on noisy scans
/// with tens of thousands of components.
fn merge_vertical_marks(components: Vec<Component>) -> Vec<Component> {
    let count = components.len();
    if count < 2 {
        return components;
    }

    let mut grid = MergeGrid::new(&components);
    let mut slots: Vec<Option<Component>> = components.into_iter().map(Some).collect();
    for (index, slot) in slots.iter().enumerate() {
        if let Some(component) = slot {
            grid.insert(index, component);
        }
    }

    loop {
        // Find the lowest-indexed mark that has a valid body; among that
        // mark's candidates the lowest-indexed valid body wins.
        let mut merge: Option<(usize, usize, Component, Component)> = None;
        'find: for i in 0..count {
            let Some(mark) = slots[i] else { continue };
            let mut best: Option<(usize, Component)> = None;
            for j in grid.candidates(&mark) {
                // Only consider candidates that could improve the answer.
                if j == i || best.is_some_and(|(current, _)| current <= j) {
                    continue;
                }
                if let Some(body) = slots[j] {
                    if is_mark_above(mark, body) {
                        best = Some((j, body));
                    }
                }
            }
            if let Some((j, body)) = best {
                merge = Some((i, j, mark, body));
                break 'find;
            }
        }
        let Some((i, j, mark_old, body_old)) = merge else {
            break;
        };

        // Drop both components from their current grid cells.
        grid.remove(i, &mark_old);
        grid.remove(j, &body_old);

        // The union takes the mark's slot; the body's slot is cleared.
        let union = union_component(mark_old, body_old);
        slots[i] = Some(union);
        slots[j] = None;

        // Re-insert the merged component using its widened bounding box.
        grid.insert(i, &union);
    }

    slots.into_iter().flatten().collect()
}

/// Uniform grid over x-ranges used to find candidate merge bodies.
///
/// A mark can only merge with a body whose x-range overlaps its own, so
/// candidate bodies live in the grid cells the mark's x-range touches.
/// Single-pixel components are never inserted: `is_mark_above` requires
/// `mark.area <= body.area * 0.5` with `mark.area >= 1`, so a one-pixel body
/// can never qualify. Excluding them shrinks candidate lists on noisy scans
/// without changing any merge decision.
struct MergeGrid {
    cells: Vec<Vec<usize>>,
    cols: usize,
}

impl MergeGrid {
    const CELL_WIDTH: u32 = 16;

    fn new(components: &[Component]) -> Self {
        let max_x = components
            .iter()
            .map(|component| component.x1)
            .max()
            .unwrap_or(0);
        let cols = (max_x / Self::CELL_WIDTH + 1) as usize;
        Self {
            cells: vec![Vec::new(); cols],
            cols,
        }
    }

    fn insert(&mut self, index: usize, component: &Component) {
        if component.area <= 1 {
            return;
        }
        let first = (component.x0 / Self::CELL_WIDTH) as usize;
        let last = (component.x1 / Self::CELL_WIDTH) as usize;
        for cell in self.cells.iter_mut().take(last + 1).skip(first) {
            cell.push(index);
        }
    }

    fn remove(&mut self, index: usize, component: &Component) {
        if component.area <= 1 {
            return;
        }
        let first = (component.x0 / Self::CELL_WIDTH) as usize;
        let last = (component.x1 / Self::CELL_WIDTH) as usize;
        for cell in self.cells.iter_mut().take(last + 1).skip(first) {
            if let Some(position) = cell.iter().position(|&value| value == index) {
                cell.remove(position);
            }
        }
    }

    /// Candidate bodies for a mark: all components in the grid cells the
    /// mark's x-range touches.
    fn candidates(&self, mark: &Component) -> impl Iterator<Item = usize> + '_ {
        let first = (mark.x0 / Self::CELL_WIDTH) as usize;
        let last = ((mark.x1 / Self::CELL_WIDTH) as usize).min(self.cols - 1);
        self.cells[first..=last].iter().flatten().copied()
    }
}

/// Whether `mark` is a small detached mark sitting directly above `body`.
fn is_mark_above(mark: Component, body: Component) -> bool {
    // The mark must sit above the body with only a small vertical gap.
    if mark.y1 >= body.y0 {
        return false;
    }
    let gap = body.y0 - mark.y1;
    if gap as f32 > body.height() as f32 * 0.6 {
        return false;
    }
    // The mark must overlap the body horizontally (centered above it).
    let lo = mark.x0.max(body.x0);
    let hi = mark.x1.min(body.x1);
    if lo > hi {
        return false;
    }
    // The mark must be much smaller than the body (a dot, not a full glyph).
    if mark.height() as f32 > body.height() as f32 * 0.5 {
        return false;
    }
    (mark.area as f32) <= (body.area as f32) * 0.5
}

/// Bounding box enclosing both components, with the combined ink area.
fn union_component(a: Component, b: Component) -> Component {
    Component {
        x0: a.x0.min(b.x0),
        y0: a.y0.min(b.y0),
        x1: a.x1.max(b.x1),
        y1: a.y1.max(b.y1),
        area: a.area + b.area,
    }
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

/// Crop a template to its inked extent and stretch it back to the full 5x7
/// grid, so partial-extent glyphs (x-height lowercase, digits like 1) are
/// compared under the same bbox-stretch the classifier applies to components.
/// Full-extent templates are returned unchanged.
fn normalize_template(template: &[bool; CELLS]) -> [bool; CELLS] {
    let inked_rows: Vec<usize> = (0..H)
        .filter(|y| (0..W).any(|x| template[y * W + x]))
        .collect();
    let inked_cols: Vec<usize> = (0..W)
        .filter(|x| (0..H).any(|y| template[y * W + x]))
        .collect();
    let (Some(&r0), Some(&r1), Some(&c0), Some(&c1)) = (
        inked_rows.first(),
        inked_rows.last(),
        inked_cols.first(),
        inked_cols.last(),
    ) else {
        return *template;
    };
    if r0 == 0 && r1 == H - 1 && c0 == 0 && c1 == W - 1 {
        return *template;
    }
    let mut out = [false; CELLS];
    for ty in 0..H {
        for tx in 0..W {
            let sy = r0 + ty * (r1 - r0 + 1) / H;
            let sx = c0 + tx * (c1 - c0 + 1) / W;
            out[ty * W + tx] = template[sy.min(r1) * W + sx.min(c1)];
        }
    }
    out
}

fn classify_pattern(pattern: &[bool; CELLS]) -> (char, f32) {
    let mut best = ('?', -1.0f32);
    for (character, template) in templates() {
        let normalized = normalize_template(&template);
        let distance = pattern
            .iter()
            .zip(normalized.iter())
            .filter(|(actual, expected)| actual != expected)
            .count();
        let score = 1.0 - distance as f32 / CELLS as f32;
        if score > best.1 {
            best = (character, score);
        }
    }
    best
}

/// Return the 5x7 template alphabet (A-Z, 0-9, a-z) as bit patterns.
#[allow(clippy::too_many_lines)]
fn templates() -> Vec<(char, [bool; CELLS])> {
    let rows: [(char, [&str; H]); 62] = [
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
        (
            'a',
            [
                "00000", "00000", "01110", "10001", "00011", "01111", "10001",
            ],
        ),
        (
            'b',
            [
                "10000", "10000", "11110", "10001", "10001", "10001", "11110",
            ],
        ),
        (
            'c',
            [
                "00000", "00000", "01111", "10000", "10000", "10000", "01111",
            ],
        ),
        (
            'd',
            [
                "00001", "00001", "01111", "10001", "10001", "10001", "01111",
            ],
        ),
        (
            'e',
            [
                "00000", "00000", "01110", "10001", "11111", "10000", "01111",
            ],
        ),
        (
            'f',
            [
                "00110", "01000", "01000", "11110", "01000", "01000", "01000",
            ],
        ),
        (
            'g',
            [
                "00000", "00000", "01110", "10001", "10001", "01110", "00010",
            ],
        ),
        (
            'h',
            [
                "10000", "10000", "10000", "11110", "10001", "10001", "10001",
            ],
        ),
        (
            'i',
            [
                "00100", "00000", "00100", "00100", "00100", "00100", "01100",
            ],
        ),
        (
            'j',
            [
                "00100", "00000", "00100", "00100", "10100", "10100", "01000",
            ],
        ),
        (
            'k',
            [
                "10000", "10000", "10010", "10100", "11000", "10100", "10010",
            ],
        ),
        (
            'l',
            [
                "01000", "01000", "01000", "01000", "01000", "01000", "00110",
            ],
        ),
        (
            'm',
            [
                "00000", "00000", "11011", "10101", "10101", "10101", "10101",
            ],
        ),
        (
            'n',
            [
                "00000", "00000", "11110", "10001", "10001", "10001", "10001",
            ],
        ),
        (
            'o',
            [
                "00000", "00000", "01110", "10001", "10001", "10001", "01110",
            ],
        ),
        (
            'p',
            [
                "00000", "00000", "11110", "10001", "10001", "11110", "10000",
            ],
        ),
        (
            'q',
            [
                "00000", "00000", "01111", "10001", "10001", "01111", "00001",
            ],
        ),
        (
            'r',
            [
                "00000", "00000", "10110", "11001", "10000", "10000", "10000",
            ],
        ),
        (
            's',
            [
                "00000", "00000", "01111", "10000", "01110", "00001", "11110",
            ],
        ),
        (
            't',
            [
                "01000", "01000", "11110", "01000", "01000", "01001", "00110",
            ],
        ),
        (
            'u',
            [
                "00000", "00000", "10001", "10001", "10001", "10011", "01101",
            ],
        ),
        (
            'v',
            [
                "00000", "00000", "10001", "10001", "01010", "01010", "00100",
            ],
        ),
        (
            'w',
            [
                "00000", "00000", "10001", "10001", "10101", "11011", "10101",
            ],
        ),
        (
            'x',
            [
                "00000", "00000", "10001", "01010", "00100", "01010", "10001",
            ],
        ),
        (
            'y',
            [
                "00000", "00000", "10001", "10001", "01010", "00100", "01000",
            ],
        ),
        (
            'z',
            [
                "00000", "00000", "11111", "00010", "00100", "01000", "11111",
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
        // 26 uppercase + 10 digits + 26 lowercase = 62.
        assert_eq!(templates().len(), 62);
    }

    #[test]
    fn expanded_alphabet_is_present_and_classifiable() {
        // Verify the expanded alphabet (A-Z, 0-9, a-z) is present and that
        // each template classifies to itself under the same inked-extent
        // normalization the pipeline applies to components. This also
        // verifies the normalized templates remain mutually distinguishable.
        let alphabet = templates();
        assert_eq!(alphabet.len(), 62, "expected 62 templates");
        for (character, pattern) in &alphabet {
            // The pipeline stretches a component's inked bbox to 5x7; the
            // equivalent pattern for an exact template render is the
            // normalized template itself.
            let normalized = normalize_template(pattern);
            let (matched, score) = classify_pattern(&normalized);
            assert_eq!(
                matched, *character,
                "template {character:?} did not match itself (score {score:.2})"
            );
            assert!(score >= 0.66, "template {character:?} scored {score:.2}");
        }
    }

    #[test]
    fn every_template_round_trips_through_full_pipeline() {
        // Render each template at 2px per cell (realistic glyph scale where
        // strokes are >= 2px and survive the component noise filter) and
        // verify the full pipeline returns the character.
        for (character, pattern) in templates() {
            let mut image = GrayImage::from_pixel(32, 32, Luma([255]));
            for y in 0..H {
                for x in 0..W {
                    if pattern[y * W + x] {
                        for dy in 0..2 {
                            for dx in 0..2 {
                                image.put_pixel(
                                    8 + x as u32 * 2 + dx,
                                    8 + y as u32 * 2 + dy,
                                    Luma([0]),
                                );
                            }
                        }
                    }
                }
            }
            let dynamic = DynamicImage::ImageLuma8(image);
            let result = recognize(&dynamic, &OcrOptions::default()).unwrap();
            assert_eq!(
                result.text.trim(),
                character.to_string(),
                "template {character:?} did not round-trip"
            );
        }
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

    fn render_pattern(image: &mut GrayImage, pattern: &[bool; CELLS], base_x: u32, base_y: u32) {
        for y in 0..H {
            for x in 0..W {
                if pattern[y * W + x] {
                    image.put_pixel(base_x + x as u32, base_y + y as u32, Luma([0]));
                }
            }
        }
    }

    fn template_for(character: char) -> [bool; CELLS] {
        templates()
            .into_iter()
            .find(|(c, _)| *c == character)
            .unwrap()
            .1
    }

    #[test]
    fn overlapping_glyphs_group_into_one_line() {
        // A tall glyph and a short mark that overlap vertically stay on one
        // line even though their centers are far apart.
        let mut image = GrayImage::from_pixel(32, 16, Luma([255]));
        render_pattern(&mut image, &template_for('A'), 0, 0);
        // A 2x3 mark at the baseline of the 'A' line (rows 4-6), overlapping
        // it. It is tall enough to pass the component height filter.
        for y in 4..7 {
            for x in 8..10 {
                image.put_pixel(x, y, Luma([0]));
            }
        }
        let result = recognize(&DynamicImage::ImageLuma8(image), &OcrOptions::default()).unwrap();
        // The mark is a low-score glyph (replaced), but both stay on line 0.
        assert_eq!(result.glyphs.len(), 2);
        assert!(result.glyphs.iter().all(|g| g.line == 0));
    }

    #[test]
    fn touching_glyphs_are_split_at_valley() {
        // A touching pair (bridge pixel) plus two normal glyphs: the median
        // glyph width is the normal width, so the wide touching component is
        // split at its interior valley back into two glyphs.
        let mut image = GrayImage::from_pixel(32, 16, Luma([255]));
        let a = template_for('A');
        render_pattern(&mut image, &a, 0, 0);
        render_pattern(&mut image, &a, 6, 0);
        render_pattern(&mut image, &a, 12, 0);
        render_pattern(&mut image, &a, 18, 0);
        // Bridge pixel connecting the first two glyphs at the middle row.
        image.put_pixel(5, 3, Luma([0]));
        let result = recognize(&DynamicImage::ImageLuma8(image), &OcrOptions::default()).unwrap();
        // The bridge merges the first two into one wide component; the valley
        // splitter separates them, yielding four glyphs on one line.
        assert_eq!(result.glyphs.len(), 4);
        assert_eq!(result.text, "AAAA");
    }

    #[test]
    fn glyph_line_and_space_before_are_recorded() {
        let mut image = GrayImage::from_pixel(32, 16, Luma([255]));
        render_pattern(&mut image, &template_for('A'), 0, 0);
        render_pattern(&mut image, &template_for('B'), 16, 0);
        let result = recognize(&DynamicImage::ImageLuma8(image), &OcrOptions::default()).unwrap();
        assert_eq!(result.glyphs.len(), 2);
        assert_eq!(result.glyphs[0].line, 0);
        assert!(!result.glyphs[0].space_before);
        assert_eq!(result.glyphs[1].line, 0);
        assert!(result.glyphs[1].space_before);
    }

    #[test]
    fn split_wide_component_splits_touching_pair() {
        // Direct unit test of the valley splitter: a wide component with a
        // narrow interior valley is split into two parts.
        let width = 11u32;
        let height = 7u32;
        let mut binary = vec![false; (width * height) as usize];
        // Two 5-wide blocks separated by a single-column valley at x=5.
        for y in 0..height {
            for x in 0..width {
                if x != 5 {
                    binary[(y * width + x) as usize] = true;
                }
            }
        }
        let component = Component {
            x0: 0,
            y0: 0,
            x1: width - 1,
            y1: height - 1,
            area: 0,
        };
        let parts = split_wide_component(&binary, width, component, 5.0);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].x0, 0);
        assert_eq!(parts[0].x1, 4);
        assert_eq!(parts[1].x0, 6);
        assert_eq!(parts[1].x1, 10);
    }

    #[test]
    fn split_wide_component_keeps_narrow_component() {
        // A component narrower than 1.8x the median width is not split.
        let width = 5u32;
        let height = 7u32;
        let binary = vec![true; (width * height) as usize];
        let component = Component {
            x0: 0,
            y0: 0,
            x1: width - 1,
            y1: height - 1,
            area: 0,
        };
        let parts = split_wide_component(&binary, width, component, 5.0);
        assert_eq!(parts.len(), 1);
    }

    #[test]
    fn default_binarization_is_otsu() {
        assert_eq!(OcrOptions::default().binarization, BinarizationMode::Otsu);
    }

    #[test]
    fn sauvola_separates_ink_under_uneven_lighting() {
        // Left half bright paper (220), right half shadowed paper (80),
        // ink bars (20) spanning both halves. A global threshold cannot
        // separate ink from the shadowed paper; Sauvola adapts locally.
        let width = 120u32;
        let height = 40u32;
        let image = GrayImage::from_fn(width, height, |x, y| {
            let ink = (x % 20) < 3 && y > 5 && y < 35;
            let paper = if x < width / 2 { 220 } else { 80 };
            image::Luma([if ink { 20 } else { paper }])
        });
        let otsu = otsu_threshold(&image);
        let otsu_binary: Vec<bool> = image.pixels().map(|p| p[0] <= otsu).collect();
        // Otsu merges the shadowed paper (80) into the ink class.
        assert!(otsu_binary[100usize]);
        let sauvola = sauvola_binary(&image, SAUVOLA_WINDOW, SAUVOLA_K);
        // Sauvola keeps both paper regions white and the ink bars black.
        assert!(!sauvola[100usize]);
        assert!(!sauvola[50usize]);
        assert!(sauvola[20 * width as usize + 1]);
    }

    #[test]
    fn sauvola_mode_is_deterministic_and_recognizes_glyphs() {
        let image = GrayImage::from_fn(60, 40, |x, y| {
            let ink = (10..15).contains(&x) && (10..17).contains(&y);
            image::Luma([if ink { 0 } else { 255 }])
        });
        let options = OcrOptions {
            binarization: BinarizationMode::Sauvola,
            ..Default::default()
        };
        let first = recognize(&DynamicImage::ImageLuma8(image.clone()), &options).unwrap();
        let second = recognize(&DynamicImage::ImageLuma8(image), &options).unwrap();
        assert_eq!(first.text, second.text);
        assert!(!first.glyphs.is_empty());
    }
}
