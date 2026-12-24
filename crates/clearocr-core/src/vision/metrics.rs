//! Multi-label classification metrics for the benchmark harness (VIS-004).
//!
//! These metrics evaluate a classifier against a fixed licensed corpus. They are
//! pure functions over label sets so they are deterministic and testable without
//! any model. They do **not** measure semantic accuracy of the deterministic
//! path; that path produces attribute tags, not semantic labels.

use std::collections::BTreeSet;

/// One evaluation sample: ground-truth labels and predicted labels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sample {
    /// Ground-truth taxonomy label IDs.
    pub true_labels: BTreeSet<String>,
    /// Predicted taxonomy label IDs (after thresholding/abstention).
    pub predicted_labels: BTreeSet<String>,
}

/// Per-class confusion counts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClassCounts {
    /// True positives: class correctly predicted.
    pub true_positive: usize,
    /// False positives: class predicted but not in ground truth.
    pub false_positive: usize,
    /// False negatives: class in ground truth but not predicted.
    pub false_negative: usize,
}

impl ClassCounts {
    /// Precision = TP / (TP + FP). `None` when the class was never predicted.
    pub fn precision(&self) -> Option<f64> {
        let denom = self.true_positive + self.false_positive;
        if denom == 0 {
            None
        } else {
            Some(self.true_positive as f64 / denom as f64)
        }
    }

    /// Recall = TP / (TP + FN). `None` when the class was never in ground truth.
    pub fn recall(&self) -> Option<f64> {
        let denom = self.true_positive + self.false_negative;
        if denom == 0 {
            None
        } else {
            Some(self.true_positive as f64 / denom as f64)
        }
    }

    /// F1 = harmonic mean of precision and recall. `None` if undefined.
    pub fn f1(&self) -> Option<f64> {
        match (self.precision(), self.recall()) {
            (Some(p), Some(r)) if p + r > 0.0 => Some(2.0 * p * r / (p + r)),
            _ => None,
        }
    }
}

/// Aggregate multi-label metrics over a sample set.
#[derive(Debug, Clone, PartialEq)]
pub struct Metrics {
    /// Per-class counts keyed by label ID.
    pub per_class: Vec<(String, ClassCounts)>,
    /// Macro-F1: unweighted mean of per-class F1 over classes that were
    /// evaluated (appeared in ground truth or predictions).
    pub macro_f1: Option<f64>,
    /// Micro-F1: global TP/(TP+FP) and TP/(TP+FN) pooled across classes.
    pub micro_f1: Option<f64>,
    /// Number of samples where the prediction was empty (abstention).
    pub abstentions: usize,
    /// Total samples.
    pub total: usize,
}

/// Compute multi-label metrics over `samples`.
///
/// Classes are those appearing in any ground-truth or predicted set. Per-class
/// precision/recall/F1 are `None` when the denominator is zero.
pub fn evaluate(samples: &[Sample]) -> Metrics {
    let mut labels: BTreeSet<String> = BTreeSet::new();
    for sample in samples {
        labels.extend(sample.true_labels.iter().cloned());
        labels.extend(sample.predicted_labels.iter().cloned());
    }

    let mut per_class = Vec::new();
    let mut agg_tp = 0usize;
    let mut agg_fp = 0usize;
    let mut agg_fn = 0usize;

    for label in &labels {
        let mut class_tp = 0;
        let mut class_fp = 0;
        let mut class_fn = 0;
        for sample in samples {
            let in_true = sample.true_labels.contains(label);
            let in_pred = sample.predicted_labels.contains(label);
            match (in_true, in_pred) {
                (true, true) => class_tp += 1,
                (false, true) => class_fp += 1,
                (true, false) => class_fn += 1,
                (false, false) => {}
            }
        }
        agg_tp += class_tp;
        agg_fp += class_fp;
        agg_fn += class_fn;
        per_class.push((
            label.clone(),
            ClassCounts {
                true_positive: class_tp,
                false_positive: class_fp,
                false_negative: class_fn,
            },
        ));
    }

    let f1s: Vec<f64> = per_class.iter().filter_map(|(_, c)| c.f1()).collect();
    let macro_f1 = if f1s.is_empty() {
        None
    } else {
        Some(f1s.iter().sum::<f64>() / f1s.len() as f64)
    };

    let micro_precision = if agg_tp + agg_fp == 0 {
        None
    } else {
        Some(agg_tp as f64 / (agg_tp + agg_fp) as f64)
    };
    let micro_recall = if agg_tp + agg_fn == 0 {
        None
    } else {
        Some(agg_tp as f64 / (agg_tp + agg_fn) as f64)
    };
    let micro_f1 = match (micro_precision, micro_recall) {
        (Some(p), Some(r)) if p + r > 0.0 => Some(2.0 * p * r / (p + r)),
        _ => None,
    };

    let abstentions = samples
        .iter()
        .filter(|s| s.predicted_labels.is_empty())
        .count();

    Metrics {
        per_class,
        macro_f1,
        micro_f1,
        abstentions,
        total: samples.len(),
    }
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

    fn set(items: &[&str]) -> BTreeSet<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn perfect_prediction_gives_unit_f1() {
        let samples = vec![
            Sample {
                true_labels: set(&["document.receipt"]),
                predicted_labels: set(&["document.receipt"]),
            },
            Sample {
                true_labels: set(&["document.invoice", "document.table"]),
                predicted_labels: set(&["document.invoice", "document.table"]),
            },
        ];
        let metrics = evaluate(&samples);
        assert_eq!(metrics.macro_f1, Some(1.0));
        assert_eq!(metrics.micro_f1, Some(1.0));
        assert_eq!(metrics.abstentions, 0);
    }

    #[test]
    fn abstention_is_counted() {
        let samples = vec![
            Sample {
                true_labels: set(&["document.receipt"]),
                predicted_labels: set(&[]),
            },
            Sample {
                true_labels: set(&["document.receipt"]),
                predicted_labels: set(&["document.receipt"]),
            },
        ];
        let metrics = evaluate(&samples);
        assert_eq!(metrics.abstentions, 1);
        assert_eq!(metrics.total, 2);
    }

    #[test]
    fn false_positive_lowers_precision() {
        let samples = vec![Sample {
            true_labels: set(&["document.receipt"]),
            predicted_labels: set(&["document.receipt", "document.invoice"]),
        }];
        let metrics = evaluate(&samples);
        let receipt = metrics
            .per_class
            .iter()
            .find(|(id, _)| id == "document.receipt")
            .unwrap()
            .1;
        assert_eq!(receipt.precision(), Some(1.0));
        let invoice = metrics
            .per_class
            .iter()
            .find(|(id, _)| id == "document.invoice")
            .unwrap()
            .1;
        assert_eq!(invoice.precision(), Some(0.0));
        assert_eq!(invoice.recall(), None);
    }

    #[test]
    fn empty_sample_set_is_safe() {
        let metrics = evaluate(&[]);
        assert_eq!(metrics.macro_f1, None);
        assert_eq!(metrics.micro_f1, None);
        assert_eq!(metrics.total, 0);
    }

    #[test]
    fn metrics_are_deterministic() {
        let samples = vec![
            Sample {
                true_labels: set(&["document.receipt"]),
                predicted_labels: set(&["document.receipt"]),
            },
            Sample {
                true_labels: set(&["image.photo"]),
                predicted_labels: set(&["image.photo"]),
            },
        ];
        assert_eq!(evaluate(&samples), evaluate(&samples));
    }
}
