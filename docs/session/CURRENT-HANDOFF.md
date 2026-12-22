# Current handoff

## State

- Documentation foundation merged to main.
- Initial Rust workspace and deterministic engine are on `feat/initial-rust-engine`.
- Current engine is an experimental fixed 5x7 uppercase/digit template recognizer.
- CLI, local HTTP API, and first MCP stdio adapter are present.
- CI workflow is present but must run before merge.
- ONNX inference, model distribution, browser WASM, mobile support, and release packaging are not implemented.

## Next steps

1. Run CI; fix compilation, formatting, Clippy, and tests.
2. Validate MCP initialization and tool invocation with a real client.
3. Add generated and licensed image fixtures; report false accepts and abstentions.
4. Improve connected-component grouping and baseline handling.
5. Implement ONNX inference only after component licenses and runtime support are verified.
6. Implement browser WASM worker and desktop/mobile browser tests.
