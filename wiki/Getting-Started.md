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
The CLI reads local raster input and emits text or structured JSON. The browser provides bounded local PDF page rendering, embedded-text extraction and per-page OCR. The classical recognizer is experimental and narrowly scoped; inspect [[Supported Inputs and Limits]] before relying on output.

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
The `/app/` route hosts a static client-side workspace with experimental on-device OCR, bounded PDF workflows, reviewed searchable-PDF export and an opt-in Studio library. The app does not upload source documents. The PP-OCRv6 path is optional and requires explicit local model acquisition. Release artifacts and capability notes are listed on the [GitHub Releases page](https://github.com/aliasfoxkde/ClearOCR/releases); clean-platform desktop and complete GUI package gates remain open.
