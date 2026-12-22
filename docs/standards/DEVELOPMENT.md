# Development Standards

- Keep the Rust core independent of UI, transport and specific model runtimes.
- Prefer explicit data flow and typed errors; avoid global mutable state and hidden I/O.
- Keep crate count minimal. Split a crate only when it creates a stable boundary, independent testing need, or dependency isolation.
- Use safe Rust by default. Any unsafe block requires a local safety rationale and focused tests.
- No panics for expected input failures; validate at boundaries.
- Use structured diagnostics; do not log image contents, OCR text or sensitive paths by default.
- Keep model download/network operations outside core OCR execution.
- Keep API, CLI, MCP and web adapters thin.
- Prefer simple algorithms and measured optimizations over speculative abstraction.
- Document public types and behavior; avoid duplicating source comments in large prose blocks.
