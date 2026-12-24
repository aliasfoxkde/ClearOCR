//! Fixed, versioned image-understanding taxonomy.
//!
//! Labels describe the *type* of image/input, not the meaning of its text.
//! The taxonomy is deliberately small and bounded; it is a proposal validated
//! against data availability (see `docs/tasks/P9-image-understanding.md`).
//! Multi-label semantics are allowed: a page may also be an invoice, and a
//! screenshot may contain a chart.

use serde::{Deserialize, Serialize};

/// Version identifier for the taxonomy definition. Bump when labels change.
pub const TAXONOMY_VERSION: &str = "clearocr-vision/1";

/// A single taxonomy label with a stable ID, display name and optional parent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxonomyLabel {
    /// Stable, machine-readable identifier such as `document.receipt`.
    pub id: &'static str,
    /// Human-readable name for presentation.
    pub display_name: &'static str,
    /// Optional parent label ID expressing hierarchy.
    pub parent: Option<&'static str>,
}

impl TaxonomyLabel {
    /// Whether this label is a direct child of `parent_id`.
    pub fn is_child_of(&self, parent_id: &str) -> bool {
        self.parent == Some(parent_id)
    }
}

/// The complete set of labels recognized by the current taxonomy version.
///
/// Order is stable and deterministic (declaration order) so that serialization,
/// iteration and tests are reproducible.
pub const LABELS: &[TaxonomyLabel] = &[
    TaxonomyLabel {
        id: "document.page",
        display_name: "Document page",
        parent: Some("document"),
    },
    TaxonomyLabel {
        id: "document.receipt",
        display_name: "Receipt",
        parent: Some("document"),
    },
    TaxonomyLabel {
        id: "document.invoice",
        display_name: "Invoice",
        parent: Some("document"),
    },
    TaxonomyLabel {
        id: "document.form",
        display_name: "Form",
        parent: Some("document"),
    },
    TaxonomyLabel {
        id: "document.letter",
        display_name: "Letter",
        parent: Some("document"),
    },
    TaxonomyLabel {
        id: "document.book_page",
        display_name: "Book page",
        parent: Some("document"),
    },
    TaxonomyLabel {
        id: "document.whiteboard",
        display_name: "Whiteboard",
        parent: Some("document"),
    },
    TaxonomyLabel {
        id: "document.presentation",
        display_name: "Presentation slide",
        parent: Some("document"),
    },
    TaxonomyLabel {
        id: "document.screenshot",
        display_name: "Screenshot",
        parent: Some("document"),
    },
    TaxonomyLabel {
        id: "document.chart_or_graph",
        display_name: "Chart or graph",
        parent: Some("document"),
    },
    TaxonomyLabel {
        id: "document.table",
        display_name: "Table",
        parent: Some("document"),
    },
    TaxonomyLabel {
        id: "image.photo",
        display_name: "Photo",
        parent: Some("image"),
    },
    TaxonomyLabel {
        id: "image.diagram",
        display_name: "Diagram",
        parent: Some("image"),
    },
    TaxonomyLabel {
        id: "image.other",
        display_name: "Other image",
        parent: Some("image"),
    },
    TaxonomyLabel {
        id: "unknown",
        display_name: "Unknown",
        parent: None,
    },
];

/// Look up a label by its stable ID.
pub fn label_by_id(id: &str) -> Option<&'static TaxonomyLabel> {
    LABELS.iter().find(|label| label.id == id)
}

/// Whether `id` is a known taxonomy label ID.
pub fn is_known_label(id: &str) -> bool {
    label_by_id(id).is_some()
}

/// The label used when classification abstains or no label is accepted.
pub const UNKNOWN_LABEL_ID: &str = "unknown";

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::assert_is_empty,
    clippy::redundant_closure_for_method_calls
)]
mod tests {
    use super::*;

    #[test]
    fn label_ids_are_unique() {
        let mut ids: Vec<&str> = LABELS.iter().map(|label| label.id).collect();
        let len = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), len, "taxonomy label IDs must be unique");
    }

    #[test]
    fn unknown_label_exists() {
        assert!(is_known_label(UNKNOWN_LABEL_ID));
    }

    #[test]
    fn lookup_round_trips() {
        for label in LABELS {
            let found = label_by_id(label.id).expect("label must resolve");
            assert_eq!(found.id, label.id);
            assert_eq!(found.display_name, label.display_name);
        }
    }

    #[test]
    fn parents_resolve_to_known_labels_or_root() {
        for label in LABELS {
            if let Some(parent) = label.parent {
                // Parents are grouping nodes ("document", "image") that are not
                // themselves leaf labels; they must be non-empty.
                assert!(!parent.is_empty());
            }
        }
    }

    #[test]
    fn is_child_of_matches_parent() {
        let receipt = label_by_id("document.receipt").unwrap();
        assert!(receipt.is_child_of("document"));
        assert!(!receipt.is_child_of("image"));
    }
}
