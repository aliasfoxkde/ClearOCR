# Testing standard

- Unit tests cover deterministic algorithms and boundary conditions.
- Integration tests cover image decode, engine output, CLI exit/output behavior, HTTP validation, and MCP protocol behavior.
- Generated synthetic fixtures test known geometry but do not substantiate real-world OCR accuracy.
- Real corpus fixtures must have documented provenance, permission, license, ground truth, and checksums.
- Report CER, WER, exact-line accuracy, false fast-path acceptance, abstention rate, fallback rate, latency percentiles, memory, and model artifact size.
- Every benchmark records hardware, OS, compiler/runtime version, input dimensions, warm-up, repetitions, and corpus revision.
