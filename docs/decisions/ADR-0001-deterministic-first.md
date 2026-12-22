# ADR-0001: Deterministic-First OCR

- Status: Accepted
- Date: 2026-12-21

## Context
The project prioritizes fast CPU-first OCR without neural inference for cases within a constrained domain. General OCR is difficult; false confident output is worse than explicit uncertainty.

## Decision
Use deterministic preprocessing, segmentation and constrained glyph recognition first. Accept text only when evidence meets measured thresholds. Abstain or route uncertain regions to optional model fallback.

## Alternatives
- Neural OCR for every input: rejected as default due to unnecessary inference for easy cases.
- Pure classical OCR for all inputs: rejected as a universal promise across arbitrary fonts/scripts/layouts.
- VAE-based simplification: not deterministic and not required for baseline OCR.

## Consequences
Fast-path scope must be narrow and corpus-backed. Confidence requires calibration. Hybrid routing must be measured separately from raw recognizer accuracy.
