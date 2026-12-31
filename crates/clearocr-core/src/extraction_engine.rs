//! Extraction engine: applies extraction strategies and validation rules.
//!
//! This module implements the behavior for the extraction contract defined
//! in [`crate::extraction`]. It turns an [`ExtractionTemplate`] field
//! definition plus a [`Document`] into a [`FieldCandidate`], and applies
//! validation rules to produce [`ValidationResult`]s.
//!
//! Design principles (IR plan §3.1):
//! - Extraction never mutates the canonical source document.
//! - Every candidate value carries source locator(s), extraction method,
//!   validation results and review state.
//! - Regex patterns are compiled once per call; invalid patterns are typed
//!   errors, never panics.
//! - All iteration is deterministic: pages in index order, blocks in
//!   document order, spans in order.

use regex::Regex;

use crate::contract::BoundingBox;
use crate::extraction::{
    ExtractionMethod, ExtractionStrategy, FieldCandidate, FieldDefinition, FieldType,
    Normalization, SourceLocator, SourceRegion, TableCellRef, TypedValue, ValidationResult,
    ValidationRule, ValidationState, ValuePlacement,
};
use crate::ir::{Block, Document, Page, Span};

/// A block's contribution to the regex search text.
struct BlockSpan {
    page: u32,
    block_id: String,
    bounds: Option<BoundingBox>,
    start: usize,
    end: usize,
}

/// Errors that can occur while extracting fields.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ExtractionError {
    /// A regex pattern in the template failed to compile.
    #[error("invalid regex pattern {pattern:?}: {reason}")]
    InvalidRegex {
        /// The pattern that failed to compile.
        pattern: String,
        /// Why compilation failed.
        reason: String,
    },
    /// The requested capture group does not exist in the match.
    #[error("capture group {group} not present in regex match")]
    MissingCaptureGroup {
        /// The missing group index.
        group: u32,
    },
    /// The referenced page does not exist in the document.
    #[error("page {page} not found in document (document has {available} pages)")]
    PageNotFound {
        /// The missing page index.
        page: u32,
        /// Number of pages in the document.
        available: u32,
    },
    /// The label text was not found in the search region.
    #[error("label {label:?} not found in the search region")]
    LabelNotFound {
        /// The label text that was not found.
        label: String,
    },
    /// The referenced table block does not exist.
    #[error("table block {block_id:?} not found in document")]
    TableBlockNotFound {
        /// The missing block ID.
        block_id: String,
    },
    /// The referenced table cell is out of range.
    #[error(
        "table cell ({row}, {column}) out of range in block {block_id:?} (table has {rows} rows)"
    )]
    TableCellOutOfRange {
        /// The row index.
        row: u32,
        /// The column index.
        column: u32,
        /// The table block ID.
        block_id: String,
        /// Number of rows in the table.
        rows: u32,
    },
}

/// Extracts the concatenated text content of a block.
///
/// Mirrors the text semantics of the Markdown exporter: spans in order,
/// table rows joined by newlines, cells by tabs.
fn block_text(block: &Block) -> String {
    use crate::ir::BlockKind;
    match &block.kind {
        BlockKind::Table { rows } => {
            let mut output = String::new();
            for (row_idx, row) in rows.iter().enumerate() {
                if row_idx > 0 {
                    output.push('\n');
                }
                for (cell_idx, cell) in row.cells.iter().enumerate() {
                    if cell_idx > 0 {
                        output.push('\t');
                    }
                    output.push_str(&spans_text(&cell.spans));
                }
            }
            output
        }
        BlockKind::Figure { caption, .. } => caption.clone().unwrap_or_default(),
        BlockKind::Equation { latex } => latex.clone(),
        BlockKind::Code { text, .. } => text.clone(),
        _ => spans_text(&block.spans),
    }
}

