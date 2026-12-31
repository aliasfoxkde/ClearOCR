# Success metrics

**Status:** active standard
**Established:** 2026-12-31
**Scope:** every shipped feature area and the CLI tool

This document defines the success metrics used to judge ClearOCR features and
validation, and records scored evidence. Scores are honest measurements
against the rubric, not aspirations. A metric is only raised when the
supporting evidence changes.

## Rubric

Every metric is scored 0–10 against shared anchors:

| Score | Meaning |
|-------|---------|
| 0–2 | Absent or broken; the behavior does not exist or fails in normal use. |
| 3–4 | Partial; the behavior exists but has significant gaps a user or agent will hit. |
| 5–6 | Functional; works for the happy path, notable weaknesses remain. |
| 7–8 | Solid; minor gaps only, documented, with regression coverage. |
| 9–10 | Excellent; no known gaps, verified by tests and evidence. |

A feature area is "shippable" when every applicable metric is ≥ 8.

## CLI metrics

The CLI is the primary headless surface (scripts, agents, pipelines). Ten
metrics apply:

| # | Metric | What it measures |
|---|--------|------------------|
| M1 | Discoverability and help quality | Layered `--help`, real examples, exit codes documented in help. |
| M2 | Error quality and actionability | Errors name the offending path/value, suggest the correct invocation, keep the `clearocr:` prefix and exit code 2. |
| M3 | Pipeline and stdin support | Binary-safe stdin input, clean stdout, composable in pipelines. |
| M4 | Output contract and machine readability | Stable `--json` schema, machine-useful success output. |
| M5 | Test coverage and regression safety | Integration tests per command path, including limits and failure modes. |
| M6 | Idempotency and operational safety | Safe retries, dry-run previews, no surprise side effects. |
| M7 | Performance and resource discipline | Input budgets, bounded work, measured and recorded latency. |
| M8 | Security and privacy | Local-only, explicit acquisition, checksum verification, no telemetry. |
| M9 | Documentation completeness | CLI reference: commands, flags, exit codes, examples, stdin story. |
| M10 | Consistency and predictability | Uniform subcommand shape, flag naming, machine-readable options everywhere. |

### CLI scorecard

Baseline 2026-12-31 (before the hill climb), evidence in parentheses:

| Metric | Baseline | Evidence for the baseline |
|--------|----------|---------------------------|
| M1 | 5 | Layered help exists (root, `model`, `profile`, `workflow`), but zero examples in any `--help` and no exit-code documentation in help. |
| M2 | 4 | Consistent `clearocr:` prefix and exit code 2, but a missing file yields the raw io error `No such file or directory (os error 2)` with no path and no example invocation. |
| M3 | 3 | stdout is clean and pipe-safe; stdin is unsupported (`-` is treated as a file path); P6 planned stdin/stdout but it was never implemented. |
| M4 | 8 | `--json` on the OCR path, `workflow` and `profile validate`; stable `schema_version`; locked by integration tests. |
| M5 | 8 | 30 integration tests covering happy paths, size limits, engine dispatch, workflow, profile validation and model commands. |
| M6 | 6 | `model fetch` is idempotent (skips present files, atomic writes, retries, byte budget); but no dry-run preview and no machine-readable status. |
| M7 | 6 | 12 MiB input limit, fetch byte budget, retry/timeout caps; latency never measured or recorded. |
| M8 | 9 | Local-only default, explicit user-initiated fetch, SHA-256 verification, no telemetry; structured-IR security gate tests added 2026-12-31. |
| M9 | 5 | README carries a two-line usage blurb; no CLI reference for flags, exit codes, examples or stdin. |
| M10 | 7 | Uniform subcommand shape and flag naming; `--json` missing on `model status`; minor `--dir` vs positional inconsistency. |

### Current scorecard

Updated as the hill climb lands. Each row cites the evidence that raised it.

| Metric | Score | Evidence |
|--------|-------|----------|
| M1 | 8 | `after_help` examples on root, `model fetch/status/clear/license`, `profile validate`, `workflow`; exit codes documented in root help; locked by `cli_help_includes_examples`. |
| M2 | 8 | Missing-file errors name the path and show an example invocation; io errors are wrapped with the offending path; locked by `cli_missing_file_error_is_actionable`. |
| M3 | 8 | `clearocr -` reads a binary-safe image from stdin with the same 12 MiB budget; locked by `cli_reads_image_from_stdin` and `cli_stdin_oversized_is_rejected`. |
| M4 | 9 | `--json` now also on `model status`; all machine-readable surfaces emit stable JSON; locked by `cli_model_status_json_is_machine_readable`. |
| M5 | 9 | 37 integration tests; new behavior (stdin, dry-run, status JSON, help examples, actionable errors) each has a regression test. |
| M6 | 8 | `model fetch --dry-run` previews the download plan without network or writes; fetch remains idempotent; locked by `cli_model_fetch_dry_run_makes_no_writes`. |
| M7 | 8 | Latency measured and recorded in [BENCHMARKS.md](../BENCHMARKS.md) with commit, environment and command; budgets unchanged. |
| M8 | 9 | Unchanged from baseline; security gate tests in `crates/clearocr-core/tests/security_gate.rs`. |
| M9 | 8 | [CLI reference](../CLI.md): commands, flags, exit codes, examples, stdin story, model acquisition. |
| M10 | 8 | `model status --json` completes machine-readable coverage; flag naming uniform across subcommands. |

## Feature-area validation status

Per-area validation evidence (one line each; details in the linked docs):

| Area | Validation status | Evidence |
|------|-------------------|----------|
| clearocr-core | Solid | 205 unit/integration tests incl. security gate; deterministic projections. |
| clearocr-app | Solid | Service, registry, router, workflow tests; parity fixtures. |
| clearocr-classical | Solid | Template recognizer tests; acceptance/abstention contract. |
| clearocr-model | Solid | Acquisition/transport tests; checksum verification; license records. |
| clearocr-cli | Solid (this climb) | 37 integration tests; scorecard above. |
| clearocr-server | Initial | Loopback HTTP tests; OpenAPI generated. |
| clearocr-mcp | Initial | stdio JSON-RPC handshake tests. |
| clearocr-wasm | Initial | Parity byte-lock tests against canonical document. |
| web/app | Solid | Playwright suite; visual regression harness. |

## Hill-climb log

- **2026-12-31 baseline:** M1 5, M2 4, M3 3, M4 8, M5 8, M6 6, M7 6, M8 9, M9 5, M10 7. Weakest: M3 (stdin), M2 (errors), M1/M9 (help/docs).
- **2026-12-31 climb 1:** added help examples + exit codes (M1), actionable errors (M2), stdin input (M3), `model fetch --dry-run` (M6), `model status --json` (M4/M10), CLI reference doc (M9), recorded latency (M7). All metrics ≥ 8.