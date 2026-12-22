# Current Handoff — Planning Foundation

Date: 2026-12-22
Branch: `planning/state-management-architecture`
Base: `main`

## Verified repository state

- PR #1 (documentation foundation) is merged into `main`.
- PR #2 (initial Rust implementation) was closed without merging at the owner's direction.
- The implementation branch is not an approved baseline. Do not cherry-pick its experimental code or claim its tests, adapters, browser scaffold, or assets as project capabilities.
- `main` remains a documentation/planning foundation. No approved OCR engine, Cargo workspace, CLI, HTTP API, MCP server, browser application, or model runtime is implemented.
- This branch updates the planned architecture to include reducer-based application state and explicit effect execution. It does not implement those components.

## Architecture direction

Use pure functions for image processing and recognition. Use a small reducer/effect boundary for job orchestration, state transitions, progress, cancellation, fallback decisions, and errors. Keep large image/model artifacts outside state snapshots. Do not introduce a global store, full event sourcing, actor framework, or standalone state crate without evidence.

## Next work

1. Review and merge this planning update.
2. Start Phase 1 on a fresh implementation branch after planning approval.
3. Create a minimal Rust workspace and typed core contracts.
4. Add the application workflow boundary and implement reducer transitions with table-driven/property tests.
5. Add effect execution and cooperative cancellation after the first real pipeline stages exist.
6. Only then build image ingestion and OCR algorithms against the agreed contracts.

## Rules

Do not report code as implemented based on task specifications or closed PRs. Task status remains TODO until code, tests, and acceptance evidence exist. Do not commit private documents or model weights.
