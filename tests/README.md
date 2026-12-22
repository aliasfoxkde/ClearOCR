# Test strategy

- Unit tests live beside the crate code and cover deterministic functions, state transitions, validation, and error paths.
- Adapter integration tests exercise the CLI as a process and MCP over stdio. HTTP route tests exercise health, request validation, and generated OpenAPI serving.
- Synthetic image fixtures are generated in tests and establish repeatability only. They do not substantiate real-world OCR accuracy.
- Real corpus fixtures require documented provenance, permission, license, ground truth, and checksums.
- OCR quality reports must include CER, WER, exact-line accuracy, false fast-path acceptance, abstention rate, fallback rate, latency percentiles, memory, and model artifact size.
