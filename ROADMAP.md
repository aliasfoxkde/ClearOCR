# ClearOCR Roadmap

Roadmap milestones are evidence-gated. Detailed work is in [TASKS.md](TASKS.md); phase exit criteria are in [docs/planning/PHASES.md](docs/planning/PHASES.md).

| Milestone | Phase | Outcome | Gate |
|---|---:|---|---|
| M0 | 0 | Scope, licences, governance and docs | Merged |
| M1 | 1 | Runnable Rust workspace and app foundation | Linux/Windows CI, tests, lint, docs and WASM pass |
| M2 | 2 | Safe image ingestion and deterministic preprocessing | Decode/resource limits and malformed-input tests |
| M3 | 3 | Constrained classical OCR | Corpus meets CER/WER and false-acceptance targets |
| M4 | 4 | Confidence and selective fallback | Calibration, abstention and fallback measured |
| M5 | 5 | Optional license-cleared neural OCR | Exact licences, hashes, runtime compatibility and parity |
| M6 | 6 | CLI, local HTTP API and MCP | Shared contract and adapter tests |
| M7 | 7 | Browser/WASM OCR application | Worker, review, privacy, offline and mobile/browser matrix |
| M8 | 8 | Windows/Linux application release | Clean-install QA, SBOM, notices, provenance and assets |
| P11 | Productization | Complete OCR workflow, PWA, responsive UX and desktop packages | P11 acceptance criteria and release gates |

## Current status

- M0 governance/docs is merged.
- M1 Rust workspace/adapters are merged; confirm green Linux/Windows/WASM runs on current main before closing it.
- Static marketing/docs are under site/. Configure GitHub Pages to use Actions before claiming deployment.
- site/app in the P11 design branch is an interactive front-end preview only. OCR is not connected and this is not a production PWA.
- Deterministic recognizer remains experimental 5×7 glyph templates for clean high-contrast uppercase Latin/digits.
- No neural model is integrated. PP-OCRv6 Small is an evaluation candidate. OCRia-nano derivatives are excluded without separate written licensing.
- P11 is the active productization plan. P9 image understanding and P10 PaddleOCR feasibility are separate tracks.

## Constraints

No general OCR claims without representative corpus evidence. Scores are not probabilities until calibrated. Models remain optional, explicitly acquired, checksum-verified and separately licensed. Browser/native share one contract. Primary processing stays local. macOS is deferred. A phase closes only with reproducible evidence.
