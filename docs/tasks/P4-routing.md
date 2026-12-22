# P4 — Confidence and Selective Fallback

## ROUTE-001 — Region result contract
- Priority: P0 · Complexity: M · Dependencies: OCR-005
- Define region coordinates, recognized text, candidates, feature scores, status, abstention reason, confidence metadata and provenance.
- Acceptance: schema distinguishes score from calibrated probability.

## ROUTE-002 — Calibration and false acceptance
- Priority: P0 · Complexity: L · Dependencies: ROUTE-001, OCR-001
- Evaluate score distributions on held-out corpus; choose thresholds using explicit cost of false acceptance vs fallback; report precision/recall and coverage-risk curves.
- Acceptance: threshold selected without test-set tuning; false-fast-path-acceptance and abstention rates published.

## ROUTE-003 — Deterministic-first region router
- Priority: P1 · Complexity: M · Dependencies: ROUTE-002, MOD-003
- Route accepted regions directly; send only uncertain/unsupported regions to fallback; preserve region ordering and geometry; allow model-disabled mode.
- Acceptance: router tests cover success, timeout, missing weights, runtime error, partial model output and no-fallback configuration.
