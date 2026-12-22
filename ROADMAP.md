# ClearOCR Roadmap

Roadmap milestones are evidence-gated. Detailed work is in [TASKS.md](TASKS.md); phase exit criteria are in [docs/planning/PHASES.md](docs/planning/PHASES.md).

| Milestone | Phase | Outcome | Gate |
|---|---:|---|---|
| M0 | 0 | Scope, license boundaries, governance and documentation foundation | Merged |
| M1 | 1 | Runnable Rust workspace and application foundation | CI build, tests, lint, docs, and WASM compile pass |
| M2 | 2 | Safe image ingestion and deterministic preprocessing | Decode resource limits and malformed-input tests |
| M3 | 3 | Constrained classical OCR | Golden corpus meets declared CER/WER and false-acceptance targets |
| M4 | 4 | Confidence and selective region fallback | Calibration, abstention, and fallback rates measured |
| M5 | 5 | Optional neural OCR runtime (PP-OCRv6 Small recommended) | Component licenses, checksums, compatibility, and parity verified |
| M6 | 6 | CLI, local HTTP API and MCP | Shared application contract and adapter tests pass |
| M7 | 7 | Browser CSR/WASM application | Offline flow, privacy, and browser/device matrix verified |
| M8 | 8 | Packaging and release | Cross-platform QA, SBOM, notices, provenance, and release gates pass |

## Current status

- **M0 is complete.**
- **M1 implementation source is merged to main** in PR #5. The workspace now contains the shared application service, reducer baseline, CLI/HTTP/MCP/WASM adapters, initial tests, and generated API documentation. The post-merge Rust CI matrix is still running; M1 does not close until formatting, Clippy, tests, docs, and WASM checks pass on main.
- **Public website source is merged** under `site/`, with a Pages deployment workflow. GitHub Pages is not enabled in repository settings yet; select GitHub Actions as the Pages source before the first deployment.
- **User-facing wiki source is merged** under `wiki/`. The separate GitHub Wiki repository is not yet initialized/accessible, so these pages are currently maintained in the main repository rather than published in the Wiki tab.
- The OCR algorithm remains a narrow synthetic baseline, not a validated OCR product. M2–M8 remain incomplete. Mobile support, ONNX execution, model distribution, robust document processing, and release artifacts are not claimed.

## Proposed post-MVP extensions (not release gates)

| Track | Outcome | Entry criteria |
|---|---|---|
| P9 — Image understanding | Deterministic image diagnostics, optional image/document classification, multi-label tagging and user annotations; later layout and region analysis | OCR MVP remains independently shippable; taxonomy, licensed corpus, capability contract and runtime feasibility are validated |

P9 is an optional extension, not a new dependency for M0–M8. Its detailed design and atomic execution tasks are in [IMAGE_UNDERSTANDING.md](docs/planning/IMAGE_UNDERSTANDING.md) and [P9 task specification](docs/tasks/P9-image-understanding.md).
## Optional research tracks (not MVP/release gates)

| Track | Outcome | Gate |
|---|---|---|
| P10 — PaddleOCR ecosystem | Establish whether PP-OCRv6, PaddleOCR.js and selected document-analysis components are a good fit for native CPU and browser use | Verified artifacts/licenses, representative corpus, native/browser proof-of-concepts and comparative benchmark |

P10 does not make PaddleOCR a dependency and does not delay M0–M8. See [ecosystem research](docs/knowledge/PADDLEOCR_ECOSYSTEM.md), [atomic tasks](docs/tasks/P10-paddleocr-integration-spike.md), and [agent handoff](docs/session/PADDLEOCR-IMPLEMENTATION-HANDOFF.md).

## Constraints

- Do not claim general OCR without corpus evidence.
- Confidence is a routing score until calibrated.
- Models remain optional, explicitly acquired, checksummed, and separately licensed.
- Browser and native adapters call the same application service.
- A phase closes only with reproducible evidence linked from task receipts or release records.
