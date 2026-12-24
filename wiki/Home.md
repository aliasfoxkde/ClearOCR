# ClearOCR Wiki

ClearOCR is a local-first OCR project for images and multi-page documents, built around shared Rust application logic, explicit uncertainty and local processing.

> **Status:** early implementation. The classical recognizer is an experimental fixed 5×7 template baseline for clean, high-contrast uppercase Latin letters and digits. A PP-OCRv6 Small native ONNX inference prototype exists but is not integrated into the application. The browser UI is a static preview; PDF support is planned, not implemented.

## Start here
- [[Getting Started]]
- [[Supported Inputs and Limits]]
- [[Architecture]]
- [[CLI and HTTP API]]
- [[MCP Server]]
- [[Privacy and Security]]
- [[Development and Roadmap]]
- [Project website](https://aliasfoxkde.github.io/ClearOCR/)
- [PDF/release architecture and handoff](https://github.com/aliasfoxkde/ClearOCR/tree/release/pdf-application-prep)
- [Source repository](https://github.com/aliasfoxkde/ClearOCR)

## Principles
1. **Local-first:** no mandatory cloud service, account, telemetry, or automatic model download.
2. **Deterministic-first:** classical image processing is the first path; neural inference remains optional.
3. **Explicit uncertainty:** ambiguous glyphs are rejected or flagged rather than presented as certain.
4. **Shared behavior:** adapters call the same application service.
5. **Evidence before claims:** accuracy, speed, compatibility, and release readiness require reproducible tests.
