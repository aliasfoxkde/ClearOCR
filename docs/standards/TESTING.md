# Testing and Evidence Standard

Testing layers:
1. Unit tests for algorithms, conversions, errors and limits.
2. Golden tests with licensed fixtures and expected transcription.
3. Property tests for invariants (geometry, normalization, segmentation).
4. Fuzz tests for decoders and parsers.
5. Adapter contract tests shared across CLI/API/MCP/web.
6. Browser E2E tests for offline and user workflows.
7. Cross-platform build/install tests.
8. Benchmarks with fixed corpus and environment metadata.

For every bug: reproduce first, add regression test, implement smallest fix, run focused and relevant full gates. For every performance claim: compare the same corpus, hardware, runtime, build profile and command; include warmup and repeated runs.

Evidence must include exact source commit and commands. A green test suite does not establish OCR quality; corpus metrics do.
