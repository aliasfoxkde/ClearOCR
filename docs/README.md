# ClearOCR Documentation Map

This is the documentation navigation layer. The root [README](../README.md) is the public project overview; this file explains where detailed material lives and which document is authoritative.

## Active navigation

| Area | Purpose | Start here |
|---|---|---|
| Planning | Scope, phases, milestones, release strategy | [planning/README.md](planning/README.md) |
| Tasks | Atomic, dependency-ordered implementation specifications | [tasks/README.md](tasks/README.md) |
| Knowledge | Researched facts, references, model/runtime and evaluation notes | [knowledge/README.md](knowledge/README.md) |
| Architecture | System boundaries and data flow | [ARCHITECTURE.md](ARCHITECTURE.md) |
| Decisions | Accepted/rejected trade-offs and ADRs | [decisions/README.md](decisions/README.md) |
| Audits | Dated evidence-based technical/repository audits | [audits/README.md](audits/README.md) |
| Standards | Engineering, API, testing, security and docs standards | [standards/README.md](standards/README.md) |
| History | Durable dated records and superseded plans | [history/README.md](history/README.md) |
| Sessions | Temporary execution context and handoffs | [session/README.md](session/README.md) |

## Root-level quick references

- [TASKS.md](../TASKS.md) — all phases, atomic task IDs, priority, complexity, dependency and task-file mapping.
- [ROADMAP.md](../ROADMAP.md) — milestones, sequencing and exit gates.
- [HISTORY.md](../HISTORY.md) — chronological event index.
- [AGENTS.md](../AGENTS.md) — repository operating instructions.
- [CONTRIBUTE.md](../CONTRIBUTE.md) — human contribution guide.
- [THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md) — top-level third-party register.

## Source-of-truth rules

- Product scope and non-goals: [planning/PRODUCT_SCOPE.md](planning/PRODUCT_SCOPE.md).
- Phase order and exit criteria: [planning/PHASES.md](planning/PHASES.md).
- Task status and quick lookup: root [TASKS.md](../TASKS.md); atomic detail: individual files in [tasks/](tasks/).
- Current architecture: [ARCHITECTURE.md](ARCHITECTURE.md); individual trade-offs: [decisions/](decisions/).
- Verified technical facts: [knowledge/](knowledge/), with source and review date.
- Current execution state: dated handoff in [session/](session/), reconciled with GitHub.
- Historical facts: [history/](history/). Historical plans are not active requirements unless explicitly re-adopted.

## Documentation lifecycle

Every active document must have a clear purpose, owner/maintainer role, status, and links to its source of truth. Date time-sensitive research. When superseded, mark it as superseded and link the replacement; move it to history only when doing so does not break useful inbound links. Avoid duplicate roadmaps and duplicate task ledgers.
