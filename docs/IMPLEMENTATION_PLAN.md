# Implementation Plan

The project is in planning/foundation stage. This document describes intended work; it does not imply code exists.

- [Phase plan and exit gates](planning/PHASES.md)
- [Root task quick index](../TASKS.md)
- [Atomic task specifications](tasks/README.md)
- [Release acceptance criteria](planning/RELEASE_CRITERIA.md)
- [Risk register](planning/RISK_REGISTER.md)
- [Architecture and reducer/effect model](ARCHITECTURE.md)
- [ADR-0004: reducer-based application state](decisions/ADR-0004-reducer-based-application-state.md)

## Execution sequence

1. Complete governance, scope and licensing decisions.
2. Create a minimal Rust workspace and stable domain contracts.
3. Establish an application workflow boundary with explicit state, actions, events and effects.
4. Implement and test pure reducer transitions before adding asynchronous execution.
5. Add effect execution, job isolation and cooperative cancellation as actual pipeline stages arrive.
6. Establish safe image ingestion and deterministic preprocessing.
7. Build a licensed golden corpus before accuracy claims or threshold tuning.
8. Implement constrained classical OCR with explicit abstention.
9. Calibrate false fast-path acceptance and selective fallback routing on held-out data.
10. Integrate optional ONNX model components only after license and runtime compatibility checks.
11. Expose shared behavior through thin CLI/API/MCP/web adapters.
12. Release only after cross-platform, privacy, security, quality and licensing evidence is complete.

Every implementation task must state priority, complexity, dependencies, exact scope, tests and acceptance criteria. Status changes require evidence. Do not create a separate state crate, actor system, event database, or generic workflow framework unless a concrete use case demonstrates the need.
