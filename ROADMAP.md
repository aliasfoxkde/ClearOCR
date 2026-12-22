# ClearOCR Roadmap

Roadmap milestones are evidence-gated. Detailed work is in [TASKS.md](TASKS.md); phase exit gates live in [docs/planning/PHASES.md](docs/planning/PHASES.md).

| Milestone | Phase | Outcome | Gate |
|---|---:|---|---|
| M0 | 0 | Scope, license boundaries, governance and documentation foundation | Scope and policies reviewed; no unresolved P0 |
| M1 | 1 | Minimal Rust workspace, domain contracts, reducer/effect workflow model | Clean build/tests/lint; transition invariants and property tests pass |
| M2 | 2 | Safe image ingestion and deterministic preprocessing | Stable fixtures; resource limits and malformed-input tests |
| M3 | 3 | Constrained classical OCR | Golden corpus meets declared CER/WER and false-acceptance targets |
| M4 | 4 | Confidence and selective region fallback | Calibration, abstention and fallback rates measured |
| M5 | 5 | Optional OCRia-nano ONNX runtime | Exact component licenses, checksums, compatibility and parity verified |
| M6 | 6 | CLI, local HTTP API and MCP | Shared application behavior and adapter contract tests pass |
| M7 | 7 | Browser CSR/WASM application | Offline flow, privacy and browser/device validation complete |
| M8 | 8 | Packaging and release | Cross-platform QA, SBOM, notices, provenance and release gates pass |

## Ordering and constraints

- M0 governance and corpus/licensing research precede model distribution and public accuracy claims.
- M1 is a minimal vertical slice, not a speculative collection of empty crates. It includes a small application state machine before adapters proliferate.
- Reducers manage job orchestration only; image processing and recognition remain ordinary library functions.
- Effects own I/O, CPU work, model execution and async waits. Reducers remain pure and deterministic.
- M2 must bound decoded dimensions, memory and processing time.
- M3 is constrained-domain recognition; expansion requires evidence.
- M4 treats false acceptance as a first-class metric.
- M5 remains optional; test existing ONNX assets before considering conversion or custom runtimes.
- M6 and M7 reuse the same application workflow rather than reimplementing OCR.
- Mobile targets are validated independently; desktop browser support does not imply mobile support.

## Current status

The documentation foundation (PR #1) and reducer/effect architecture plan (PR #3) are merged into `main`. The experimental implementation PR #2 was closed without merging. ClearOCR remains a Greenfield planning project: implementation tasks are not complete and no OCR or interface capability is approved as implemented. The next authorized engineering milestone is Phase 1 on a fresh branch from `main`.
