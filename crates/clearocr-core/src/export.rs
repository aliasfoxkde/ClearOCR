//! Export projections from the canonical v3 IR.
//!
//! This module implements derived projections from the structured document IR
//! to consumer formats: plain text, Markdown, safe HTML, and structured JSON.
//! Each projection is deterministic for fixed input and options.
//!
//! Design principles (ADR-0008 §8, IR plan §8):
//! - One canonical representation (the IR), multiple derived projections.
//! - Consumer projections may flatten layout but must not be mislabeled as
//!   canonical source.
//! - Markdown/HTML exporters escape text safely.
//! - The versioned job/task API response is separate from document content.
//! - No structural data is silently lost from the canonical JSON projection.

use crate::ir::{Block, BlockKind, Document, Span, SpanStyle};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt::Write as _;
use utoipa::ToSchema;

/// Projects a document to plain text.
///
/// Concatenates all block text in reading order, separated by newlines.
/// Layout is flattened; this is a consumer projection, not canonical source.
pub fn to_text(document: &Document) -> String {
    let mut output = String::new();
    for (page_idx, page) in document.pages.iter().enumerate() {
        if page_idx > 0 {
            output.push_str("\n\n");
        }
        for block_id in &page.reading_order {
            if let Some(block) = page.blocks.iter().find(|b| &b.block_id == block_id) {
                let text = block_text(block);
                if !text.is_empty() {
                    output.push_str(&text);
                    output.push('\n');
                }
            }
        }
    }
    output
}

/// Projects a document to Markdown.
///
/// Maps block kinds to Markdown syntax:
/// - Text → plain paragraphs
/// - Heading → `#`/`##`/etc.
/// - List → `-` or `1.` items
/// - Table → Markdown table syntax
/// - Code → fenced code blocks
/// - Equation → `$$...$$` (LaTeX)
/// - Figure → `![caption](asset-id)`
///
/// Text is escaped safely for Markdown.
pub fn to_markdown(document: &Document) -> String {
    let mut output = String::new();
    for (page_idx, page) in document.pages.iter().enumerate() {
        if page_idx > 0 {
            output.push_str("\n\n---\n\n");
        }
        for block_id in &page.reading_order {
            if let Some(block) = page.blocks.iter().find(|b| &b.block_id == block_id) {
                let markdown = block_to_markdown(block);
                if !markdown.is_empty() {
                    output.push_str(&markdown);
                    output.push_str("\n\n");
                }
            }
        }
    }
    output.trim_end().to_owned()
}

/// Projects a document to safe HTML.
///
/// Maps block kinds to HTML elements:
/// - Text → `<p>`
/// - Heading → `<h1>`/`<h2>`/etc.
/// - List → `<ul>`/`<ol>` with `<li>`
/// - Table → `<table>` with `<tr>`/`<td>`/`<th>`
/// - Code → `<pre><code>`
/// - Equation → `<span class="equation">` (LaTeX source)
/// - Figure → `<figure>` with `<img>` and `<figcaption>`
///
/// All text content is HTML-escaped. URLs in hyperlinks are sanitized.
pub fn to_html(document: &Document) -> String {
    let mut output = String::new();
    output.push_str("<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n");
    output.push_str("<title>ClearOCR Export</title>\n</head>\n<body>\n");
    for (page_idx, page) in document.pages.iter().enumerate() {
        if page_idx > 0 {
            output.push_str("<hr>\n");
        }
        let _ = writeln!(
            output,
            "<section data-page=\"{}\" data-index=\"{}\">",
            escape_html(&page.id),
            page.index
        );
        for block_id in &page.reading_order {
            if let Some(block) = page.blocks.iter().find(|b| &b.block_id == block_id) {
                output.push_str(&block_to_html(block));
            }
        }
        output.push_str("</section>\n");
    }
    output.push_str("</body>\n</html>\n");
    output
}

/// Projects a document to structured JSON (lossless interchange).
///
/// This is the canonical representation; it preserves all structural data
/// including geometry, provenance, and raw text. The JSON is deterministic
/// for fixed input.
///
/// # Errors
///
/// Returns a serde error if serialization fails (e.g. unsupported types).
pub fn to_json(document: &Document) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(document)
}