/// Extracts the concatenated text content of a span sequence.
fn spans_text(spans: &[Span]) -> String {
    let mut output = String::new();
    for span in spans {
        match span {
            Span::Text { text, .. } | Span::Code { text, .. } => output.push_str(text),
            Span::Equation { latex } => output.push_str(latex),
            Span::Hyperlink { text, url, .. } => {
                if let Some(t) = text {
                    output.push_str(t);
                } else {
                    output.push_str(url);
                }
            }
        }
    }
    output
}

/// Returns `true` when two bounding boxes intersect (non-zero overlap).
fn boxes_intersect(a: &BoundingBox, b: &BoundingBox) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
}

/// Returns `true` when box `a` is entirely to the right of box `b`
/// (a.x >= b.x + b.width) with vertical overlap.
fn is_right_of(a: &BoundingBox, b: &BoundingBox) -> bool {
    a.x >= b.x + b.width && a.y < b.y + b.height && b.y < a.y + a.height
}

/// Returns `true` when box `a` is entirely below box `b`
/// (a.y >= b.y + b.height) with horizontal overlap.
fn is_below(a: &BoundingBox, b: &BoundingBox) -> bool {
    a.y >= b.y + b.height && a.x < b.x + b.width && b.x < a.x + a.width
}

/// Finds the page with the given zero-based index.
fn find_page(document: &Document, index: u32) -> Result<&Page, ExtractionError> {
    document
        .pages
        .iter()
        .find(|p| p.index == index)
        .ok_or(ExtractionError::PageNotFound {
            page: index,
            available: document.pages.len() as u32,
        })
}

/// Collects the blocks of a page that match a source region.
///
/// - `block_id` set: only the block with that ID.
/// - `bounds` set: blocks whose bounds intersect the region bounds.
/// - neither: every block on the page, in document order.
fn region_blocks<'a>(page: &'a Page, region: &SourceRegion) -> Vec<&'a Block> {
    if let Some(block_id) = &region.block_id {
        return page
            .blocks
            .iter()
            .filter(|b| &b.block_id == block_id)
            .collect();
    }
    if let Some(bounds) = &region.bounds {
        return page
            .blocks
            .iter()
            .filter(|b| {
                b.bounds
                    .as_ref()
                    .is_some_and(|bb| boxes_intersect(bb, bounds))
            })
            .collect();
    }
    page.blocks.iter().collect()
}

/// Extracts a field value using the region-text strategy.
///
/// Concatenates the text of all blocks matching the region, in document
/// order. The source locator points at the first matching block (or the
/// page when no block matched).
fn extract_region_text(
    document: &Document,
    region: &SourceRegion,
) -> Result<(String, Vec<SourceLocator>), ExtractionError> {
    let page = find_page(document, region.page)?;
    let blocks = region_blocks(page, region);
    let mut text = String::new();
    let mut locators = Vec::new();
    for block in &blocks {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&block_text(block));
        locators.push(SourceLocator {
            page: region.page,
            block_id: Some(block.block_id.clone()),
            bounds: block.bounds,
            cell: None,
        });
    }
    if locators.is_empty() {
        locators.push(SourceLocator {
            page: region.page,
            block_id: None,
            bounds: region.bounds,
            cell: None,
        });
    }
    Ok((text, locators))
}

