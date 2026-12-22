# Task index

## Implemented baseline

- [x] Documentation and governance foundation merged to main.
- [x] Rust workspace with classical, core, model-boundary, CLI, HTTP, MCP, and WASM crates.
- [x] Experimental Otsu + connected-component + 5x7 template OCR path with per-glyph abstention.
- [x] CLI, local HTTP endpoint, initial MCP stdio adapter.
- [x] Browser UI and WASM binding source.
- [x] SVG mark and favicon.
- [x] GitHub Actions format/lint/test and WASM compile workflows.

## Outstanding validation and implementation

- [ ] Resolve formatting, compilation, Clippy, and test failures on CI.
- [ ] Add integration tests for CLI, HTTP, MCP, and browser.
- [ ] Harden image decoding against decompression bombs and resource exhaustion.
- [ ] Improve segmentation for detached marks, punctuation, touching glyphs, and line layouts.
- [ ] Build a licensed real-image corpus and report CER/WER, false acceptance, abstention, and latency.
- [ ] Implement optional ONNX inference after model component licensing and runtime verification.
- [ ] Validate MCP protocol compatibility with real clients.
- [ ] Complete browser offline, worker, cancellation, and desktop/mobile testing.
- [ ] Complete packaging, SBOM, security review, platform matrix, and release.

See [phase task files](docs/tasks/README.md). A task is complete only when its acceptance evidence exists.