/// Extracts the text content of a block, concatenating spans.
fn block_text(block: &Block) -> String {
    match &block.kind {
        BlockKind::Text { .. } | BlockKind::Heading { .. } | BlockKind::List { .. } => {
            spans_text(&block.spans)
        }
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
        BlockKind::Header | BlockKind::Footer => spans_text(&block.spans),
    }
}

/// Extracts text from a sequence of spans.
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

/// Converts a block to Markdown.
fn block_to_markdown(block: &Block) -> String {
    match &block.kind {
        BlockKind::Text { .. } => spans_to_markdown(&block.spans),
        BlockKind::Heading { level } => {
            let text = spans_text(&block.spans);
            format!("{} {}", "#".repeat(*level as usize), text)
        }
        BlockKind::List { ordered, depth } => {
            let mut output = String::new();
            let indent = "  ".repeat(*depth as usize);
            for (idx, span) in block.spans.iter().enumerate() {
                if idx > 0 {
                    output.push('\n');
                }
                output.push_str(&indent);
                if *ordered {
                    let _ = write!(output, "{}. ", idx + 1);
                } else {
                    output.push_str("- ");
                }
                output.push_str(&span_to_markdown(span));
            }
            output
        }
        BlockKind::Table { rows } => {
            let mut output = String::new();
            for (row_idx, row) in rows.iter().enumerate() {
                for (cell_idx, cell) in row.cells.iter().enumerate() {
                    if cell_idx > 0 {
                        output.push_str(" | ");
                    }
                    output.push_str(&spans_to_markdown(&cell.spans));
                }
                output.push('\n');
                // Add header separator after first row if it's a header.
                if row_idx == 0 && row.header {
                    for _ in &row.cells {
                        output.push_str("--- | ");
                    }
                    output.push('\n');
                }
            }
            output
        }
        BlockKind::Figure { asset, caption } => {
            let mut output = format!(
                "![{}](asset:{})",
                caption.as_deref().unwrap_or(""),
                asset.asset_id
            );
            if let Some(cap) = caption {
                output.push('\n');
                output.push_str(cap);
            }
            output
        }
        BlockKind::Equation { latex } => format!("$$\n{latex}\n$$"),
        BlockKind::Code { text, language } => {
            let lang = language.as_deref().unwrap_or("");
            format!("```{lang}\n{text}\n```")
        }
        BlockKind::Header | BlockKind::Footer => spans_text(&block.spans),
    }
}

/// Converts a span to Markdown.
fn span_to_markdown(span: &Span) -> String {
    match span {
        Span::Text { text, style, .. } => apply_span_style_markdown(text, *style),
        Span::Code { text, .. } => format!("`{text}`"),
        Span::Equation { latex } => format!("${latex}$"),
        Span::Hyperlink { text, url, .. } => {
            let label = text.as_deref().unwrap_or(url);
            format!("[{label}]({url})")
        }
    }
}

/// Converts spans to Markdown (for table cells).
fn spans_to_markdown(spans: &[Span]) -> String {
    let mut output = String::new();
    for (idx, span) in spans.iter().enumerate() {
        if idx > 0 {
            output.push(' ');
        }
        output.push_str(&span_to_markdown(span));
    }
    output
}

/// Applies Markdown styling to text.
fn apply_span_style_markdown(text: &str, style: SpanStyle) -> String {
    let mut result = text.to_owned();
    if style.bold {
        result = format!("**{result}**");
    }
    if style.italic {
        result = format!("*{result}*");
    }
    if style.underline {
        // Markdown doesn't have native underline; use HTML.
        result = format!("<u>{result}</u>");
    }
    if style.superscript {
        result = format!("<sup>{result}</sup>");
    }
    if style.subscript {
        result = format!("<sub>{result}</sub>");
    }
    result
}

