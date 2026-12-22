# Interactive API documentation

Run the optional local server with cargo run -p clearocr-server.

Open http://127.0.0.1:8787/docs for Swagger UI. The OpenAPI 3.1 document is generated from Rust request/response types and route annotations, and is also available at /api-docs/openapi.json.

The API binds to loopback by default. Do not expose it to an untrusted network without authentication, quotas, and a security review. Requests and decoded image data are size-limited.
