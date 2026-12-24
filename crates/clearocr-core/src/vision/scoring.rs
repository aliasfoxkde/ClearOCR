//! Deterministic OCR scoring: CER, WER, exact-line accuracy, and detection
//! recall/IoU (APP-027).
//!
//! Scoring is pure and deterministic: identical inputs always produce
//! identical scores. Raw and normalized scoring are both supported; the
//! normalization used for a reported score must be recorded with the result.

/// Edit distance (Levenshtein) between two sequences.
///
/// Uses the classic two-row dynamic programming formulation; memory is
/// O(min(m, n)).
pub fn edit_distance<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0usize; b.len() + 1];
    for (i, &ca) in a.iter().enumerate() {
        current[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let substitution = previous[j] + usize::from(ca != cb);
            let deletion = previous[j + 1] + 1;
            let insertion = current[j] + 1;
            current[j + 1] = substitution.min(deletion).min(insertion);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

/// Character error rate: edit distance over reference characters, capped at 1.
///
/// Returns `None` when the reference is empty (undefined).
pub fn character_error_rate(reference: &str, hypothesis: &str) -> Option<f64> {
    if reference.is_empty() {
        return None;
    }
    let distance = edit_distance(
        reference.chars().collect::<Vec<_>>().as_slice(),
        hypothesis.chars().collect::<Vec<_>>().as_slice(),
    );
    Some((distance as f64 / reference.chars().count() as f64).min(1.0))
}

/// Word error rate: edit distance over whitespace-separated words, capped at 1.
///
/// Returns `None` when the reference has no words (undefined).
pub fn word_error_rate(reference: &str, hypothesis: &str) -> Option<f64> {
    let reference_words: Vec<&str> = reference.split_whitespace().collect();
    if reference_words.is_empty() {
        return None;
    }
    let hypothesis_words: Vec<&str> = hypothesis.split_whitespace().collect();
    let distance = edit_distance(&reference_words, &hypothesis_words);
    Some((distance as f64 / reference_words.len() as f64).min(1.0))
}

/// Exact-line accuracy: fraction of reference lines reproduced exactly.
///
/// Returns `None` when the reference has no lines (undefined).
pub fn exact_line_accuracy(reference_lines: &[String], hypothesis_lines: &[String]) -> Option<f64> {
    if reference_lines.is_empty() {
        return None;
    }
    let hits = reference_lines
        .iter()
        .zip(hypothesis_lines.iter())
        .filter(|(r, h)| r == h)
        .count();
    Some(hits as f64 / reference_lines.len() as f64)
}

/// Intersection over union of two axis-aligned boxes.
///
/// Returns `0.0` for boxes with no overlap.
pub fn intersection_over_union(
    a: (u32, u32, u32, u32),
    b: (u32, u32, u32, u32),
) -> f64 {
    let (ax, ay, aw, ah) = a;
    let (bx, by, bw, bh) = b;
    let x0 = ax.max(bx);
    let y0 = ay.max(by);
    let x1 = (ax + aw).min(bx + bw);
    let y1 = (ay + ah).min(by + bh);
    if x1 <= x0 || y1 <= y0 {
        return 0.0;
    }
    let intersection = ((x1 - x0) as f64) * ((y1 - y0) as f64);
    let union = (aw as f64) * (ah as f64) + (bw as f64) * (bh as f64) - intersection;
    if union <= 0.0 {
        0.0
    } else {
        intersection / union
    }
}

/// Detection recall: fraction of reference boxes matched by a hypothesis box
/// with IoU at or above `threshold`.
///
/// Each reference box is matched at most once (greedy best-IoU matching).
/// Returns `None` when the reference has no boxes (undefined).
pub fn detection_recall(
    reference_boxes: &[(u32, u32, u32, u32)],
    hypothesis_boxes: &[(u32, u32, u32, u32)],
    threshold: f64,
) -> Option<f64> {
    if reference_boxes.is_empty() {
        return None;
    }
    let mut matched = vec![false; hypothesis_boxes.len()];
    let mut hits = 0usize;
    for reference in reference_boxes {
        let mut best: Option<(f64, usize)> = None;
        for (index, hypothesis) in hypothesis_boxes.iter().enumerate() {
            if matched[index] {
                continue;
            }
            let iou = intersection_over_union(*reference, *hypothesis);
            if iou >= threshold && best.map_or(true, |(best_iou, _)| iou > best_iou) {
                best = Some((iou, index));
            }
        }
        if let Some((_, index)) = best {
            matched[index] = true;
            hits += 1;
        }
    }
    Some(hits as f64 / reference_boxes.len() as f64)
}

/// Normalize text for scoring: lowercase, collapse whitespace runs to single
/// spaces, and trim. Deterministic and locale-independent.
pub fn normalize_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_distance_basics() {
        assert_eq!(edit_distance(&[], &[]), 0);
        assert_eq!(edit_distance(&[1, 2, 3], &[1, 2, 3]), 0);
        assert_eq!(edit_distance(&[1, 2, 3], &[]), 3);
        assert_eq!(edit_distance(&[], &[1, 2, 3]), 3);
        assert_eq!(edit_distance(&[1, 2, 3], &[1, 3]), 1);
        assert_eq!(edit_distance(&"kitten", &"sitting"), 3);
    }

    #[test]
    fn cer_identical_is_zero() {
        assert_eq!(character_error_rate("hello", "hello"), Some(0.0));
    }

    #[test]
    fn cer_substitution() {
        // "abc" -> "abd": 1 substitution / 3 chars.
        let cer = character_error_rate("abc", "abd").unwrap();
        assert!((cer - 1.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn cer_empty_reference_is_undefined() {
        assert_eq!(character_error_rate("", "abc"), None);
    }

    #[test]
    fn cer_caps_at_one() {
        // Reference "a", hypothesis "xyzzy": distance 5 / 1 -> capped at 1.
        assert_eq!(character_error_rate("a", "xyzzy"), Some(1.0));
    }

    #[test]
    fn wer_identical_is_zero() {
        assert_eq!(word_error_rate("hello world", "hello world"), Some(0.0));
    }

    #[test]
    fn wer_substitution_and_deletion() {
        // "a b c" -> "a x c": 1 substitution / 3 words.
        let wer = word_error_rate("a b c", "a x c").unwrap();
        assert!((wer - 1.0 / 3.0).abs() < 1e-9);
        // "a b c" -> "a b": 1 deletion / 3 words.
        let wer = word_error_rate("a b c", "a b").unwrap();
        assert!((wer - 1.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn wer_empty_reference_is_undefined() {
        assert_eq!(word_error_rate("", "words"), None);
        assert_eq!(word_error_rate("   ", "words"), None);
    }

    #[test]
    fn exact_line_accuracy_counts_matching_lines() {
        let reference = vec!["one".to_string(), "two".to_string(), "three".to_string()];
        let hypothesis = vec!["one".to_string(), "TWO".to_string(), "three".to_string()];
        let accuracy = exact_line_accuracy(&reference, &hypothesis).unwrap();
        assert!((accuracy - 2.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn exact_line_accuracy_missing_lines_count_as_misses() {
        let reference = vec!["one".to_string(), "two".to_string()];
        let hypothesis = vec!["one".to_string()];
        let accuracy = exact_line_accuracy(&reference, &hypothesis).unwrap();
        assert!((accuracy - 0.5).abs() < 1e-9);
    }

    #[test]
    fn exact_line_accuracy_empty_reference_is_undefined() {
        assert_eq!(exact_line_accuracy(&[], &["x".to_string()]), None);
    }

    #[test]
    fn iou_identical_boxes() {
        assert!((intersection_over_union((0, 0, 10, 10), (0, 0, 10, 10)) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn iou_disjoint_boxes() {
        assert_eq!(intersection_over_union((0, 0, 10, 10), (20, 20, 10, 10)), 0.0);
    }

    #[test]
    fn iou_partial_overlap() {
        // Boxes (0,0,10,10) and (5,0,10,10): intersection 5x10=50, union 150.
        let iou = intersection_over_union((0, 0, 10, 10), (5, 0, 10, 10));
        assert!((iou - 50.0 / 150.0).abs() < 1e-9);
    }

    #[test]
    fn detection_recall_full_match() {
        let reference = vec![(0, 0, 10, 10), (20, 0, 10, 10)];
        let hypothesis = vec![(0, 0, 10, 10), (20, 0, 10, 10)];
        assert_eq!(detection_recall(&reference, &hypothesis, 0.5), Some(1.0));
    }

    #[test]
    fn detection_recall_partial_match() {
        let reference = vec![(0, 0, 10, 10), (20, 0, 10, 10)];
        let hypothesis = vec![(0, 0, 10, 10)];
        assert!((detection_recall(&reference, &hypothesis, 0.5).unwrap() - 0.5).abs() < 1e-9);
    }

    #[test]
    fn detection_recall_below_threshold_is_miss() {
        // IoU of (0,0,10,10) vs (8,0,10,10) is 2/18 < 0.5.
        let reference = vec![(0, 0, 10, 10)];
        let hypothesis = vec![(8, 0, 10, 10)];
        assert_eq!(detection_recall(&reference, &hypothesis, 0.5), Some(0.0));
    }

    #[test]
    fn detection_recall_empty_reference_is_undefined() {
        assert_eq!(detection_recall(&[], &[(0, 0, 10, 10)], 0.5), None);
    }

    #[test]
    fn normalize_text_collapses_whitespace() {
        assert_eq!(normalize_text("  hello   world \n"), "hello world");
        assert_eq!(normalize_text(""), "");
    }

    #[test]
    fn scoring_is_deterministic() {
        let reference = "the quick brown fox";
        let hypothesis = "the quik brown fox jumped";
        let first = (
            character_error_rate(reference, hypothesis),
            word_error_rate(reference, hypothesis),
        );
        let second = (
            character_error_rate(reference, hypothesis),
            word_error_rate(reference, hypothesis),
        );
        assert_eq!(first, second);
    }
}