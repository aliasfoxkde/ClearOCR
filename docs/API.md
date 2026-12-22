# API and integration guide

All interfaces use the same Rust core. No adapter should implement OCR independently.

## CLI

    cargo run -p clearocr-cli -- input.png
    cargo run -p clearocr-cli -- input.png --json
    cargo run -p clearocr-cli -- input.png --min-score 0.72

The CLI exits non-zero on input, decode, or option errors. JSON output includes the threshold, accepted flag, and per-glyph candidate, score, bounding box, and acceptance state.

## Local HTTP API

Run:

    cargo run -p clearocr-server

The server binds to 127.0.0.1:8787. Override with CLEAROCR_LISTEN. It has no authentication; do not bind it to an untrusted interface. The body limit is 12 MiB. Decoded image dimensions are checked before pixel decoding.

- GET /health returns a plain-text health response.
- POST /v1/ocr accepts JSON containing image_base64 and optional min_score.

See [OpenAPI 3.1 schema](api/openapi.yaml).

## MCP stdio

Run clearocr-mcp as a child process using the host's stdio transport. The initial adapter supports initialize, ping, tools/list, and tools/call for the ocr_image tool. It accepts a base64-encoded image and optional min_score.

This is an initial protocol adapter. Verify compatibility with the target MCP client before relying on it in production.

## WebAssembly

The browser app calls clearocr-wasm directly. Build with wasm-pack as documented in [web/README.md](../web/README.md). Images remain in browser memory; the app does not upload documents or download models.