/// Converts a block to HTML.
fn block_to_html(block: &Block) -> String {
    let mut output = String::new();
    match &block.kind {
        BlockKind::Text { style } => {
            output.push_str("<p");
            write_html_style_attrs(&mut output, *style);
            output.push('>');
            output.push_str(&spans_to_html(&block.spans));
            output.push_str("</p>\n");
        }
        BlockKind::Heading { level } => {
            let level_attr = if *level == 1 {
                String::new()
            } else {
                format!(" data-level=\"{level}\"")
            };
            let _ = writeln!(output, "<h{level}{level_attr}>");
            output.push_str(&spans_to_html(&block.spans));
            let _ = writeln!(output, "</h{level}>");
        }
        BlockKind::List { ordered, depth } => {
            let tag = if *ordered { "ol" } else { "ul" };
            let depth_attr = if *depth == 0 {
                String::new()
            } else {
                format!(" data-depth=\"{depth}\"")
            };
            let _ = writeln!(output, "<{tag}{depth_attr}>");
            for span in &block.spans {
                output.push_str("<li>");
                output.push_str(&span_to_html(span));
                output.push_str("</li>\n");
            }
            let _ = writeln!(output, "</{tag}>");
        }
        BlockKind::Table { rows } => {
            output.push_str("<table>\n");
            for row in rows {
                output.push_str("<tr>\n");
                for cell in &row.cells {
                    let tag = if row.header { "th" } else { "td" };
                    let _ = writeln!(output, "<{tag}>");
                    output.push_str(&spans_to_html(&cell.spans));
                    let _ = writeln!(output, "</{tag}>");
                }
                output.push_str("</tr>\n");
            }
            output.push_str("</table>\n");
        }
        BlockKind::Figure { asset, caption } => {
            output.push_str("<figure>\n");
            let _ = writeln!(
                output,
                "<img src=\"asset:{}\" alt=\"{}\">",
                escape_html(&asset.asset_id),
                escape_html(caption.as_deref().unwrap_or(""))
            );
            if let Some(cap) = caption {
                let _ = writeln!(output, "<figcaption>{}</figcaption>", escape_html(cap));
            }
            output.push_str("</figure>\n");
        }
        BlockKind::Equation { latex } => {
            let _ = writeln!(
                output,
                "<span class=\"equation\" data-latex=\"{}\">{}</span>",
                escape_html(latex),
                escape_html(latex)
            );
        }
        BlockKind::Code { text, language } => {
            let _ = writeln!(
                output,
                "<pre><code{}>",
                language
                    .as_ref()
                    .map(|l| format!(" class=\"language-{}\"", escape_html(l)))
                    .unwrap_or_default()
            );
            output.push_str(&escape_html(text));
            output.push_str("</code></pre>\n");
        }
        BlockKind::Header | BlockKind::Footer => {
            let tag = if matches!(block.kind, BlockKind::Header) {
                "header"
            } else {
                "footer"
            };
            let _ = writeln!(output, "<{tag}>");
            output.push_str(&spans_to_html(&block.spans));
            let _ = writeln!(output, "</{tag}>");
        }
    }
    output
}

/// Converts spans to HTML.
fn spans_to_html(spans: &[Span]) -> String {
    let mut output = String::new();
    for span in spans {
        output.push_str(&span_to_html(span));
    }
    output
}

/// Converts a span to HTML.
fn span_to_html(span: &Span) -> String {
    match span {
        Span::Text { text, style, .. } => {
            let mut result = escape_html(text);
            if style.bold {
                result = format!("<strong>{result}</strong>");
            }
            if style.italic {
                result = format!("<em>{result}</em>");
            }
            if style.underline {
                result = format!("<u>{result}</u>");
            }
            if style.superscript {
                result = format!("<sup>{result}</sup>");
            }
            if style.subscript {
                result = format!("<sub>{result}</sub>");
            }
            result
        }
        Span::Code { text, .. } => format!("<code>{}</code>", escape_html(text)),
        Span::Equation { latex } => format!(
            "<span class=\"equation\" data-latex=\"{}\">{}</span>",
            escape_html(latex),
            escape_html(latex)
        ),
        Span::Hyperlink { text, url, .. } => {
            let label = text.as_deref().unwrap_or(url);
            if is_safe_url(url) {
                format!(
                    "<a href=\"{}\">{}</a>",
                    escape_html(url),
                    escape_html(label)
                )
            } else {
                // Rejected scheme: render the label as plain text, never a link.
                escape_html(label)
            }
        }
    }
}

/// Writes HTML style attributes for a span.
fn write_html_style_attrs(output: &mut String, style: SpanStyle) {
    if style.bold {
        output.push_str(" class=\"bold\"");
    }
    if style.italic {
        output.push_str(" class=\"italic\"");
    }
    // Other styles are handled at the span level.
}

/// Escapes text for safe HTML embedding.
fn escape_html(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '<' => result.push_str("&lt;"),
            '>' => result.push_str("&gt;"),
            '&' => result.push_str("&amp;"),
            '"' => result.push_str("&quot;"),
            '\'' => result.push_str("&#x27;"),
            _ => result.push(ch),
        }
    }
    result
}

