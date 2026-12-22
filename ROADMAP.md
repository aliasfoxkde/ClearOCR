# ClearOCR Roadmap

Roadmap milestones are evidence-gated. Detailed work is in [TASKS.md](TASKS.md); phase exit criteria are in [docs/planning/PHASES.md](docs/planning/PHASES.md).

| Milestone | Phase | Outcome | Gate |
|---|---:|---|---|
| M0 | 0 | Scope, license boundaries, governance and documentation foundation | Merged |
| M1 | 1 | Runnable Rust workspace and application foundation | CI build, tests, lint, docs, and WASM compile pass |
| M2 | 2 | Safe image ingestion and deterministic preprocessing | Decode resource limits and malformed-input tests |
| M3 | 3 | Constrained classical OCR | Golden corpus meets declared CER/WER and false-acceptance targets |
| M4 | 4 | Confidence and selective region fallback | Calibration, abstention, and fallback rates measured |
| M5 | 5 | Optional OCRia-nano ONNX runtime | Component licenses, checksums, compatibility, and parity verified |
| M6 | 6 | CLI, local HTTP API and MCP | Shared application contract and adapter tests pass |
| M7 | 7 | Browser CSR/WASM application | Offline flow, privacy, and browser/device matrix verified |
| M8 | 8 | Packaging and release | Cross-platform QA, SBOM, notices, provenance, and release gates pass |

## Current status

M0 is merged. M1 has an active implementation branch based on the recovered experimental work. It now includes a shared application service, reducer baseline, CLI/HTTP/MCP/WASM adapters, adapter test scaffolding, and generated API documentation source. These changes are not yet merged and have not been validated by a local Cargo build in this session.

The OCR algorithm remains a narrow synthetic baseline, not a validated OCR product. M2–M8 remain incomplete. Mobile support, ONNX execution, model distribution, robust document processing, and release artifacts are not claimed.

## Constraints

- Do not claim general OCR without corpus evidence.
- Confidence is a routing score until calibrated.
- Models remain optional, explicitly acquired, checksummed, and separately licensed.
- Browser and native adapters call the same application service.
- A phase closes only with reproducible evidence linked from task receipts or release records.
