#![allow(clippy::unwrap_used)]
//! Export projection tests for the v3 structured IR.
//!
//! These tests verify that projections from the canonical IR to consumer
//! formats (text, Markdown, HTML, JSON) are correct, deterministic, and
//! escape text safely.

use clearocr_core::contract::{AcceptanceState, BoundingBox, PageSource, Provenance};
use clearocr_core::export::{asset_package_manifest, to_html, to_json, to_markdown, to_text};
use clearocr_core::ir::{
    AssetRef, Block, BlockKind, Document, DocumentMetadata, Page, Span, SpanStyle,
    IR_SCHEMA_VERSION,
};

fn sample_document() -> Document {
    Document {
        schema_version: IR_SCHEMA_VERSION,
        document_id: "test-doc".to_owned(),
        metadata: DocumentMetadata::default(),
        source: None,
        pages: vec![Page {
            id: "page-1".to_owned(),
            index: 0,
            width: 640,
            height: 480,
            source: PageSource::raster(640, 480),
            reading_order: vec!["block-1".to_owned(), "block-2".to_owned()],
            blocks: vec![
                Block {
                    block_id: "block-1".to_owned(),
                    kind: BlockKind::Text {
                        style: SpanStyle::default(),
                    },
                    bounds: Some(BoundingBox {
                        x: 10,
                        y: 20,
                        width: 100,
                        height: 15,
                    }),
                    source_bounds: None,
                    origin: clearocr_core::ir::ContentOrigin::Ocr,
                    confidence: None,
                    acceptance: None,
                    raw_text: Some("Hello, world!".to_owned()),
                    edited_text: None,
                    spans: vec![Span::Text {
                        text: "Hello, world!".to_owned(),
                        style: SpanStyle::default(),
                        confidence: Some(0.95),
                        acceptance: Some(AcceptanceState::Accepted),
                        bounds: None,
                        abstention_reason: None,
                    }],
                },
                Block {
                    block_id: "block-2".to_owned(),
                    kind: BlockKind::Heading { level: 2 },
                    bounds: None,
                    source_bounds: None,
                    origin: clearocr_core::ir::ContentOrigin::Ocr,
                    confidence: None,
                    acceptance: None,
                    raw_text: Some("Section Title".to_owned()),
                    edited_text: None,
                    spans: vec![Span::Text {
                        text: "Section Title".to_owned(),
                        style: SpanStyle::default(),
                        confidence: None,
                        acceptance: None,
                        bounds: None,
                        abstention_reason: None,
                    }],
                },
            ],
            diagnostics: None,
            routing: None,
        }],
        provenance: Provenance::default(),
        warnings: vec![],
    }
}

#[test]
fn text_projection_concatenates_blocks() {
    let doc = sample_document();
    let text = to_text(&doc);
    assert!(text.contains("Hello, world!"));
    assert!(text.contains("Section Title"));
}

#[test]
fn markdown_projection_uses_heading_syntax() {
    let doc = sample_document();
    let markdown = to_markdown(&doc);
    assert!(markdown.contains("## Section Title"));
    assert!(markdown.contains("Hello, world!"));
}

#[test]
fn html_projection_escapes_text() {
    let mut doc = sample_document();
    // Inject HTML-special characters.
    doc.pages[0].blocks[0].spans[0] = Span::Text {
        text: "<script>alert('xss')</script>".to_owned(),
        style: SpanStyle::default(),
        confidence: None,
        acceptance: None,
        bounds: None,
        abstention_reason: None,
    };
    let html = to_html(&doc);
    assert!(html.contains("&lt;script&gt;"));
    assert!(!html.contains("<script>"));
}

#[test]
fn html_projection_includes_page_structure() {
    let doc = sample_document();
    let html = to_html(&doc);
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("<section data-page=\"page-1\""));
    assert!(html.contains("<h2"));
}

#[test]
fn json_projection_is_lossless() {
    let doc = sample_document();
    let json = to_json(&doc).unwrap();
    // Re-parse and compare.
    let decoded: Document = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, doc);
}

