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
The CLI currently reads one local raster image and emits text or structured JSON. PDF input is not yet supported in the current build. The classical recognizer is experimental and narrowly scoped; inspect [[Supported Inputs and Limits]] before relying on output.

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
The WASM binding is an initial foundation. The public `/app/` route is an interactive interface preview, not a working OCR/PDF application yet. Follow the project roadmap for implementation status.