/// Extracts a field value using the regex strategy.
///
/// Applies the pattern to the text of the region (or the whole document
/// when no region is given) and returns the selected capture group.
fn extract_regex(
    document: &Document,
    pattern: &str,
    region: Option<&SourceRegion>,
    group: Option<u32>,
) -> Result<(String, Vec<SourceLocator>), ExtractionError> {
    let regex = Regex::new(pattern).map_err(|e| ExtractionError::InvalidRegex {
        pattern: pattern.to_string(),
        reason: e.to_string(),
    })?;
    let group = group.unwrap_or(0);

    // Build the search text and a parallel list of block spans so a match
    // can be traced back to its source block.
    let mut search_text = String::new();
    let mut block_spans: Vec<BlockSpan> = Vec::new();
    match region {
        Some(region) => {
            let page = find_page(document, region.page)?;
            for block in region_blocks(page, region) {
                let start = search_text.len();
                search_text.push_str(&block_text(block));
                search_text.push('\n');
                let end = search_text.len();
                block_spans.push(BlockSpan {
                    page: region.page,
                    block_id: block.block_id.clone(),
                    bounds: block.bounds,
                    start,
                    end,
                });
            }
        }
        None => {
            for page in &document.pages {
                for block in &page.blocks {
                    let start = search_text.len();
                    search_text.push_str(&block_text(block));
                    search_text.push('\n');
                    let end = search_text.len();
                    block_spans.push(BlockSpan {
                        page: page.index,
                        block_id: block.block_id.clone(),
                        bounds: block.bounds,
                        start,
                        end,
                    });
                }
            }
        }
    }

    let captures = regex
        .captures(&search_text)
        .ok_or(ExtractionError::MissingCaptureGroup { group })?;
    let m = captures
        .get(group as usize)
        .ok_or(ExtractionError::MissingCaptureGroup { group })?;
    let value = m.as_str().to_string();

    // Trace the match back to the block(s) it overlaps.
    let mut locators = Vec::new();
    for span in &block_spans {
        if m.start() < span.end && span.start < m.end() {
            locators.push(SourceLocator {
                page: span.page,
                block_id: Some(span.block_id.clone()),
                bounds: span.bounds,
                cell: None,
            });
        }
    }
    if locators.is_empty() {
        locators.push(SourceLocator {
            page: document.pages.first().map_or(0, |p| p.index),
            block_id: None,
            bounds: None,
            cell: None,
        });
    }
    Ok((value, locators))
}

/// Extracts a field value using the label/value geometry strategy.
///
/// Locates the label text (case-insensitive substring) in the region (or
/// whole document), then extracts the value by placement:
/// - `Right`: text of the nearest block to the right on the same line.
/// - `Below`: text of the nearest block below.
/// - `SameLine`: text following the label within the same block.
fn extract_label_value(
    document: &Document,
    label: &str,
    placement: ValuePlacement,
    region: Option<&SourceRegion>,
) -> Result<(String, Vec<SourceLocator>), ExtractionError> {
    let label_lower = label.to_lowercase();

    // Gather candidate blocks: region-restricted or whole document.
    let mut candidates: Vec<(u32, &Block)> = Vec::new();
    match region {
        Some(region) => {
            let page = find_page(document, region.page)?;
            for block in region_blocks(page, region) {
                candidates.push((region.page, block));
            }
        }
        None => {
            for page in &document.pages {
                for block in &page.blocks {
                    candidates.push((page.index, block));
                }
            }
        }
    }

    // Find the block containing the label.
    let (label_page, label_block) = candidates
        .iter()
        .find(|(_, b)| block_text(b).to_lowercase().contains(&label_lower))
        .ok_or_else(|| ExtractionError::LabelNotFound {
            label: label.to_string(),
        })?;

    match placement {
        ValuePlacement::SameLine => {
            // Text following the label within the same block.
            let text = block_text(label_block);
            let lower = text.to_lowercase();
            let value = match lower.find(&label_lower) {
                Some(pos) => text[pos + label.len()..].trim().to_string(),
                None => String::new(),
            };
            Ok((
                value,
                vec![SourceLocator {
                    page: *label_page,
                    block_id: Some(label_block.block_id.clone()),
                    bounds: label_block.bounds,
                    cell: None,
                }],
            ))
        }
        ValuePlacement::Right | ValuePlacement::Below => {
            // Nearest block to the right of / below the label block.
            let label_bounds = label_block.bounds;
            let mut best: Option<(u32, &Block, u32)> = None; // (distance, page, block)
            for (page_idx, block) in &candidates {
                if block.block_id == label_block.block_id && *page_idx == *label_page {
                    continue;
                }
                if let (Some(bb), Some(lb)) = (block.bounds, label_bounds) {
                    let (qualifies, distance) = match placement {
                        ValuePlacement::Right => (is_right_of(&bb, &lb), bb.x - (lb.x + lb.width)),
                        _ => (is_below(&bb, &lb), bb.y - (lb.y + lb.height)),
                    };
                    if qualifies && best.is_none_or(|(d, _, _)| distance < d) {
                        best = Some((distance, block, *page_idx));
                    }
                }
            }
            match best {
                Some((_, block, page_idx)) => Ok((
                    block_text(block),
                    vec![SourceLocator {
                        page: page_idx,
                        block_id: Some(block.block_id.clone()),
                        bounds: block.bounds,
                        cell: None,
                    }],
                )),
                None => Ok((
                    String::new(),
                    vec![SourceLocator {
                        page: *label_page,
                        block_id: Some(label_block.block_id.clone()),
                        bounds: label_block.bounds,
                        cell: None,
                    }],
                )),
            }
        }
    }
}

