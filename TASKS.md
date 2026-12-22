# Task index

## Implemented source baseline (validation pending)

- [x] Documentation and governance foundation merged to main.
- [x] Rust workspace and crate boundaries for classical, core, application, model boundary, CLI, HTTP, MCP, and WASM.
- [x] Shared application service used by the command-line, HTTP, MCP, and WASM adapters.
- [x] Pure reducer baseline for job lifecycle transitions, including invalid-transition tests.
- [x] Experimental Otsu + connected-component + 5x7 template OCR path with per-glyph abstention.
- [x] CLI JSON output and local HTTP OCR endpoint.
- [x] MCP stdio tool and capability resource baseline.
- [x] Runtime-generated OpenAPI document and Swagger UI route.
- [x] Unit and initial adapter integration test sources.
- [x] Browser UI and WASM binding source; SVG mark and favicon.

## Outstanding validation and implementation

- [ ] Run formatting, compilation, Clippy, workspace tests, docs, and WASM target checks; fix all failures.
- [ ] Verify utoipa/Swagger UI dependency and generated schema against the live API.
- [ ] Add full HTTP success/error contract tests, CLI exit-code/output tests, and MCP protocol client interoperability.
- [ ] Bound MCP input framing before allocation and test malformed/oversized messages.
- [ ] Harden image decoding against decompression bombs and resource exhaustion.
- [ ] Add cancellation/effect execution only when asynchronous pipeline stages exist.
- [ ] Improve segmentation for detached marks, punctuation, touching glyphs, and line layouts.
- [ ] Build a licensed real-image corpus and report CER/WER, false acceptance, abstention, and latency.
- [ ] Implement optional ONNX inference only after model component licensing and runtime verification.
- [ ] Complete browser offline, worker, cancellation, and desktop/mobile testing.
- [ ] Complete packaging, SBOM, security review, platform matrix, and release.

See [phase task files](docs/tasks/README.md). A task is complete only when its acceptance evidence exists.