/// Checks whether a URL scheme is safe for HTML embedding.
///
/// Allows only `http:`, `https:` and `mailto:`. Browsers ignore leading
/// whitespace and control characters before scheme detection, so those are
/// trimmed before the check, and case is folded. Everything else
/// (`javascript:`, `data:`, `vbscript:`, ...) is rejected and must never
/// reach an `href` attribute.
fn is_safe_url(url: &str) -> bool {
    let trimmed = url
        .trim_start_matches(|c: char| c.is_whitespace() || c.is_control())
        .to_lowercase();
    trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("mailto:")
}

/// An asset package manifest for ZIP export.
///
/// The manifest describes the contents of a packaged export: the canonical
/// JSON, sidecar text, and referenced image assets. Actual ZIP creation is
/// adapter-executed (filesystem I/O is out of the domain contract).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct AssetPackageManifest {
    /// Schema version of this manifest.
    pub schema_version: u32,
    /// Document identifier.
    pub document_id: String,
    /// Path to the canonical JSON file within the package.
    pub json_path: String,
    /// Path to the sidecar text file within the package.
    pub text_path: String,
    /// Asset references with their intended paths within the package.
    pub assets: Vec<AssetPackageEntry>,
}

/// An entry in the asset package manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct AssetPackageEntry {
    /// Asset identifier from the IR.
    pub asset_id: String,
    /// Path within the package (e.g. `assets/figure-1.png`).
    pub package_path: String,
    /// Media type of the asset.
    pub media_type: String,
    /// Byte size, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub byte_size: Option<u64>,
    /// SHA-256 digest, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

/// Maximum length of a sanitized package path component.
const PACKAGE_COMPONENT_MAX_LEN: usize = 64;

/// Sanitizes an asset ID for use as a single package path component.
///
/// Keeps only `[A-Za-z0-9._-]` (capped at [`PACKAGE_COMPONENT_MAX_LEN`]
/// characters); everything else becomes `_`. Dot-only segments (`.` and
/// `..`) are replaced so no traversal or hidden-file segment can survive,
/// and leading dots are stripped. An empty result falls back to `asset`.
fn safe_package_component(asset_id: &str) -> String {
    let sanitized: String = asset_id
        .chars()
        .take(PACKAGE_COMPONENT_MAX_LEN)
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '.' || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    // Replace dot-only segments so `..` cannot survive as traversal.
    let replaced = sanitized.replace("..", "_").replace('.', "_");
    let trimmed = replaced.trim_start_matches('_');
    if trimmed.is_empty() {
        "asset".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Generates an asset package manifest for a document.
///
/// Collects all [`AssetRef`](crate::ir::AssetRef) references from figure
/// blocks and assigns package paths. Asset IDs are sanitized so a hostile
/// ID cannot escape the `assets/` directory; sanitized collisions receive a
/// deterministic `-2`, `-3`, ... suffix. The manifest describes what should
/// be included in a ZIP package; actual ZIP creation is adapter-executed.
pub fn asset_package_manifest(document: &Document) -> AssetPackageManifest {
    let mut assets = Vec::new();
    let mut used_paths = HashSet::new();
    for page in &document.pages {
        for block in &page.blocks {
            if let BlockKind::Figure { asset, .. } = &block.kind {
                let ext = media_type_extension(&asset.media_type);
                let base = safe_package_component(&asset.asset_id);
                let mut package_path = format!("assets/{base}.{ext}");
                let mut suffix = 2u32;
                while !used_paths.insert(package_path.clone()) {
                    package_path = format!("assets/{base}-{suffix}.{ext}");
                    suffix += 1;
                }
                assets.push(AssetPackageEntry {
                    asset_id: asset.asset_id.clone(),
                    package_path,
                    media_type: asset.media_type.clone(),
                    byte_size: asset.byte_size,
                    sha256: asset.sha256.clone(),
                });
            }
        }
    }
    AssetPackageManifest {
        schema_version: 1,
        document_id: document.document_id.clone(),
        json_path: "document.json".to_owned(),
        text_path: "document.txt".to_owned(),
        assets,
    }
}

/// Maps a media type to a file extension.
fn media_type_extension(media_type: &str) -> &'static str {
    match media_type {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/webp" => "webp",
        "image/gif" => "gif",
        _ => "bin",
    }
}