#[test]
fn json_projection_is_deterministic() {
    let doc = sample_document();
    let json1 = to_json(&doc).unwrap();
    let json2 = to_json(&doc).unwrap();
    assert_eq!(json1, json2);
}

#[test]
fn markdown_table_projection() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::Table {
        rows: vec![
            clearocr_core::ir::TableRow {
                cells: vec![
                    clearocr_core::ir::TableCell {
                        row: 0,
                        column: 0,
                        row_span: 1,
                        col_span: 1,
                        spans: vec![Span::Text {
                            text: "Header 1".to_owned(),
                            style: SpanStyle::default(),
                            confidence: None,
                            acceptance: None,
                            bounds: None,
                            abstention_reason: None,
                        }],
                        bounds: None,
                        origin: clearocr_core::ir::ContentOrigin::Ocr,
                    },
                    clearocr_core::ir::TableCell {
                        row: 0,
                        column: 1,
                        row_span: 1,
                        col_span: 1,
                        spans: vec![Span::Text {
                            text: "Header 2".to_owned(),
                            style: SpanStyle::default(),
                            confidence: None,
                            acceptance: None,
                            bounds: None,
                            abstention_reason: None,
                        }],
                        bounds: None,
                        origin: clearocr_core::ir::ContentOrigin::Ocr,
                    },
                ],
                header: true,
            },
            clearocr_core::ir::TableRow {
                cells: vec![
                    clearocr_core::ir::TableCell {
                        row: 1,
                        column: 0,
                        row_span: 1,
                        col_span: 1,
                        spans: vec![Span::Text {
                            text: "Cell 1".to_owned(),
                            style: SpanStyle::default(),
                            confidence: None,
                            acceptance: None,
                            bounds: None,
                            abstention_reason: None,
                        }],
                        bounds: None,
                        origin: clearocr_core::ir::ContentOrigin::Ocr,
                    },
                    clearocr_core::ir::TableCell {
                        row: 1,
                        column: 1,
                        row_span: 1,
                        col_span: 1,
                        spans: vec![Span::Text {
                            text: "Cell 2".to_owned(),
                            style: SpanStyle::default(),
                            confidence: None,
                            acceptance: None,
                            bounds: None,
                            abstention_reason: None,
                        }],
                        bounds: None,
                        origin: clearocr_core::ir::ContentOrigin::Ocr,
                    },
                ],
                header: false,
            },
        ],
    };
    let markdown = to_markdown(&doc);
    assert!(markdown.contains("Header 1 | Header 2"));
    assert!(markdown.contains("--- | ---"));
    assert!(markdown.contains("Cell 1 | Cell 2"));
}

#[test]
fn markdown_code_block_projection() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::Code {
        text: "fn main() {}".to_owned(),
        language: Some("rust".to_owned()),
    };
    let markdown = to_markdown(&doc);
    assert!(markdown.contains("```rust"));
    assert!(markdown.contains("fn main() {}"));
    assert!(markdown.contains("```"));
}

#[test]
fn markdown_equation_projection() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::Equation {
        latex: "E = mc^2".to_owned(),
    };
    let markdown = to_markdown(&doc);
    assert!(markdown.contains("$$"));
    assert!(markdown.contains("E = mc^2"));
}

#[test]
fn html_hyperlink_sanitizes_url() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].spans[0] = Span::Hyperlink {
        url: "javascript:alert('xss')".to_owned(),
        text: Some("Click me".to_owned()),
    };
    let html = to_html(&doc);
    // A javascript: URL must never reach an href attribute.
    assert!(!html.contains("href=\"javascript:"));
    assert!(!html.contains("<a href"));
    // The label is rendered as plain text instead.
    assert!(html.contains("Click me"));
}

