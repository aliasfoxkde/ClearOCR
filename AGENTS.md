# Agent Instructions

## Required reading order
1. [README.md](README.md) — project overview and progressive navigation.
2. [TASKS.md](docs/TASKS.md) — phase/task index and current status.
3. [docs/README.md](docs/README.md) — documentation map and source-of-truth rules.
4. Relevant phase task file in `docs/tasks/`.
5. [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), applicable ADRs and knowledge notes.

## Non-negotiable product constraints
- Deterministic, non-neural OCR is the first path; do not disguise a neural engine or Tesseract as deterministic recognition.
- Initial scope is constrained clean printed Latin. Do not claim handwriting, arbitrary fonts, multilingual or general document understanding without evidence.
- Uncertain recognition must abstain or route to the optional model path. Confidence is not probability unless calibrated.
- Neural weights are optional, explicitly acquired, checksummed and separately licensed.
- No mandatory cloud processing, hidden uploads, telemetry or automatic model downloads.
- CLI, HTTP, MCP and browser are adapters over shared behavior; do not duplicate OCR algorithms in adapters.

## Execution discipline
- Verify branch, worktree, repository status, current task ownership and dependencies before editing.
- Use a dedicated branch/worktree; never commit directly to `main`.
- Prefer one atomic task per PR where practical. Split tasks that cross unrelated modules or cannot be validated independently.
- Inspect existing code and git history before adding abstractions or duplicate implementations.
- Choose the simplest design that satisfies requirements. Avoid speculative frameworks, unnecessary crate proliferation and placeholder `*_real`/backup implementations.
- Add regression tests before or with fixes. A task is complete only with acceptance evidence.
- Update task status, roadmap, session handoff and history only when their facts change.
- Do not fabricate commands, test results, benchmark numbers, platform support, licensing rights or completed work.

## Data and privacy
- Never commit private user documents or OCR output.
- Use synthetic or redistributable fixtures with recorded provenance.
- Do not log document content, extracted text, secrets or unnecessary local paths.
- Keep all network access explicit and outside core OCR execution.

## Quality requirements
- Validate input dimensions and resource budgets before expensive allocation.
- Handle expected failures with typed errors, not panics.
- Keep public APIs documented and stable.
- Measure accuracy, false fast-path acceptance, fallback rate, latency, memory and artifact size.
- Benchmark on fixed corpora and record commit, environment, runtime and command.

## Repository status
The repository is currently in documentation/foundation work. Cargo workspace, application and OCR implementation may not exist yet. Inspect the actual tree before running or documenting commands. Placeholder README files do not mean their components are implemented.
