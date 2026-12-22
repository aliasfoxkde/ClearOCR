# ClearOCR Task Index

This is the concise, repository-wide execution index. Detailed atomic specifications live in `docs/tasks/`; phase goals and exit gates live in `docs/planning/PHASES.md`; current status must be reconciled against GitHub issues and the active branch before work begins.

## Status vocabulary

- `TODO` — not started.
- `READY` — prerequisites met; safe to pick up.
- `IN_PROGRESS` — actively owned by a session/branch.
- `BLOCKED` — waiting on a named dependency or decision.
- `DONE` — implementation and acceptance evidence complete.
- `DEFERRED` — intentionally postponed with rationale.
- `CANCELLED` — superseded or no longer required.

Priority: **P0** release/security/correctness blocker; **P1** required for MVP; **P2** important follow-up; **P3** optional enhancement. Complexity: **S** (hours), **M** (1–2 days), **L** (several days), **XL** (multi-workstream; split before execution). Estimates are relative sizing, not promises.

## Phase index

| Phase | Focus | Task specification | Exit condition |
|---|---|---|---|
| 0 | Product definition, repo governance, licensing | [P0-foundation.md](docs/tasks/P0-foundation.md) | Scope, license boundaries, docs and governance reviewed |
| 1 | Runnable Rust workspace and baseline tooling | [P1-workspace.md](docs/tasks/P1-workspace.md) | Clean build/test/lint baseline on CI |
| 2 | Image ingestion and deterministic preprocessing | [P2-image-pipeline.md](docs/tasks/P2-image-pipeline.md) | Stable normalized image and reproducible preprocessing |
| 3 | Classical segmentation and constrained glyph recognition | [P3-classical-ocr.md](docs/tasks/P3-classical-ocr.md) | Golden corpus meets declared fast-path gates |
| 4 | Confidence, abstention, and selective fallback routing | [P4-routing.md](docs/tasks/P4-routing.md) | False acceptance and fallback rates measured and bounded |
| 5 | Optional OCRia-nano ONNX model integration and quantization | [P5-model-runtime.md](docs/tasks/P5-model-runtime.md) | Optional model path works with provenance and parity evidence |
| 6 | CLI, local HTTP API, and MCP adapters | [P6-interfaces.md](docs/tasks/P6-interfaces.md) | Interfaces share core behavior and pass contract tests |
| 7 | Browser CSR/WASM application | [P7-web.md](docs/tasks/P7-web.md) | Offline-capable browser flow with privacy and performance evidence |
| 8 | Cross-platform packaging, security, and release readiness | [P8-release.md](docs/tasks/P8-release.md) | Release matrix, licenses, SBOM/provenance, docs and QA gates pass |

## Atomic task table

| ID | Task | Priority | Complexity | Dependencies | File |
|---|---|---:|---:|---|---|
| FND-001 | Confirm product scope and non-goals | P0 | S | — | P0 |
| FND-002 | Confirm application and documentation license boundaries | P0 | M | FND-001 | P0 |
| FND-003 | Establish docs taxonomy and ownership rules | P1 | S | — | P0 |
| FND-004 | Add contribution, security, conduct and GitHub templates | P1 | M | FND-001 | P0 |
| WS-001 | Create Cargo workspace and pinned toolchain | P0 | M | FND-001 | P1 |
| WS-002 | Add shared error and configuration types | P1 | M | WS-001 | P1 |
| WS-003 | Add CI formatting, lint, test and build jobs | P1 | M | WS-001 | P1 |
| IMG-001 | Define supported input formats and limits | P1 | S | WS-001 | P2 |
| IMG-002 | Implement safe image decode and dimension limits | P0 | M | IMG-001 | P2 |
| IMG-003 | Implement deterministic grayscale/normalization | P1 | M | IMG-002 | P2 |
| IMG-004 | Add thresholding and skew-estimation experiments | P1 | L | IMG-003 | P2 |
| OCR-001 | Define golden corpus manifest and licensing audit | P0 | M | FND-002 | P3 |
| OCR-002 | Implement connected-component extraction | P1 | L | IMG-003 | P3 |
| OCR-003 | Implement line/word/glyph segmentation baseline | P1 | L | OCR-002 | P3 |
| OCR-004 | Implement feature extraction and template scoring | P1 | L | OCR-003 | P3 |
| OCR-005 | Implement ambiguity rejection and diagnostic output | P0 | M | OCR-004 | P3 |
| OCR-006 | Establish CER/WER and segmentation metrics | P1 | M | OCR-001 | P3 |
| ROUTE-001 | Define per-region result and confidence contract | P0 | M | OCR-005 | P4 |
| ROUTE-002 | Measure confidence calibration and false acceptance | P0 | L | ROUTE-001, OCR-001 | P4 |
| ROUTE-003 | Implement deterministic-first region router | P1 | M | ROUTE-002 | P4 |
| MOD-001 | Inventory OCRia model components, versions and licenses | P0 | M | FND-002 | P5 |
| MOD-002 | Verify ONNX operator/runtime compatibility | P1 | L | MOD-001 | P5 |
| MOD-003 | Implement optional runtime adapter and model manifest | P1 | L | MOD-002 | P5 |
| MOD-004 | Benchmark supplied INT8/UINT8 variants | P1 | M | MOD-003 | P5 |
| MOD-005 | Evaluate INT4 only for supported components | P2 | L | MOD-004 | P5 |
| API-001 | Define stable core request/result API | P1 | M | WS-002, ROUTE-001 | P6 |
| API-002 | Implement CLI batch and single-image commands | P1 | M | API-001 | P6 |
| API-003 | Implement opt-in localhost HTTP API | P2 | L | API-001 | P6 |
| API-004 | Implement MCP tools as thin adapter | P2 | M | API-001 | P6 |
| WEB-001 | Define browser worker and WASM boundary | P1 | M | API-001 | P7 |
| WEB-002 | Build image import/result/export UX | P1 | L | WEB-001 | P7 |
| WEB-003 | Add explicit model download, checksum and storage controls | P1 | M | MOD-003 | P7 |
| REL-001 | Define platform support matrix and CI runners | P1 | M | WS-003 | P8 |
| REL-002 | Add fuzzing, malformed-image and resource-exhaustion tests | P0 | L | IMG-002 | P8 |
| REL-003 | Audit dependencies, licenses, notices and SBOM | P0 | M | FND-002 | P8 |
| REL-004 | Build signed/reproducible release artifacts | P1 | L | REL-001, REL-003 | P8 |
| REL-005 | Complete release QA and publish support matrix | P1 | L | All prior phases | P8 |

## Execution rules

1. Re-read the task file and its linked plan before starting a task.
2. Verify dependencies against current code and branch state; do not trust stale status.
3. Work on a dedicated branch/worktree. Do not commit directly to `main`.
4. Keep tasks atomic. If a task spans unrelated modules or cannot be validated independently, split it and update this index.
5. Every implementation task must state files/components, exact behavior, tests, failure cases, and acceptance criteria.
6. Do not mark `DONE` because code exists. Require tests and reproducible evidence.
7. Update the task ledger, phase plan, session handoff, and history only when their respective facts change.
8. Never fabricate benchmark numbers, platform support, corpus provenance, model licenses, or completed work.
