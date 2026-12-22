# ADR-0004: Reducer-Based Application State and Explicit Effects

- Status: Accepted design direction; implementation not started
- Date: 2026-12-22
- Decision owners: ClearOCR maintainers

## Context

ClearOCR is planned to expose the same OCR workflow through a CLI, optional local HTTP API, MCP adapter, and browser application. If each adapter owns its own pipeline sequencing, progress, cancellation, fallback, and error handling, behavior will drift and tests will need to duplicate substantial workflow logic.

A reducer/effect boundary can make workflow transitions deterministic and independently testable. Applying reducers to image-processing inner loops, however, would add indirection and allocation overhead without meaningful benefit.

## Decision

Adopt a small reducer-based state machine in the application orchestration layer:

1. Actions represent requested operations.
2. Events represent observed outcomes.
3. A pure reducer validates transitions and returns the next state plus effect commands.
4. Effects execute CPU work, I/O, model inference, and asynchronous operations.
5. Effects dispatch result events; they never mutate state directly.
6. Interface adapters translate external inputs into application actions and expose state/progress/results.

Initially keep the state module inside the application crate/module. Do not create a separate state crate until an actual reuse or dependency-isolation need is demonstrated.

State contains small metadata and opaque job/artifact handles, not image buffers, tensors, model sessions, or large intermediate objects. Those remain owned by the effect/job execution context.

## Consequences

### Positive

- Workflow transitions can be tested without executing OCR.
- Invalid transitions and failure paths become explicit.
- Progress, cancellation, and error semantics are consistent across adapters.
- Event traces can reproduce orchestration bugs without storing user documents or OCR text.
- Fallback decisions can be tested independently of model execution.

### Costs and constraints

- Introduces a state model and event vocabulary that must remain small and domain-specific.
- Effects require clear ownership, cancellation, and concurrency semantics.
- State snapshots must not clone large image data.
- Event logging must avoid document content, extracted text, secrets, and sensitive paths.

## Rejected alternatives

- **Independent orchestration in every adapter:** duplicates behavior and tests.
- **Global mutable store:** obscures ownership and makes concurrent jobs difficult to reason about.
- **Full event sourcing:** unnecessary for the initial product and creates persistence/privacy obligations.
- **Reducer-driven pixel/glyph processing:** inappropriate granularity and potential performance overhead.
- **Actor framework by default:** adds complexity before concurrency needs are measured.

## Implementation gates

Implement only after the minimal Rust workspace and core contracts exist. First build a synchronous reducer transition model with unit/property tests. Add asynchronous effect execution and cooperative cancellation only when the pipeline requires it. Benchmark any state/effect overhead and verify that OCR hot paths remain outside reducer dispatch.
