# ClearOCR History

This is the short, chronological index of durable project changes. Detailed dated records belong in [docs/history/](docs/history/); active work handoffs belong in [docs/session/](docs/session/). Do not turn this file into a session transcript.

## Project timeline

| Date | Event | Record |
|---|---|---|
| 2026-12-21 | Initial project requirements and technical direction consolidated: deterministic OCR first, optional model fallback, Rust core, browser CSR/WASM, CLI/API/MCP. | [Project origin](docs/history/2026-12-21-project-origin.md) |
| 2026-12-22 | Initial architecture, roadmap, quantization, benchmark, licensing and scaffold documentation prepared on `docs/project-foundation`; PR #1 opened. | [Foundation record](docs/history/2026-12-22-foundation.md) |
| 2026-12-22 | Expanded documentation taxonomy, atomic phase task ledger, community health files, MIT license and third-party notices planned/added in this documentation update. | [Documentation expansion](docs/history/2026-12-22-documentation-expansion.md) |

## Recordkeeping rules

- Append new entries; do not rewrite history to make old plans appear current.
- Date records in ISO `YYYY-MM-DD` format.
- Distinguish proposed, implemented, tested, merged, and released states.
- Preserve superseded documents in `docs/history/archive/` with a pointer to the replacement.
- Link exact PRs, commits, benchmark artifacts, and decisions when available.
