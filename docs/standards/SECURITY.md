# Privacy and Security Standard

- Default processing is local. No image/text upload, telemetry, analytics, or remote inference without explicit user action and clear disclosure.
- Do not automatically fetch models at application startup.
- Validate file type by content, dimensions, pixel count, encoded size and decoded allocation.
- Apply timeouts and cancellation to long-running operations.
- Bind local HTTP API to loopback by default; explicit opt-in for wider interfaces.
- Avoid wildcard CORS with credentials; validate origins and request sizes.
- MCP must expose only OCR operations; no arbitrary filesystem or shell access.
- Keep logs and crash reports free of source images, OCR text, secrets and unnecessary paths.
- Treat model files as untrusted input; verify hashes and constrain parser/runtime behavior.
- Publish vulnerability handling in `.github/SECURITY.md`.
