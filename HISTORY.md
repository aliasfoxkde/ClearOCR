# ClearOCR History

This is the chronological index of durable project changes. Detailed records live in [docs/history/](docs/history/); active execution context belongs in [docs/session/](docs/session/).

| Date | Event | Record |
|---|---|---|
| 2026-12-21 | Initial requirements and technical direction consolidated: deterministic OCR first, optional model fallback, Rust core and multiple thin interfaces. | [Project origin](docs/history/2026-12-21-project-origin.md) |
| 2026-12-22 | Documentation, governance, planning taxonomy, roadmap and task specifications merged through PR #1. | [Foundation](docs/history/2026-12-22-foundation.md) |
| 2026-12-22 | Experimental implementation PR #2 was closed without merging after owner clarified the repository remains Greenfield planning. | [Current handoff](docs/session/CURRENT-HANDOFF.md) |
| 2026-12-22 | Reducer/effect application-state architecture accepted as a design direction; implementation tasks added but remain TODO. | [ADR-0004](docs/decisions/ADR-0004-reducer-based-application-state.md) |

## Recordkeeping rules

Append entries; do not rewrite history to make old plans appear current. Distinguish proposed, accepted, implemented, tested, merged and released states. Preserve superseded documents with pointers to replacements.
