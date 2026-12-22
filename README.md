# ClearOCR

**Fast, local-first OCR with a deterministic path first and an optional neural fallback.**

ClearOCR is a free, open-source OCR utility designed to process images on the user's device. Its primary path uses classical image processing and constrained glyph recognition. An optional model-backed path handles regions that the deterministic recognizer cannot classify safely.

This README is the entry point, not the complete specification. It is intentionally layered: start here for the project shape, then follow the links for progressively more detailed architecture, decisions, knowledge, and implementation tasks.

## Project at a glance

- **Primary path:** CPU-first image normalization, segmentation, and deterministic recognition.
- **Fallback:** optional, separately distributed OCR model pipeline for uncertain regions.
- **Privacy:** local processing by default; no mandatory upload, account, telemetry, or hosted OCR dependency.
- **Interfaces:** shared Rust core, CLI, optional local HTTP API, MCP adapter, and browser CSR/WASM application.
- **Platforms:** Linux, Windows, macOS; mobile browser support is a validation target, not an assumed guarantee.
- **Scope:** begin with clean printed Latin text in a documented font/domain envelope. Expand only when corpus evidence supports it.

## Start here

| If you need to… | Read |
|---|---|
| Understand the project and its current state | [Project overview](docs/README.md) |
| See the full work breakdown | [TASKS.md](TASKS.md) |
| Understand the planned architecture | [Architecture](docs/ARCHITECTURE.md) |
| See the delivery sequence | [Roadmap](ROADMAP.md) |
| Start contributing | [CONTRIBUTE.md](CONTRIBUTE.md) |
| Understand model, runtime, and licensing constraints | [Knowledge index](docs/knowledge/README.md) |
| See what changed and why | [HISTORY.md](HISTORY.md) |
| Give feedback or report a vulnerability | [GitHub issue templates](.github/ISSUE_TEMPLATE/) · [Security policy](.github/SECURITY.md) |

## Read progressively

The documentation is organized by purpose. Each layer should answer a different question and link deeper rather than duplicate the same content.

1. **Overview — this README:** what ClearOCR is, what it is not, and where to go next.
2. **Navigation — [docs/README.md](docs/README.md):** a map of documentation areas and their ownership.
3. **Direction — [planning/](docs/planning/):** goals, scope, phases, milestones, constraints, and release criteria.
4. **Execution — [tasks/](docs/tasks/) and [TASKS.md](TASKS.md):** atomic work items, priorities, dependencies, acceptance criteria, and status.
5. **Engineering knowledge — [knowledge/](docs/knowledge/):** researched technical facts, comparisons, model/runtime notes, evaluation methods, and licensing.
6. **System design — [architecture](docs/ARCHITECTURE.md) and [decisions/](docs/decisions/):** component boundaries and recorded trade-offs.
7. **Operational history — [history/](docs/history/) and [session/](docs/session/):** dated audits, handoffs, session notes, and superseded plans.

## Current delivery status

The repository is in its foundation/documentation stage. Architecture and delivery plans are being specified before implementation. No OCR engine, application, CLI, API, MCP server, or platform release should be considered implemented until code, tests, and evidence exist.

Track current work in [TASKS.md](TASKS.md), phase gates in [ROADMAP.md](ROADMAP.md), and dated changes in [HISTORY.md](HISTORY.md).

## Core design principles

- **Reject uncertainty rather than invent text.** Confidence is a routing signal, not a calibrated probability unless calibration has been measured.
- **Avoid neural work when deterministic recognition is sufficient.** The fallback must be optional and region-selective where practical.
- **Measure quality and cost together.** Report character/word error, false fast-path acceptance, fallback rate, latency, memory, and artifact size.
- **Keep interfaces thin.** OCR behavior belongs in reusable core libraries; CLI, HTTP, MCP, and browser code are adapters.
- **Keep models optional and traceable.** Weights are not silently bundled; manifests record source, revision, hash, format, and license.
- **Make claims evidence-backed.** Platform support, speed, accuracy, and compatibility require reproducible tests.

## Repository map

```text
.
├── .github/          # Community health, templates, automation and agent guidance
├── docs/             # Detailed project documentation by purpose
│   ├── audits/       # Dated evidence-based repository and technical audits
│   ├── decisions/    # Architecture Decision Records
│   ├── history/      # Durable project history and superseded records
│   ├── knowledge/    # Research, technical references, licensing and evaluation
│   ├── planning/     # Phases, milestones, plans and release strategy
│   ├── session/      # Dated agent/human session notes and handoffs
│   ├── standards/    # Engineering, API, security and documentation standards
│   └── tasks/        # Atomic task specifications grouped by phase
├── crates/           # Rust workspace crates (implementation is staged)
├── web/              # Browser CSR/WASM application
├── models/           # Model manifests and optional external weights
├── tests/            # Golden corpus, fixtures and integration tests
├── benches/          # Reproducible benchmarks
└── scripts/          # Development, validation and release helpers
```

## License

ClearOCR application code is licensed under the [MIT License](LICENSE). Third-party code, datasets, fonts, and model weights retain their own licenses and terms; see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) and [model licensing notes](docs/THIRD_PARTY_AND_MODEL_LICENSES.md).
