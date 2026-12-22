# ClearOCR Roadmap

Roadmap milestones are evidence-gated. Detailed work is in [TASKS.md](TASKS.md); phase exit criteria are in [docs/planning/PHASES.md](docs/planning/PHASES.md).

| Milestone | Phase | Outcome | Gate |
|---|---:|---|---|
| M0 | 0 | Scope, license boundaries, governance and documentation foundation | Scope and policies reviewed; no unresolved P0 |
| M1 | 1 | Minimal runnable Rust workspace | Clean build, tests, lint and docs on CI |
| M2 | 2 | Safe image ingestion and deterministic preprocessing | Stable fixtures; resource limits and malformed-input tests |
| M3 | 3 | Constrained classical OCR | Golden corpus meets declared CER/WER and false-acceptance targets |
| M4 | 4 | Confidence and selective region fallback | Calibration, abstention and fallback rates measured |
| M5 | 5 | Optional OCRia-nano ONNX runtime | Exact component licenses, checksums, compatibility and parity verified |
| M6 | 6 | CLI, local HTTP API and MCP | Shared core contract and adapter tests pass |
| M7 | 7 | Browser CSR/WASM application | Offline flow, privacy and browser/device matrix verified |
| M8 | 8 | Packaging and release | Cross-platform QA, SBOM, notices, provenance and release gates pass |

## Ordering and constraints

- M0 and corpus/licensing research precede model distribution and public accuracy claims.
- M1 should be a minimal vertical slice, not a large speculative crate architecture.
- M2 must bound decoded dimensions, memory and processing time.
- M3 is constrained-domain recognition; expansion requires evidence.
- M4 treats false acceptance as a first-class metric.
- M5 remains optional; test existing ONNX assets before considering conversion or custom runtimes.
- M6 and M7 reuse core behavior rather than reimplementing OCR.
- Mobile targets are validated independently; desktop browser support does not imply mobile support.

## Current status

Documentation and planning are being established on `docs/project-foundation` (PR #1). Implementation milestones M1–M8 are not complete. See the [current handoff](docs/session/CURRENT-HANDOFF.md) for the latest branch/PR state.
