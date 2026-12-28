# P0 — Foundation Tasks

Status: IN PROGRESS (documentation baseline only). All implementation tasks remain TODO until validated.

## FND-001 — Confirm product scope
- Priority: P0 · Complexity: S · Dependencies: none
- Files: `docs/planning/PRODUCT_SCOPE.md`, `docs/planning/PHASES.md`
- Steps: verify product statement; enumerate supported input domain; document non-goals; distinguish app from optional model service.
- Acceptance: scope and non-goals approved; no hosted OCR or general handwriting claims.

## FND-002 — License boundaries
- Priority: P0 · Complexity: M · Dependencies: FND-001
- Files: `LICENSE`, `docs/THIRD_PARTY_LICENSES.md`, `docs/THIRD_PARTY_AND_MODEL_LICENSES.md`
- Steps: apply MIT to authored code; inventory dependency/model/data/font licenses; inspect exact OCRia component terms; establish model separation and notice rules.
- Tests/evidence: machine-generated dependency inventory once manifests exist; manual license review.
- Acceptance: every distributed artifact has a known license and provenance; unknown-license assets are blocked.

## FND-003 — Documentation taxonomy
- Priority: P1 · Complexity: S · Dependencies: none
- Files: `docs/README.md`, root indexes, `docs/*/README.md`
- Steps: define directory purpose; identify authoritative files; create cross-links; add stale-document lifecycle rules.
- Acceptance: no duplicate active roadmap/task ledgers; root README stays overview-only.

## FND-004 — Community health and GitHub templates
- Priority: P1 · Complexity: M · Dependencies: FND-001
- Files: `.github/**`, `.github/CONTRIBUTE.md`, `.github/CODE_OF_CONDUCT.md`
- Steps: add bug/feature/performance/docs issue forms; PR template; security policy; contribution and conduct docs; validate YAML and links.
- Acceptance: templates collect reproduction, environment, expected/actual behavior, tests and privacy-safe diagnostics; security reports are not directed to public issues.
