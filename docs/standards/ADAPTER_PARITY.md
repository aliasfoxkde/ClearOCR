# Adapter parity and runtime differences

**Status:** standard; enforced by tests
**Scope:** CLI, HTTP, MCP, WASM/Web adapters over the shared `clearocr-app` service

## Shared contract

All adapters call the same shared application service (`clearocr-app`) for
recognition and workflow execution. The canonical recognition contract is the
versioned `OcrDocument` JSON (schema v2) produced by
`clearocr_core::OcrDocument` serialization.

Byte-locked fixtures live in the repository:

- `fixtures/parity/input.png` — deterministic synthetic image (48×24, a
  5×7 glyph pattern the classical engine reads as `A`).
- `fixtures/parity/expected_document.json` — the canonical compact
  `OcrDocument` JSON for that input at `min_score = 0.66`.
- `fixtures/profiles/*.json` — versioned `clearocr.workflow` v1 profiles
  (valid and invalid) with expected validation outcomes.

Parity tests:

- `crates/clearocr-wasm/tests/parity.rs` — byte-locks the WASM native path
  (`recognize_image_json`) against the canonical document and locks exact
  deterministic error messages.
- `crates/clearocr-cli/tests/parity.rs` — structurally locks the CLI
  (`clearocr <image> --json`) against the same canonical document,
  normalizing the adapter-specific `document_id`.
- `crates/clearocr-app/tests/profile_contract.rs` — locks profile parsing
  and exact validation messages through the shared service.

Both recognition tests passing demonstrates shared recognition semantics:
the same input bytes and options produce the same document through the WASM
and native CLI paths.

## Runtime-specific differences

These differences are intentional and documented; they are not parity
violations:

| Area | WASM/Web | Native CLI |
|---|---|---|
| `document_id` | `"wasm-document"` | `"cli-document"` (derived from file stem in workflow runs) |
| JSON formatting | compact (`serde_json::to_string`) | pretty (`--json` flag) |
| Error surface | `Result<String, String>` with exact messages | exit code 2 + `clearocr:`-prefixed stderr |
| Normalize/export steps | executed in TypeScript (`workflow-runner.ts`) | executed in Rust |
| PDF input | PDF.js adapter (browser) | PDFium adapter (native, optional) |
| Neural engine | not available in WASM build | available behind the `inference` feature |

## Error mapping

Deterministic error mapping is demonstrated by the parity tests: the same
invalid input always produces the same typed error. The WASM adapter locks
exact messages (`image decoding failed: …`, `min_score must be finite and
between 0 and 1`); the CLI adapter locks the typed exit code (2) and the
`clearocr:`-prefixed message.

## WASM build dependency audit

The WASM build must not pull native-only dependencies. The CI wasm job
(`wasm32v1-none` target build) is the enforcement point; `clearocr-model`
(ONNX Runtime) is optional and excluded from the WASM build.
