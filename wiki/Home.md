# ClearOCR Wiki

ClearOCR is a local-first OCR project built around deterministic recognition, explicit uncertainty, and shared Rust application logic.

> **Status:** early implementation. The current recognizer is an experimental fixed 5×7 template baseline for clean, high-contrast uppercase Latin letters and digits. It is not general-purpose OCR. The browser UI and ONNX fallback are not yet implemented.

## Start here
- [[Getting Started]]
- [[Supported Inputs and Limits]]
- [[Architecture]]
- [[CLI and HTTP API]]
- [[MCP Server]]
- [[Privacy and Security]]
- [[Development and Roadmap]]
- [Project website](https://aliasfoxkde.github.io/ClearOCR/)
- [Source repository](https://github.com/aliasfoxkde/ClearOCR)

## Principles
1. **Local-first:** no mandatory cloud service, account, telemetry, or automatic model download.
2. **Deterministic-first:** classical image processing is the first path; neural inference remains optional.
3. **Explicit uncertainty:** ambiguous glyphs are rejected or flagged rather than presented as certain.
4. **Shared behavior:** adapters call the same application service.
5. **Evidence before claims:** accuracy, speed, compatibility, and release readiness require reproducible tests.
