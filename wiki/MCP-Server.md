# MCP Server

Run `cargo run -p clearocr-mcp`. The server uses stdio and newline-delimited JSON-RPC; stdout is reserved for protocol messages.

## Tool: `ocr_image`
- `image_base64` (required): base64-encoded raster image.
- `min_score` (optional): finite threshold from 0 to 1; default 0.66.

Returns recognized text and structured OCR output. Rejected glyphs require review.

## Resource
`clearocr://capabilities` reports the current engine scope and limitations.

This is an initial protocol implementation. Handshake and stdio test sources exist; interoperability with multiple real MCP clients and full protocol conformance remain to be verified.
