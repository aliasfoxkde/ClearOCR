# MCP Server

Run `cargo run -p clearocr-mcp`. The server uses stdio and newline-delimited JSON-RPC; stdout is reserved for protocol messages.

## Tool: `ocr_image`
- `image_base64` (required): base64-encoded raster image.
- `min_score` (optional): finite threshold from 0 to 1; default 0.66.

Returns recognized text and structured OCR output. Rejected glyphs require review.

## Tool: `workflow_validate`
- `profile` (required): a `clearocr.workflow` v1 profile as a JSON object.

Validates the profile through the shared application service without running it. Returns the parsed summary or the validation error.

## Tool: `workflow_run`
- `profile` (required): a `clearocr.workflow` v1 profile as a JSON object.
- `files` (required): array of `{document_id, image_base64}` entries.
- `include_text` (optional, default true): when false, each file's document is replaced with a summary to bound the report size.

Runs the profile over the batch and returns the per-file run report. Both tools call the same shared service as the CLI; no huge full-document result is returned unless requested.

## Resource
`clearocr://capabilities` reports the current engine scope and limitations.

This is an initial protocol implementation. Handshake and stdio test sources exist; interoperability with multiple real MCP clients and full protocol conformance remain to be verified.
