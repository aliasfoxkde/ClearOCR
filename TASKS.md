# ClearOCR Task Index

This is the repository-wide execution index. Detailed atomic specifications live in `docs/tasks/`; phase goals and exit gates live in `docs/planning/PHASES.md`. All implementation tasks remain TODO until code and acceptance evidence exist.

## Status vocabulary

- `TODO` — not started.
- `READY` — prerequisites met; safe to pick up.
- `IN_PROGRESS` — actively owned by a session/branch.
- `BLOCKED` — waiting on a named dependency or decision.
- `DONE` — implementation and acceptance evidence complete.
- `DEFERRED` — intentionally postponed with rationale.
- `CANCELLED` — superseded or no longer required.

Priority: P0 release/security/correctness blocker; P1 required for MVP; P2 important follow-up; P3 optional. Complexity: S hours; M roughly 1–2 days; L several days; XL multi-workstream and must be split before execution.

## Phase index

| Phase | Focus | Task file | Exit condition |
|---|---|---|---|
| 0 | Product definition, governance, licensing | [P0](docs/tasks/P0-foundation.md) | Scope and policies reviewed |
| 1 | Minimal Rust workspace, contracts, state/effect orchestration | [P1](docs/tasks/P1-workspace.md) | Clean build and deterministic state-transition tests |
| 2 | Image ingestion and preprocessing | [P2](docs/tasks/P2-image-pipeline.md) | Safe, reproducible normalized input |
| 3 | Classical segmentation and OCR | [P3](docs/tasks/P3-classical-ocr.md) | Golden corpus meets declared quality gates |
| 4 | Confidence, abstention and fallback | [P4](docs/tasks/P4-routing.md) | False acceptance and fallback rates measured |
| 5 | Optional ONNX model runtime | [P5](docs/tasks/P5-model-runtime.md) | License, compatibility and parity evidence |
| 6 | CLI, HTTP and MCP adapters | [P6](docs/tasks/P6-interfaces.md) | Shared application behavior and contract tests |
| 7 | Browser CSR/WASM | [P7](docs/tasks/P7-web.md) | Local/offline flow and device validation |
| 8 | Security, packaging and release | [P8](docs/tasks/P8-release.md) | Full release evidence and QA |

## Atomic task index

| ID | Task | Priority | Complexity | Dependencies | Specification |
|---|---|---:|---:|---|---|
| FND-001 | Confirm product scope and non-goals | P0 | S | — | P0 |
| FND-002 | Confirm code/model/dataset license boundaries | P0 | M | FND-001 | P0 |
| FND-003 | Establish docs taxonomy and ownership | P1 | S | — | P0 |
| FND-004 | Establish contribution/security/governance files | P1 | M | FND-001 | P0 |
| WS-001 | Create minimal Cargo workspace | P0 | M | FND-001 | P1 |
| WS-002 | Define core/domain contracts | P1 | M | WS-001 | P1 |
| WS-003 | Define application workflow boundary | P1 | M | WS-001, WS-002 | P1 |
| STATE-001 | Specify job states and transition invariants | P1 | M | WS-002, WS-003 | P1 |
| STATE-002 | Define actions, events, effects and typed failures | P1 | M | STATE-001 | P1 |
| STATE-003 | Implement pure reducer and transition tests | P1 | M | STATE-001, STATE-002 | P1 |
| STATE-004 | Add effect runner and cooperative cancellation | P1 | L | STATE-003, IMG-002 | P1 |
| STATE-005 | Add sanitized diagnostics and replayable test traces | P2 | M | STATE-003 | P1 |
| WS-004 | Add CI and local developer gates | P1 | M | WS-001 | P1 |
| IMG-001 | Define input formats and resource limits | P1 | S | WS-001 | P2 |
| IMG-002 | Implement bounded image decoding | P0 | M | IMG-001 | P2 |
| IMG-003 | Implement deterministic grayscale/normalization | P1 | M | IMG-002 | P2 |
| IMG-004 | Evaluate thresholding and skew estimation | P1 | L | IMG-003 | P2 |
| OCR-001 | Define licensed golden corpus | P0 | M | FND-002 | P3 |
| OCR-002 | Implement connected components | P1 | L | IMG-003 | P3 |
| OCR-003 | Implement line/word/glyph segmentation | P1 | L | OCR-002 | P3 |
| OCR-004 | Implement feature extraction/template scoring | P1 | L | OCR-003 | P3 |
| OCR-005 | Implement ambiguity rejection and diagnostics | P0 | M | OCR-004 | P3 |
| OCR-006 | Establish CER/WER and segmentation metrics | P1 | M | OCR-001 | P3 |
| ROUTE-001 | Define per-region result/confidence contract | P0 | M | OCR-005 | P4 |
| ROUTE-002 | Measure calibration and false acceptance | P0 | L | ROUTE-001, OCR-001 | P4 |
| ROUTE-003 | Implement deterministic-first region router | P1 | M | ROUTE-002 | P4 |
| MOD-001 | Inventory OCRia components and licenses | P0 | M | FND-002 | P5 |
| MOD-002 | Verify ONNX runtime/operator compatibility | P1 | L | MOD-001 | P5 |
| MOD-003 | Implement optional runtime adapter and manifest | P1 | L | MOD-002 | P5 |
| MOD-004 | Benchmark supplied INT8/UINT8 variants | P1 | M | MOD-003 | P5 |
| MOD-005 | Evaluate INT4 only where supported | P2 | L | MOD-004 | P5 |
| API-001 | Define stable application request/result contract | P1 | M | WS-002, STATE-003, ROUTE-001 | P6 |
| API-002 | Specify CLI commands and exit codes | P1 | M | API-001 | P6 |
| API-003 | Specify opt-in localhost HTTP API | P2 | L | API-001 | P6 |
| API-004 | Specify MCP tools as thin adapter | P2 | M | API-001 | P6 |
| WEB-001 | Define browser worker/WASM boundary | P1 | M | API-001 | P7 |
| WEB-002 | Specify image import, progress, cancel and result UX | P1 | L | WEB-001 | P7 |
| WEB-003 | Define explicit model download/checksum/storage controls | P1 | M | MOD-003 | P7 |
| REL-001 | Define platform support matrix and CI runners | P1 | M | WS-004 | P8 |
| REL-002 | Add fuzzing and resource-exhaustion tests | P0 | L | IMG-002 | P8 |
| REL-003 | Audit dependencies, licenses, notices and SBOM | P0 | M | FND-002 | P8 |
| REL-004 | Build signed/reproducible release artifacts | P1 | L | REL-001, REL-003 | P8 |
| REL-005 | Complete release QA and publish support matrix | P1 | L | All prior phases | P8 |

## Execution rules

1. Read the relevant task file, phase plan, architecture and ADRs before implementation.
2. Verify dependencies and current repository state; task status may be stale.
3. Use a dedicated branch/worktree; never commit directly to `main`.
4. Keep tasks atomic and split work that cannot be independently tested.
5. Reducers must remain pure; effects own I/O, OCR execution and asynchronous work.
6. Keep large image/model data outside state snapshots.
7. Do not mark work DONE because code exists; require tests and acceptance evidence.
8. Never invent benchmark numbers, corpus provenance, platform support, model permissions or completed work.
