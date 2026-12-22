# Implementation Plan

The detailed dependency-ordered plan is now organized by phase:

- [Phase plan and exit gates](planning/PHASES.md)
- [Root task quick index](../TASKS.md)
- [Atomic task specifications](tasks/README.md)
- [Release acceptance criteria](planning/RELEASE_CRITERIA.md)
- [Risk register](planning/RISK_REGISTER.md)

## Execution model

1. Complete Phase 0 governance and scope.
2. Build a minimal runnable Rust workspace in Phase 1; do not create speculative crates merely to match a diagram.
3. Establish safe deterministic image ingestion before recognition.
4. Build a licensed golden corpus before accuracy claims or threshold tuning.
5. Implement constrained classical OCR with explicit abstention.
6. Calibrate false fast-path acceptance and fallback routing on held-out data.
7. Integrate optional ONNX model components only after license and runtime compatibility checks.
8. Expose core behavior through thin CLI/API/MCP/web adapters.
9. Release only after cross-platform, privacy, security, quality and licensing evidence is complete.

Every task must have priority, complexity, dependencies, exact scope, tests and acceptance criteria. Status changes require evidence; update the root task index and relevant session/history record as needed.
