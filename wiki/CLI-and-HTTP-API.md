# CLI and HTTP API

## CLI
```sh
cargo run -p clearocr-cli -- image.png
cargo run -p clearocr-cli -- image.png --json
cargo run -p clearocr-cli -- image.png --min-score 0.72
cargo run -p clearocr-cli -- profile validate profile.json --json
cargo run -p clearocr-cli -- workflow --profile profile.json scan.png receipt.jpg --json
cargo run -p clearocr-cli -- watch --root /path/to/images --output /path/to/output
cargo run -p clearocr-cli -- watch --root /path/to/images --output /path/to/output --recursive --max-files 100
```
`--min-score` is a finite template similarity threshold in [0, 1], default 0.66. It is not a probability. JSON output includes recognized text, threshold, aggregate acceptance, and per-glyph details.

`profile validate` parses a `clearocr.workflow` v1 profile through the shared application service and exits 0 when valid, 2 when invalid. `workflow` executes a profile over input files and emits the run report; recognition runs through the shared service, while normalize/export steps are reported as adapter-executed.

`watch` scans configured root directories for images, deduplicates by SHA-256 content hash across runs (persistent state file), processes through a bounded queue (`--max-files`), writes output atomically, and quarantines failed files with a reason. Designed for OS-scheduler invocation (cron, systemd timer) rather than a permanent daemon. Options: `--root` (repeatable), `--output`, `--quarantine`, `--state-file`, `--max-files`, `--recursive`, `--json`.

## HTTP
Start with `cargo run -p clearocr-server`. Default bind: `127.0.0.1:8787`; override using `CLEAROCR_LISTEN`.

| Method | Path | Purpose |
|---|---|---|
| GET | `/health` | Health check |
| POST | `/v1/ocr` | Base64 image OCR |
| POST | `/v1/workflow/validate` | Validate a workflow profile |
| POST | `/v1/workflow/run` | Run a profile over a batch of images; returns a job id |
| GET | `/v1/jobs/{id}` | Job status (`running`/`completed`/`failed`/`cancelled`) |
| GET | `/v1/jobs/{id}/result` | Full run report once the job is terminal |
| POST | `/v1/jobs/{id}/cancel` | Signal cancellation of a running job |
| GET | `/docs` | Interactive Swagger UI |
| GET | `/api-docs/openapi.json` | Generated OpenAPI |

OCR request:
```json
{"image_base64":"iVBORw0KGgo...","min_score":0.66}
```
Workflow run request: `{"profile": {...}, "files": [{"document_id": "...", "image_base64": "..."}], "include_text": true}`. The job store is bounded (64 jobs, oldest terminal job evicted); `include_text: false` replaces each file's document with a summary to bound report size.

The decoded image limit is 12 MiB. Similarity scores are uncalibrated. Errors: 400 invalid input/options/profile; 404 unknown job; 409 job already terminal (cancel) or still running (result); 413 body too large; 415 unsupported/invalid image; 503 neural engine required but unavailable. Do not expose the loopback server to untrusted networks without authentication, rate limits, and security review.
