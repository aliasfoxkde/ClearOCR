# Getting Started

## Requirements
- Stable Rust toolchain via rustup.
- Git.
- Raster images supported by enabled image decoders.

## Build and test
```sh
git clone https://github.com/aliasfoxkde/ClearOCR.git
cd ClearOCR
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## CLI
```sh
cargo run -p clearocr-cli -- image.png
cargo run -p clearocr-cli -- image.png --json
```
The CLI reads local raster input and emits text or structured JSON. The browser provides experimental local PDF inspection, but does not connect PDF pages to OCR. The classical recognizer is experimental and narrowly scoped; inspect [[Supported Inputs and Limits]] before relying on output.

## HTTP
```sh
cargo run -p clearocr-server
```
The API binds to `127.0.0.1:8787` by default. Visit `http://127.0.0.1:8787/docs` for interactive API documentation.

## MCP
```sh
cargo run -p clearocr-mcp
```
The MCP server communicates over stdio. See [[MCP Server]] for the initial tool and resource definitions.

## Browser
The WASM binding is an initial foundation. The public `/app/` route hosts the developer-preview Studio library and experimental PDF inspector. Studio organizes Markdown/text records with editable classification, tags and revision history. The Workspace runs experimental on-device OCR end to end (queue, WASM worker, review overlay, export). For packaged CLI/MCP and WASM assets, use the [v0.1.0-beta.1 release](https://github.com/aliasfoxkde/ClearOCR/releases/tag/v0.1.0-beta.1).
