//! Selective router for APP-026: routes uncertain regions to a fallback engine.
//!
//! The router operates on the shared contract document after primary
//! recognition. For each text line, it determines whether the line is
//! uncertain (any glyph not accepted, or minimum glyph score below
//! threshold). Uncertain lines are routed to the fallback engine if
//! configured; otherwise they abstain.
//!
//! Design constraints:
//! - Deterministic: same input always produces the same routing decisions.
//! - No silent acceptance: uncertain regions are never silently accepted.
//! - Provenance: routing decisions record which engines were attempted.
//! - No score averaging: scores from different engines are never mixed.

use clearocr_core::{
    AcceptanceState, EngineAttempt, OcrDocument, OcrOptions, RouteReason, RoutingDecision, TextLine,
};
use image::DynamicImage;

use crate::engine::{EngineRegistry, EngineRequest};

/// Configuration for the selective router.
#[derive(Debug, Clone)]
pub struct RouterConfig {
    /// Minimum glyph score for a line to be considered accepted.
    /// Lines with any glyph below this threshold are uncertain.
    pub accept_threshold: f32,
    /// Engine ID of the fallback engine to use for uncertain regions.
    /// `None` means no fallback is configured; uncertain lines abstain.
    pub fallback_engine: Option<String>,
}

impl Default for RouterConfig {
    fn default() -> Self {
        Self {
            accept_threshold: 0.66,
            fallback_engine: None,
        }
    }
}

/// Summary of routing decisions across a document.
#[derive(Debug, Clone, Default)]
pub struct RoutingSummary {
    /// Total lines processed.
    pub total_lines: usize,
    /// Lines accepted by the primary engine (no routing needed).
    pub accepted: usize,
    /// Lines that were uncertain and routed to fallback.
    pub uncertain_routed: usize,
    /// Lines where fallback succeeded (produced accepted text).
    pub fallback_succeeded: usize,
    /// Lines where fallback was unavailable.
    pub fallback_unavailable: usize,
    /// Lines where fallback failed or produced no accepted text.
    pub fallback_failed: usize,
    /// Lines that abstained (uncertain, no fallback configured).
    pub abstained: usize,
    /// Lines with no fallback configured.
    pub no_fallback_configured: usize,
}

/// The selective router.
pub struct SelectiveRouter;

impl SelectiveRouter {
    /// Route uncertain lines in the document to the fallback engine.
    ///
    /// Mutates the document in place: when fallback succeeds for a line,
    /// the line's text and glyphs are replaced with the fallback's output.
    /// Attaches routing decisions to each page.
    ///
    /// Returns a summary of routing decisions.
    pub fn route(
        document: &mut OcrDocument,
        image: &DynamicImage,
        registry: &EngineRegistry,
        config: &RouterConfig,
    ) -> RoutingSummary {
        let mut summary = RoutingSummary::default();

        // Determine whether the configured fallback engine is registered.
        let fallback_registered = config
            .fallback_engine
            .as_ref()
            .is_some_and(|engine_id| registry.get(engine_id).is_some());

        // Run fallback engine once on the whole image if configured.
        let fallback_doc = config.fallback_engine.as_ref().and_then(|engine_id| {
            let options = OcrOptions::default();
            let request = EngineRequest {
                image,
                options: &options,
                document_id: &document.document_id,
            };
            registry
                .get(engine_id)
                .and_then(|provider| provider.recognize(request).ok())
        });

        for page in &mut document.pages {
            let mut decisions = Vec::new();

            for line in &mut page.lines {
                summary.total_lines += 1;

                let decision =
                    Self::route_line(line, fallback_doc.as_ref(), fallback_registered, config);

                match decision.reason {
                    RouteReason::Accepted => summary.accepted += 1,
                    RouteReason::UncertainRouted => summary.uncertain_routed += 1,
                    RouteReason::FallbackSucceeded => summary.fallback_succeeded += 1,
                    RouteReason::FallbackUnavailable => summary.fallback_unavailable += 1,
                    RouteReason::FallbackFailed => summary.fallback_failed += 1,
                    RouteReason::Abstained => summary.abstained += 1,
                    RouteReason::NoFallbackConfigured => summary.no_fallback_configured += 1,
                }

                decisions.push(decision);
            }

            page.routing = Some(decisions);
        }

        summary
    }