/// Extracts a field value using the table-cell strategy.
///
/// References a specific cell by table block ID and grid position.
fn extract_table_cell(
    document: &Document,
    table_block_id: &str,
    row: u32,
    column: u32,
) -> Result<(String, Vec<SourceLocator>), ExtractionError> {
    for page in &document.pages {
        for block in &page.blocks {
            if block.block_id != table_block_id {
                continue;
            }
            if let crate::ir::BlockKind::Table { rows } = &block.kind {
                let row_idx = row as usize;
                if row_idx >= rows.len() {
                    return Err(ExtractionError::TableCellOutOfRange {
                        row,
                        column,
                        block_id: table_block_id.to_string(),
                        rows: rows.len() as u32,
                    });
                }
                let cells = &rows[row_idx].cells;
                let col_idx = column as usize;
                if col_idx >= cells.len() {
                    return Err(ExtractionError::TableCellOutOfRange {
                        row,
                        column,
                        block_id: table_block_id.to_string(),
                        rows: rows.len() as u32,
                    });
                }
                let cell = &cells[col_idx];
                return Ok((
                    spans_text(&cell.spans),
                    vec![SourceLocator {
                        page: page.index,
                        block_id: Some(table_block_id.to_string()),
                        bounds: cell.bounds,
                        cell: Some(TableCellRef {
                            table_block_id: table_block_id.to_string(),
                            row,
                            column,
                        }),
                    }],
                ));
            }
        }
    }
    Err(ExtractionError::TableBlockNotFound {
        block_id: table_block_id.to_string(),
    })
}

/// Applies the normalization steps to a raw value, in order.
fn normalize(value: &str, steps: &[Normalization]) -> String {
    let mut out = value.to_string();
    for step in steps {
        out = match step {
            Normalization::None => out,
            Normalization::Trim => out.trim().to_string(),
            Normalization::CollapseWhitespace => {
                let mut collapsed = String::with_capacity(out.len());
                let mut in_space = false;
                for ch in out.chars() {
                    if ch.is_whitespace() {
                        if !in_space && !collapsed.is_empty() {
                            collapsed.push(' ');
                        }
                        in_space = true;
                    } else {
                        collapsed.push(ch);
                        in_space = false;
                    }
                }
                collapsed
            }
            Normalization::Lowercase => out.to_lowercase(),
            Normalization::Uppercase => out.to_uppercase(),
        };
    }
    out
}

/// Parses a normalized value into the field's declared data type.
///
/// Returns `None` when parsing fails; the `TypeMatch` validator reports
/// the failure rather than this function panicking.
fn parse_typed(value: &str, data_type: FieldType) -> Option<TypedValue> {
    match data_type {
        FieldType::Text => Some(TypedValue::Text(value.to_string())),
        FieldType::Number => value.trim().parse::<f64>().ok().map(TypedValue::Number),
        FieldType::Date => {
            if is_valid_iso_date(value.trim()) {
                Some(TypedValue::Date(value.trim().to_string()))
            } else {
                None
            }
        }
        FieldType::Boolean => match value.trim().to_lowercase().as_str() {
            "true" | "yes" | "1" => Some(TypedValue::Boolean(true)),
            "false" | "no" | "0" => Some(TypedValue::Boolean(false)),
            _ => None,
        },
        FieldType::List => {
            let items: Vec<String> = value
                .split([',', ';', '\n'])
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            Some(TypedValue::List(items))
        }
    }
}