#[test]
fn asset_package_manifest_collects_figures() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::Figure {
        asset: AssetRef {
            asset_id: "figure-1".to_owned(),
            media_type: "image/png".to_owned(),
            byte_size: Some(1024),
            sha256: Some("abc123".to_owned()),
        },
        caption: Some("Test figure".to_owned()),
    };
    let manifest = asset_package_manifest(&doc);
    assert_eq!(manifest.document_id, "test-doc");
    assert_eq!(manifest.assets.len(), 1);
    assert_eq!(manifest.assets[0].asset_id, "figure-1");
    assert_eq!(manifest.assets[0].package_path, "assets/figure-1.png");
    assert_eq!(manifest.assets[0].byte_size, Some(1024));
}

#[test]
fn html_figure_includes_caption() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::Figure {
        asset: AssetRef {
            asset_id: "figure-1".to_owned(),
            media_type: "image/png".to_owned(),
            byte_size: None,
            sha256: None,
        },
        caption: Some("Figure caption".to_owned()),
    };
    let html = to_html(&doc);
    assert!(html.contains("<figure>"));
    assert!(html.contains("<figcaption>Figure caption</figcaption>"));
    assert!(html.contains("src=\"asset:figure-1\""));
}

#[test]
fn markdown_list_projection() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::List {
        ordered: false,
        depth: 0,
    };
    doc.pages[0].blocks[0].spans = vec![
        Span::Text {
            text: "Item 1".to_owned(),
            style: SpanStyle::default(),
            confidence: None,
            acceptance: None,
            bounds: None,
            abstention_reason: None,
        },
        Span::Text {
            text: "Item 2".to_owned(),
            style: SpanStyle::default(),
            confidence: None,
            acceptance: None,
            bounds: None,
            abstention_reason: None,
        },
    ];
    let markdown = to_markdown(&doc);
    assert!(markdown.contains("- Item 1"));
    assert!(markdown.contains("- Item 2"));
}

#[test]
fn html_list_uses_correct_tags() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::List {
        ordered: true,
        depth: 0,
    };
    doc.pages[0].blocks[0].spans = vec![Span::Text {
        text: "First".to_owned(),
        style: SpanStyle::default(),
        confidence: None,
        acceptance: None,
        bounds: None,
        abstention_reason: None,
    }];
    let html = to_html(&doc);
    assert!(html.contains("<ol>"));
    assert!(html.contains("<li>First</li>"));
    assert!(html.contains("</ol>"));
}

#[test]
fn span_style_bold_renders_correctly() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].spans[0] = Span::Text {
        text: "Bold text".to_owned(),
        style: SpanStyle {
            bold: true,
            ..Default::default()
        },
        confidence: None,
        acceptance: None,
        bounds: None,
        abstention_reason: None,
    };
    let markdown = to_markdown(&doc);
    assert!(markdown.contains("**Bold text**"));

    let html = to_html(&doc);
    assert!(html.contains("<strong>Bold text</strong>"));
}

#[test]
fn span_style_italic_renders_correctly() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].spans[0] = Span::Text {
        text: "Italic text".to_owned(),
        style: SpanStyle {
            italic: true,
            ..Default::default()
        },
        confidence: None,
        acceptance: None,
        bounds: None,
        abstention_reason: None,
    };
    let markdown = to_markdown(&doc);
    assert!(markdown.contains("*Italic text*"));

    let html = to_html(&doc);
    assert!(html.contains("<em>Italic text</em>"));
}

#[test]
fn html_escapes_all_dangerous_characters() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].spans[0] = Span::Text {
        text: "<script>alert(\"xss\")</script> & 'quotes' \"double\"".to_owned(),
        style: SpanStyle::default(),
        confidence: None,
        acceptance: None,
        bounds: None,
        abstention_reason: None,
    };
    let html = to_html(&doc);
    assert!(html.contains("&lt;script&gt;"));
    assert!(html.contains("&amp;"));
    assert!(html.contains("&#x27;"));
    assert!(html.contains("&quot;"));
    assert!(!html.contains("<script>"));
    assert!(!html.contains("'quotes'"));
}