    /// Route a single line.
    ///
    /// `fallback_registered` indicates whether the configured fallback engine
    /// is present in the registry. When `fallback_doc` is `None` but a fallback
    /// engine was configured, the reason distinguishes "engine not registered"
    /// (`FallbackUnavailable`) from "engine ran but failed" (`FallbackFailed`).
    fn route_line(
        line: &mut TextLine,
        fallback_doc: Option<&OcrDocument>,
        fallback_registered: bool,
        config: &RouterConfig,
    ) -> RoutingDecision {
        // Determine if the line is uncertain.
        let is_uncertain = Self::line_is_uncertain(line, config.accept_threshold);

        if !is_uncertain {
            return RoutingDecision {
                line_id: line.id.clone(),
                attempts: vec![EngineAttempt {
                    engine_id: "primary".to_owned(),
                    score: Some(Self::line_min_score(line)),
                    accepted: true,
                    reason: None,
                }],
                final_state: AcceptanceState::Accepted,
                reason: RouteReason::Accepted,
            };
        }

        // Line is uncertain. Try fallback if configured.
        let Some(fallback) = fallback_doc else {
            return RoutingDecision {
                line_id: line.id.clone(),
                attempts: vec![EngineAttempt {
                    engine_id: "primary".to_owned(),
                    score: Some(Self::line_min_score(line)),
                    accepted: false,
                    reason: Some("line uncertain".to_owned()),
                }],
                final_state: AcceptanceState::Uncertain,
                reason: if config.fallback_engine.is_none() {
                    RouteReason::NoFallbackConfigured
                } else if !fallback_registered {
                    RouteReason::FallbackUnavailable
                } else {
                    RouteReason::FallbackFailed
                },
            };
        };

        // Find matching fallback line by vertical overlap.
        let Some(matching_line) = Self::find_matching_line(line, fallback) else {
            return RoutingDecision {
                line_id: line.id.clone(),
                attempts: vec![EngineAttempt {
                    engine_id: "primary".to_owned(),
                    score: Some(Self::line_min_score(line)),
                    accepted: false,
                    reason: Some("line uncertain".to_owned()),
                }],
                final_state: AcceptanceState::Uncertain,
                reason: RouteReason::FallbackFailed,
            };
        };

        // Check if fallback line is accepted.
        let fallback_accepted = Self::line_is_accepted(matching_line, config.accept_threshold);

        if !fallback_accepted {
            return RoutingDecision {
                line_id: line.id.clone(),
                attempts: vec![
                    EngineAttempt {
                        engine_id: "primary".to_owned(),
                        score: Some(Self::line_min_score(line)),
                        accepted: false,
                        reason: Some("line uncertain".to_owned()),
                    },
                    EngineAttempt {
                        engine_id: "fallback".to_owned(),
                        score: Some(Self::line_min_score(matching_line)),
                        accepted: false,
                        reason: Some("fallback line not accepted".to_owned()),
                    },
                ],
                final_state: AcceptanceState::Uncertain,
                reason: RouteReason::FallbackFailed,
            };
        }

        // Fallback succeeded: replace line text and glyphs.
        let fallback_text = matching_line.text.clone();
        let fallback_glyphs = matching_line.glyphs.clone();

        line.text = fallback_text;
        line.glyphs = fallback_glyphs;

        RoutingDecision {
            line_id: line.id.clone(),
            attempts: vec![
                EngineAttempt {
                    engine_id: "primary".to_owned(),
                    score: Some(Self::line_min_score(line)),
                    accepted: false,
                    reason: Some("line uncertain".to_owned()),
                },
                EngineAttempt {
                    engine_id: "fallback".to_owned(),
                    score: Some(Self::line_min_score(matching_line)),
                    accepted: true,
                    reason: None,
                },
            ],
            final_state: AcceptanceState::Accepted,
            reason: RouteReason::FallbackSucceeded,
        }
    }

    /// Determine if a line is uncertain.
    fn line_is_uncertain(line: &TextLine, threshold: f32) -> bool {
        if line.glyphs.is_empty() {
            return true; // Empty line is uncertain.
        }

        // Any glyph not accepted, or minimum score below threshold.
        line.glyphs
            .iter()
            .any(|g| g.acceptance != AcceptanceState::Accepted || g.score < threshold)
    }

    /// Determine if a line is accepted (all glyphs accepted, min score >= threshold).
    fn line_is_accepted(line: &TextLine, threshold: f32) -> bool {
        !line.glyphs.is_empty()
            && line
                .glyphs
                .iter()
                .all(|g| g.acceptance == AcceptanceState::Accepted && g.score >= threshold)
    }

    /// Get the minimum glyph score for a line.
    fn line_min_score(line: &TextLine) -> f32 {
        line.glyphs.iter().map(|g| g.score).fold(f32::MAX, f32::min)
    }

    /// Find the fallback line that best matches the primary line by vertical overlap.
    fn find_matching_line<'a>(
        primary: &TextLine,
        fallback: &'a OcrDocument,
    ) -> Option<&'a TextLine> {
        let primary_page = fallback.pages.first()?;

        // Get the primary line's vertical bounds.
        let primary_y_min = primary
            .glyphs
            .iter()
            .map(|g| g.bounds.y)
            .min()
            .unwrap_or(u32::MAX);
        let primary_y_max = primary
            .glyphs
            .iter()
            .map(|g| g.bounds.y + g.bounds.height)
            .max()
            .unwrap_or(u32::MIN);

        if primary_y_min >= primary_y_max {
            return None; // No valid bounds.
        }

        // Find the fallback line with maximum vertical overlap.
        let mut best_match: Option<(&TextLine, f32)> = None;

        for line in &primary_page.lines {
            if line.glyphs.is_empty() {
                continue;
            }

            let y_min = line
                .glyphs
                .iter()
                .map(|g| g.bounds.y)
                .min()
                .unwrap_or(u32::MAX);
            let y_max = line
                .glyphs
                .iter()
                .map(|g| g.bounds.y + g.bounds.height)
                .max()
                .unwrap_or(u32::MIN);

            if y_min >= y_max {
                continue; // No valid bounds.
            }

            // Compute vertical overlap (intersection / union).
            let intersection_start = primary_y_min.max(y_min);
            let intersection_end = primary_y_max.min(y_max);
            if intersection_start >= intersection_end {
                continue; // No overlap.
            }

            let intersection_len = (intersection_end - intersection_start) as f32;
            let union_len =
                (primary_y_max - primary_y_min) as f32 + (y_max - y_min) as f32 - intersection_len;
            let overlap = intersection_len / union_len;

            if overlap > 0.0 && best_match.is_none_or(|(_, best)| overlap > best) {
                best_match = Some((line, overlap));
            }
        }

        best_match.map(|(line, _)| line)
    }
}