/// Returns `true` when the string is a valid ISO 8601 calendar date
/// (YYYY-MM-DD) with a real month/day combination.
fn is_valid_iso_date(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() != 10 {
        return false;
    }
    let digits = |range: std::ops::Range<usize>| bytes[range].iter().all(u8::is_ascii_digit);
    if !digits(0..4) || bytes[4] != b'-' || !digits(5..7) || bytes[7] != b'-' || !digits(8..10) {
        return false;
    }
    let year: u32 = s[0..4].parse().unwrap_or(0);
    let month: u32 = s[5..7].parse().unwrap_or(0);
    let day: u32 = s[8..10].parse().unwrap_or(0);
    if !(1..=12).contains(&month) || day < 1 {
        return false;
    }
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400) {
                29
            } else {
                28
            }
        }
        _ => return false,
    };
    day <= days_in_month
}

/// Applies one validation rule to a candidate value.
fn apply_rule(rule: &ValidationRule, value: &str, data_type: FieldType) -> ValidationResult {
    match rule {
        ValidationRule::NonEmpty => {
            let (state, explanation) = if value.trim().is_empty() {
                (ValidationState::Fail, "value is empty")
            } else {
                (ValidationState::Pass, "value is non-empty")
            };
            ValidationResult {
                validator_id: "non_empty".to_string(),
                state,
                explanation: explanation.to_string(),
            }
        }
        ValidationRule::Pattern { pattern } => {
            let id = format!("pattern:{pattern}");
            match Regex::new(pattern) {
                Ok(re) if re.is_match(value) => ValidationResult {
                    validator_id: id,
                    state: ValidationState::Pass,
                    explanation: "value matches pattern".to_string(),
                },
                Ok(_) => ValidationResult {
                    validator_id: id,
                    state: ValidationState::Fail,
                    explanation: "value does not match pattern".to_string(),
                },
                Err(e) => ValidationResult {
                    validator_id: id,
                    state: ValidationState::Unknown,
                    explanation: format!("pattern failed to compile: {e}"),
                },
            }
        }
        ValidationRule::TypeMatch => {
            let id = format!("type_match:{data_type:?}");
            let parsed = parse_typed(value, data_type).is_some();
            ValidationResult {
                validator_id: id,
                state: if parsed {
                    ValidationState::Pass
                } else {
                    ValidationState::Fail
                },
                explanation: if parsed {
                    "value parses as the declared type".to_string()
                } else {
                    "value does not parse as the declared type".to_string()
                },
            }
        }
        ValidationRule::Range { min, max } => {
            let id = "range".to_string();
            match value.trim().parse::<f64>() {
                Ok(n) if min.is_some_and(|lo| n < lo) || max.is_some_and(|hi| n > hi) => {
                    ValidationResult {
                        validator_id: id,
                        state: ValidationState::Fail,
                        explanation: format!("value {n} outside allowed range"),
                    }
                }
                Ok(n) => ValidationResult {
                    validator_id: id,
                    state: ValidationState::Pass,
                    explanation: format!("value {n} within allowed range"),
                },
                Err(_) => ValidationResult {
                    validator_id: id,
                    state: ValidationState::Fail,
                    explanation: "value is not numeric; range check not applicable".to_string(),
                },
            }
        }
        ValidationRule::ValidDate => {
            let id = "valid_date".to_string();
            let valid = is_valid_iso_date(value.trim());
            ValidationResult {
                validator_id: id,
                state: if valid {
                    ValidationState::Pass
                } else {
                    ValidationState::Fail
                },
                explanation: if valid {
                    "value is a valid ISO 8601 date".to_string()
                } else {
                    "value is not a valid ISO 8601 date".to_string()
                },
            }
        }
        ValidationRule::Custom { validator_id } => ValidationResult {
            validator_id: validator_id.clone(),
            state: ValidationState::Unknown,
            explanation: "custom validators are resolved by the adapter layer".to_string(),
        },
    }
}

