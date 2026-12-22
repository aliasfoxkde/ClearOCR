# HTTP API

The canonical API contract is generated from the Rust server route and schema annotations at build/runtime.

- Start: cargo run -p clearocr-server
- Interactive Swagger UI: http://127.0.0.1:8787/docs
- Generated OpenAPI JSON: http://127.0.0.1:8787/api-docs/openapi.json
- Health: GET /health
- OCR: POST /v1/ocr

OCR requests contain a base64-encoded image in image_base64 and an optional min_score in the range [0, 1]. The response includes recognized text, image threshold, aggregate acceptance, and per-glyph boxes/scores. Similarity scores are not calibrated probabilities.

The server binds to loopback by default. The request body limit accommodates the base64 expansion of a 12 MiB image. Do not expose the endpoint to an untrusted network without authentication, rate limits, and a security review.
