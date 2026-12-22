# Current handoff

## Repository state

- The documentation/governance foundation is merged to main.
- A new implementation branch, feat/application-api-mcp-foundation, was created from main.
- The closed experimental PR #2 branch was audited as source material; its 49 changed files were overlaid onto the current main baseline, then the shared application/service and adapter foundation was added.
- Current implementation branch includes clearocr-app, reducer/job-state tests, CLI and MCP process test sources, HTTP route tests, a shared service used by adapters, and generated OpenAPI/Swagger UI source.
- No code from this branch has been merged to main.
- No local Rust build or test execution was available in this workflow; compilation and CI status must not be assumed.

## Immediate validation tasks

1. Run cargo fmt --all -- --check.
2. Run cargo check --workspace --all-targets.
3. Run cargo clippy --workspace --all-targets -- -D warnings.
4. Run cargo test --workspace.
5. Run cargo doc --workspace --no-deps.
6. Install wasm32-unknown-unknown and compile clearocr-wasm.
7. Fix all compiler, linter, and test failures before review.
8. Run a real MCP client handshake and tool call; verify Swagger UI and OpenAPI JSON from the running server.
9. Review image decoding limits, CLI file handling, and MCP framing for resource exhaustion.
10. Keep the recognizer labeled experimental until a licensed corpus supports quality claims.

## Scope boundaries

ONNX inference, model distribution, robust document processing, production browser worker/offline support, mobile validation, authentication for non-loopback API deployments, and release packaging remain unimplemented.
