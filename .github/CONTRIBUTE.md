# Contributing to ClearOCR

ClearOCR welcomes focused contributions that improve correctness, reproducibility, performance, accessibility, documentation, and platform support.

## Before starting

1. Read the [project overview](../README.md), [architecture](../docs/ARCHITECTURE.md), and relevant [task specification](../docs/TASKS.md).
2. Search existing issues and pull requests before proposing duplicate work.
3. For a substantial change, open an issue or discussion first and agree on scope.
4. Check the active branch and task status. Do not assume a task is still unclaimed.

## Development workflow

```bash
git clone https://github.com/aliasfoxkde/ClearOCR.git
cd ClearOCR
git switch -c feature/short-description
```

Use descriptive prefixes: `feature/`, `fix/`, `docs/`, `test/`, `perf/`, `refactor/`, `ci/`, `chore/`.

Keep changes small and reviewable. Prefer one concern per PR. Do not combine a broad refactor with behavior changes unless the dependency is unavoidable and documented.

## Engineering requirements

- Preserve deterministic behavior and stable output contracts.
- Add regression tests for bug fixes.
- Use a representative, legally usable fixture; record provenance and license.
- Test malformed inputs, empty inputs, large dimensions, and ambiguous recognition.
- Keep neural model dependencies optional. Do not add weights or download them implicitly.
- Never silently upload document images or OCR text.
- Keep logs free of document content, secrets, and unnecessary filenames.
- Benchmark changes against a named baseline and disclose hardware, runtime, corpus, and command.
- Avoid unsupported claims such as “100% accurate”, “works on all platforms”, or “faster” without evidence.

## Rust checks

The workspace is not yet implemented. Once Cargo manifests and scripts land, the authoritative commands will be recorded in `AGENTS.md` and `docs/standards/DEVELOPMENT.md`. Until then, do not copy/paste unverified commands as if they work.

Expected baseline for Rust changes:

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo doc --workspace --no-deps
```

Run only commands supported by the actual repository state. Add web checks when changing `web/`.

## Pull requests

A PR should include:

- Problem and motivation.
- Scope and explicit non-goals.
- Design/behavior changes, with file paths.
- Tests run and their actual results.
- Benchmark methodology and raw results for performance changes.
- Screenshots or short recordings for user-visible changes.
- Model/dataset/dependency licensing impact.
- Risks, migration notes, and follow-up tasks.

Use the repository PR template. Link issues with `Fixes #N` only when the PR fully resolves them.

## Commit messages

Use Conventional Commit-style prefixes: `feat:`, `fix:`, `docs:`, `test:`, `perf:`, `refactor:`, `ci:`, `build:`, `chore:`.

## Security and responsible disclosure

Do not file exploitable vulnerabilities in public issues. Follow [SECURITY.md](SECURITY.md).

## Conduct

Participation is governed by [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
