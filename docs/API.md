# HTTP API

The canonical API contract is generated from the Rust server route and schema annotations at build/runtime.

- Start: cargo run -p clearocr-server
- Interactive Swagger UI: http://127.0.0.1:8787/docs
- Generated OpenAPI JSON: http://127.0.0.1:8787/api-docs/openapi.json
- Health: GET /health
- OCR: POST /v1/ocr
- Workflow validate: POST /v1/workflow/validate
- Workflow run: POST /v1/workflow/run
- Job status: GET /v1/jobs/{id}
- Job result: GET /v1/jobs/{id}/result
- Job cancel: POST /v1/jobs/{id}/cancel

OCR requests contain a base64-encoded image in image_base64 and an optional min_score in the range [0, 1]. The response includes recognized text, image threshold, aggregate acceptance, and per-glyph boxes/scores. Similarity scores are not calibrated probabilities.

## Workflow endpoints

The workflow endpoints execute a `clearocr.workflow` v1 profile over a batch of base64 images.

### POST /v1/workflow/validate

Validates a profile without running it. Returns the parsed profile summary or the validation error.

Request:
```json
{
  "profile": {
    "profile_schema": "clearocr.workflow",
    "profile_version": 1,
    "name": "My Workflow",
    "steps": [{"kind": "recognize"}],
    "limits": {"max_files": 20, "max_pages_per_file": 64}
  }
}
```

Response (200):
```json
{
  "valid": true,
  "name": "My Workflow",
  "schema": "clearocr.workflow",
  "version": 1,
  "steps": 1
}
```

### POST /v1/workflow/run

Runs a profile over a batch of images. Returns a job id for polling.

Request:
```json
{
  "profile": { ... },
  "files": [
    {"document_id": "doc-1", "image_base64": "..."},
    {"document_id": "doc-2", "image_base64": "..."}
  ],
  "include_text": true
}
```

Response (202):
```json
{
  "job_id": 1,
  "status": "running"
}
```

Poll `GET /v1/jobs/{id}` for status, then `GET /v1/jobs/{id}/result` for the full report. Set `include_text: false` to bound the report size (replaces each file's `document` with a summary).

### GET /v1/jobs/{id}

Returns the current job status: `running`, `completed`, `failed`, or `cancelled`.

### GET /v1/jobs/{id}/result

Returns the full run report once the job is terminal. The report includes per-file outcomes with recognized text, status, and errors.

### POST /v1/jobs/{id}/cancel

Signals cancellation for a running job. Returns 409 if the job is already terminal.

The server binds to loopback by default. The request body limit accommodates the base64 expansion of a 12 MiB image. Do not expose the endpoint to an untrusted network without authentication, rate limits, and a security review.
