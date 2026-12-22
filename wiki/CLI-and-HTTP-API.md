# CLI and HTTP API

## CLI
```sh
cargo run -p clearocr-cli -- image.png
cargo run -p clearocr-cli -- image.png --json
cargo run -p clearocr-cli -- image.png --min-score 0.72
```
`--min-score` is a finite template similarity threshold in [0, 1], default 0.66. It is not a probability. JSON output includes recognized text, threshold, aggregate acceptance, and per-glyph details.

## HTTP
Start with `cargo run -p clearocr-server`. Default bind: `127.0.0.1:8787`; override using `CLEAROCR_LISTEN`.

| Method | Path | Purpose |
|---|---|---|
| GET | `/health` | Health check |
| POST | `/v1/ocr` | Base64 image OCR |
| GET | `/docs` | Interactive Swagger UI |
| GET | `/api-docs/openapi.json` | Generated OpenAPI |

Request:
```json
{"image_base64":"iVBORw0KGgo...","min_score":0.66}
```
The decoded image limit is 12 MiB. Similarity scores are uncalibrated. Errors: 400 invalid input/options; 413 body too large; 415 unsupported/invalid image. Do not expose the loopback server to untrusted networks without authentication, rate limits, and security review.
