# ClearOCR Documentation Map

This is the detailed navigation layer. The root [README](../README.md) is the public overview; this file identifies where detailed material lives and which document is authoritative.

## Active navigation

| Area | Purpose | Start here |
|---|---|---|
| Planning | Scope, phases, milestones, release strategy | [planning/README.md](planning/README.md) |
| Image understanding | Proposed post-MVP classification, tagging and visual metadata scope | [planning/IMAGE_UNDERSTANDING.md](planning/IMAGE_UNDERSTANDING.md) |
| Tasks | Atomic, dependency-ordered implementation specifications | [tasks/README.md](tasks/README.md) |
| Knowledge | Research, model/runtime notes, evaluation and input constraints | [knowledge/README.md](knowledge/README.md) |
| PaddleOCR research | Upstream OCR models, browser SDK, benchmarks and license review | [knowledge/PADDLEOCR_ECOSYSTEM.md](knowledge/PADDLEOCR_ECOSYSTEM.md) |
| Architecture | System boundaries and data flow | [ARCHITECTURE.md](ARCHITECTURE.md) |
| Decisions | Accepted/rejected trade-offs and ADRs | [decisions/README.md](decisions/README.md) |
| Audits | Dated evidence-based technical/repository audits | [audits/README.md](audits/README.md) |
| Standards | Engineering, API, testing, security and docs standards | [standards/README.md](standards/README.md) |
| History | Durable dated records and superseded plans | [history/README.md](history/README.md) |
| Sessions | Temporary execution context and handoffs | [session/README.md](session/README.md) |
| User guide | Public-facing usage and integration guides | [../wiki/Home.md](../wiki/Home.md) |
| Website | Static landing page and documentation hub | [../site/index.html](../site/index.html) |

## Root quick references

- [TASKS.md](../TASKS.md) — phases, atomic IDs, priority, complexity, dependencies and task-file mapping.
- [ROADMAP.md](../ROADMAP.md) — milestones, sequencing and exit gates.
- [HISTORY.md](../HISTORY.md) — chronological event index.
- [AGENTS.md](../AGENTS.md) — repository operating instructions.
- [CONTRIBUTE.md](../CONTRIBUTE.md) — contributor workflow.
- [THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md) — top-level license register.

## Source-of-truth rules

- Product scope and non-goals: [planning/PRODUCT_SCOPE.md](planning/PRODUCT_SCOPE.md).
- Phase order and exit criteria: [planning/PHASES.md](planning/PHASES.md).
- Task lookup/status: root [TASKS.md](../TASKS.md); atomic detail: [tasks/](tasks/).
- Current architecture: [ARCHITECTURE.md](ARCHITECTURE.md); trade-offs: [decisions/](decisions/).
- Verified technical facts: [knowledge/](knowledge/), with sources and review dates.
- Current execution state: dated [session handoff](session/CURRENT-HANDOFF.md), reconciled with GitHub.
- Historical facts: [history/](history/). Historical plans are not active requirements unless explicitly re-adopted.

## Documentation lifecycle

Every active document must have a clear purpose and source of truth. Date time-sensitive research. When superseded, mark it as superseded and link the replacement; move it to history only when this does not break useful inbound links. Avoid duplicate active roadmaps and task ledgers.
