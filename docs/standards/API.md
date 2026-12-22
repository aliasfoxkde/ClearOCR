# Interface and API Standards

- Core request/result types are transport-neutral and versioned deliberately.
- Adapters must not implement preprocessing, segmentation or recognition independently.
- Bound request sizes, image dimensions, processing time and concurrent jobs.
- Return structured errors with stable machine-readable codes; do not leak local paths or document contents.
- HTTP server is opt-in and loopback-bound by default. Remote binding requires explicit configuration and security documentation.
- MCP exposes narrowly scoped OCR capabilities; it must not provide arbitrary filesystem or shell access.
- CLI stdout is reserved for requested result data in machine-readable modes; diagnostics go to stderr.
- Cancellation must propagate from adapter to long-running core operations where practical.
- Document schemas, compatibility guarantees and exit codes before stabilizing a public API.