#[test]
fn html_rejects_dangerous_url_schemes() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].spans[0] = Span::Hyperlink {
        url: "data:text/html,<script>alert(1)</script>".to_owned(),
        text: Some("Click".to_owned()),
    };
    let html = to_html(&doc);
    // A data: URL must never reach an href attribute.
    assert!(!html.contains("href=\"data:"));
    assert!(!html.contains("<a href"));
    // The label is rendered as plain text; any markup in it stays escaped.
    assert!(html.contains("Click"));
}

#[test]
fn markdown_escapes_special_characters_in_code() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::Code {
        text: "if (a < b && c > d) { return; }".to_owned(),
        language: None,
    };
    let markdown = to_markdown(&doc);
    // Code blocks should preserve the text as-is (no escaping needed in fenced blocks).
    assert!(markdown.contains("if (a < b && c > d) { return; }"));
}

#[test]
fn html_code_block_escapes_content() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::Code {
        text: "<div>HTML</div>".to_owned(),
        language: Some("html".to_owned()),
    };
    let html = to_html(&doc);
    assert!(html.contains("&lt;div&gt;HTML&lt;/div&gt;"));
    assert!(!html.contains("<div>"));
}

#[test]
fn html_equation_escapes_latex() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::Equation {
        latex: "a < b & c > d".to_owned(),
    };
    let html = to_html(&doc);
    assert!(html.contains("a &lt; b &amp; c &gt; d"));
}

#[test]
fn json_projection_preserves_all_structural_data() {
    let mut doc = sample_document();
    // Add geometry, provenance, and raw text.
    doc.pages[0].blocks[0].bounds = Some(BoundingBox {
        x: 10,
        y: 20,
        width: 100,
        height: 15,
    });
    doc.pages[0].blocks[0].source_bounds = Some(clearocr_core::contract::SourceRect {
        x: 10.0,
        y: 20.0,
        width: 100.0,
        height: 15.0,
    });
    doc.pages[0].blocks[0].raw_text = Some("Original OCR text".to_owned());
    doc.pages[0].blocks[0].edited_text = Some("Edited text".to_owned());

    let json = to_json(&doc).unwrap();
    let decoded: Document = serde_json::from_str(&json).unwrap();

    // All structural data must be preserved.
    assert_eq!(
        decoded.pages[0].blocks[0].bounds,
        doc.pages[0].blocks[0].bounds
    );
    assert_eq!(
        decoded.pages[0].blocks[0].source_bounds,
        doc.pages[0].blocks[0].source_bounds
    );
    assert_eq!(
        decoded.pages[0].blocks[0].raw_text,
        doc.pages[0].blocks[0].raw_text
    );
    assert_eq!(
        decoded.pages[0].blocks[0].edited_text,
        doc.pages[0].blocks[0].edited_text
    );
}

#[test]
fn json_projection_preserves_provenance() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].origin = clearocr_core::ir::ContentOrigin::EmbeddedText {
        extractor: "pdfjs 6".to_owned(),
    };
    let json = to_json(&doc).unwrap();
    let decoded: Document = serde_json::from_str(&json).unwrap();
    assert_eq!(
        decoded.pages[0].blocks[0].origin,
        clearocr_core::ir::ContentOrigin::EmbeddedText {
            extractor: "pdfjs 6".to_owned()
        }
    );
}

#[test]
fn json_projection_preserves_reading_order() {
    let mut doc = sample_document();
    doc.pages[0].reading_order = vec![
        "block-2".to_owned(),
        "block-1".to_owned(),
        "block-3".to_owned(),
    ];
    let json = to_json(&doc).unwrap();
    let decoded: Document = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded.pages[0].reading_order, doc.pages[0].reading_order);
}

#[test]
fn asset_package_manifest_is_deterministic() {
    let mut doc = sample_document();
    doc.pages[0].blocks[0].kind = BlockKind::Figure {
        asset: AssetRef {
            asset_id: "fig-1".to_owned(),
            media_type: "image/png".to_owned(),
            byte_size: Some(512),
            sha256: None,
        },
        caption: None,
    };
    let manifest1 = asset_package_manifest(&doc);
    let manifest2 = asset_package_manifest(&doc);
    assert_eq!(manifest1, manifest2);
}
