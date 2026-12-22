# P1 — Minimal Rust Workspace and Application Contracts

This phase establishes a small, runnable foundation. Do not create every eventual crate at once. The reducer/state-management work is a planned application-layer capability, not a reason to introduce an abstraction framework before the first vertical slice.

## WS-001 — Create minimal Cargo workspace
- Status: TODO
- Priority: P0 · Complexity: M · Dependencies: FND-001
- Files: `Cargo.toml`, `rust-toolchain.toml`, minimal crate manifests
- Steps: create workspace with only necessary members; use resolver 2; centralize shared dependency versions; define MSRV after dependency audit; avoid speculative crates.
- Tests: cargo metadata, check, test, formatting and lint baseline.
- Acceptance: clean checkout builds and tests; no placeholder crate is represented as implemented.

## WS-002 — Define core/domain contracts
- Status: TODO
- Priority: P1 · Complexity: M · Dependencies: WS-001
- Files: core request/result/error/config modules
- Steps: define typed errors; request/options; document/region/text result structures; diagnostics and fallback reason enums; keep transport and runtime types out.
- Tests: serialization and invariant tests.
- Acceptance: contracts compile and have documented invariants without requiring image decoding or inference.

## WS-003 — Define application workflow boundary
- Status: TODO
- Priority: P1 · Complexity: M · Dependencies: WS-001, WS-002
- Files: application crate/module manifest and public API; architecture docs
- Steps: decide the smallest useful application boundary; keep OCR domain operations reusable; define job ID and opaque artifact-handle strategy; do not create a standalone state crate by default.
- Tests: dependency-direction checks or architecture review.
- Acceptance: adapters can depend on application contracts without pulling transport frameworks into the OCR domain.

## STATE-001 — Specify job state and transition invariants
- Status: TODO
- Priority: P1 · Complexity: M · Dependencies: WS-002, WS-003
- Files: application state module design, `docs/ARCHITECTURE.md`, ADR-0004
- Steps:
  1. Enumerate real job stages from the selected pipeline.
  2. Define nonterminal and terminal states.
  3. Define allowed transitions and invalid-transition behavior.
  4. Specify monotonic progress semantics without invented precision.
  5. Specify per-job identity and concurrent-job isolation.
  6. Define state ownership and ensure image/model buffers are not embedded in snapshots.
- Tests: transition table and invariants review.
- Acceptance: every stage has documented entry/exit conditions; terminal states cannot transition back to active states without a new job.

## STATE-002 — Define actions, events, effects, and typed failures
- Status: TODO
- Priority: P1 · Complexity: M · Dependencies: STATE-001
- Files: application action/event/effect/error modules
- Steps:
  1. Separate requested actions from observed events.
  2. Define effect commands as data, not closures stored in state.
  3. Define typed failure categories and stable reason codes.
  4. Specify which effect reports each completion/failure event.
  5. Define retry policy as an explicit command and policy decision.
- Tests: exhaustive enum/mapping review and serialization contract tests where external exposure is required.
- Acceptance: no I/O or OCR execution occurs inside reducer logic; failure and retry paths are explicit.

## STATE-003 — Implement pure reducer and transition tests
- Status: TODO
- Priority: P1 · Complexity: M · Dependencies: STATE-001, STATE-002
- Files: application state/reducer module and unit/property tests
- Steps:
  1. Implement a pure transition function.
  2. Return next state and effect commands.
  3. Reject invalid transitions with typed outcomes.
  4. Add table-driven tests for every valid and invalid transition.
  5. Add property tests for terminal-state and progress invariants.
  6. Ensure state transitions do not clone image data or tensors.
- Tests: unit, property-based, and compile-time API tests.
- Acceptance: deterministic transition tests pass without image fixtures, filesystem, network, or model runtime.

## STATE-004 — Add effect runner and cooperative cancellation
- Status: TODO
- Priority: P1 · Complexity: L · Dependencies: STATE-003, IMG-002
- Files: application effect runner, job context, cancellation tests
- Steps:
  1. Execute effect commands outside the reducer.
  2. Keep job-owned image/intermediate buffers in an execution context.
  3. Dispatch result events back into the state machine.
  4. Add cooperative cancellation checks at safe stage boundaries.
  5. Define cleanup behavior for cancellation and failures.
  6. Verify concurrent jobs do not share mutable state accidentally.
- Tests: deterministic fake effects, cancellation race tests, concurrency isolation tests.
- Acceptance: state remains reducer-owned; effects own work; cancellation and cleanup are reproducible.

## STATE-005 — Add transition diagnostics and replayable test traces
- Status: TODO
- Priority: P2 · Complexity: M · Dependencies: STATE-003
- Files: diagnostics/tracing module and tests
- Steps:
  1. Record event type, job ID, stage, duration, and stable error code.
  2. Exclude source images, OCR text, secrets, and sensitive paths by default.
  3. Add a test helper that replays event sequences through the reducer.
  4. Add trace correlation across adapters without global mutable state.
- Tests: redaction tests and deterministic replay tests.
- Acceptance: an orchestration failure can be reproduced from a sanitized event sequence without retaining user documents or recognized text.

## WS-004 — CI and local developer gates
- Status: TODO
- Priority: P1 · Complexity: M · Dependencies: WS-001
- Files: CI workflow and developer scripts
- Steps: add fmt/check/test/clippy/doc jobs; pin actions; least-privilege permissions; begin with Linux, then add Windows/macOS when toolchain/dependency support is verified.
- Acceptance: CI passes on exact PR head and all documented commands are verified.