/// Extracts a single field from a document, producing a candidate value.
///
/// The candidate always carries source locator(s), the extraction method,
/// validation results and the initial review state (acceptance
/// requirement). Fields without a strategy produce an empty candidate
/// with a page-level locator and no validation results.
///
/// # Errors
///
/// Returns [`ExtractionError`] when the strategy references a missing
/// page, table block or cell, an invalid regex pattern, or a missing
/// capture group or label.
pub fn extract_field(
    document: &Document,
    field: &FieldDefinition,
) -> Result<FieldCandidate, ExtractionError> {
    let ((raw_value, mut locators), method) = match &field.strategy {
        Some(ExtractionStrategy::RegionText { region }) => (
            extract_region_text(document, region)?,
            ExtractionMethod::RegionText,
        ),
        Some(ExtractionStrategy::Regex {
            pattern,
            region,
            group,
        }) => (
            extract_regex(document, pattern, region.as_ref(), *group)?,
            ExtractionMethod::Regex,
        ),
        Some(ExtractionStrategy::LabelValue {
            label,
            placement,
            region,
        }) => (
            extract_label_value(document, label, *placement, region.as_ref())?,
            ExtractionMethod::LabelValue,
        ),
        Some(ExtractionStrategy::TableCell {
            table_block_id,
            row,
            column,
        }) => (
            extract_table_cell(document, table_block_id, *row, *column)?,
            ExtractionMethod::TableCell,
        ),
        None => ((String::new(), Vec::new()), ExtractionMethod::Manual),
    };

    if locators.is_empty() {
        locators.push(SourceLocator {
            page: document.pages.first().map_or(0, |p| p.index),
            block_id: None,
            bounds: None,
            cell: None,
        });
    }

    let normalized = normalize(&raw_value, &field.normalization);
    let typed_value = parse_typed(&normalized, field.data_type);
    let validation: Vec<ValidationResult> = field
        .validators
        .iter()
        .map(|rule| apply_rule(rule, &normalized, field.data_type))
        .collect();

    let normalized_value = if normalized == raw_value {
        None
    } else {
        Some(normalized)
    };
    Ok(FieldCandidate {
        field_id: field.field_id.clone(),
        raw_value,
        normalized_value,
        typed_value,
        source_locators: locators,
        method,
        validation,
        review_state: crate::extraction::ReviewState::Unreviewed,
        confidence: None,
    })
}

/// Applies an extraction template to a document, producing a run.
///
/// The run is a derived artifact: it links to the document by ID and
/// never mutates the source. Required fields that produce empty values
/// are recorded as warnings.
///
/// # Errors
///
/// Returns [`ExtractionError`] when any field's strategy fails (missing
/// page, table block or cell, invalid regex, missing capture group or
/// label).
pub fn run_template(
    document: &Document,
    template: &crate::extraction::ExtractionTemplate,
    run_id: &str,
) -> Result<crate::extraction::ExtractionRun, ExtractionError> {
    let mut candidates = Vec::new();
    let mut warnings = Vec::new();

    for field in &template.fields {
        let candidate = extract_field(document, field)?;
        if field.required && candidate.raw_value.trim().is_empty() {
            warnings.push(format!(
                "required field {:?} produced no value",
                field.field_id
            ));
        }
        candidates.push(candidate);
    }

    Ok(crate::extraction::ExtractionRun {
        schema_version: crate::extraction::EXTRACTION_SCHEMA_VERSION,
        run_id: run_id.to_string(),
        template_id: template.template_id.clone(),
        template_version: None,
        document_id: document.document_id.clone(),
        document_revision: None,
        status: crate::extraction::RunStatus::Completed,
        candidates,
        warnings,
    })
}
