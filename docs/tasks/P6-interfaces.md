# P6 — CLI, HTTP API, and MCP

## API-001 — Stable core invocation
- Priority: P1 · Complexity: M · Dependencies: WS-002, ROUTE-001
- Define one OCR request/result contract and cancellation/limits. Keep adapters free of recognition logic.
- Acceptance: shared conformance tests exercise same core behavior.

## API-002 — CLI
- Priority: P1 · Complexity: M · Dependencies: API-001
- Implement single image, batch, stdin/stdout, output format, model selection and deterministic-only flags; stable exit codes; no accidental output contamination.
- Acceptance: integration tests cover paths, stdin, batch failures and JSON output.

## API-003 — Local HTTP
- Priority: P2 · Complexity: L · Dependencies: API-001
- Optional opt-in listener bound to loopback by default; request size/time limits; explicit CORS policy; no remote bind without explicit config and security docs.
- Acceptance: auth/origin tests, malformed request tests and safe shutdown.

## API-004 — MCP
- Priority: P2 · Complexity: M · Dependencies: API-001
- Define minimal tools for OCR image input/reference and health/capabilities; respect MCP transport conventions; avoid exposing arbitrary filesystem access.
- Acceptance: schema tests, stdio protocol tests and privacy review.
