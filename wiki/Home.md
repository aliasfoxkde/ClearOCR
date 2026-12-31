# ClearOCR Wiki

ClearOCR is a local-first OCR project for images and multi-page documents, built around shared Rust application logic, explicit uncertainty and local processing.

> **Status:** developer preview (`v0.7.0`). The web app includes a PDF workbench (page rendering, embedded-text extraction, per-page OCR routing) and a local Studio library for Markdown/text, metadata, tags, revisions and exports. The Workspace runs experimental on-device OCR end to end (queue, WASM worker, review overlay with split/merge/delete/reorder, TXT/Markdown/JSON/searchable-PDF export). The productivity workbench adds workflow profiles, a ClearOCR document IR, source-linked structured extraction with review states, and a `clearocr watch` folder batch scan for OS schedulers. The classical recognizer remains an experimental fixed 5×7 template baseline for clean, high-contrast Latin letters (upper and lower case) and digits. An optional PP-OCRv6 Small neural engine is integrated behind explicit model acquisition (opt-in, checksum-verified, not enabled by default); it is benchmark-validated on a 50-fixture public-domain corpus (held-out recall 1.000, exact-line 0.980, CER 0.0011).

## Start here
- [[Getting Started]]
- [[Supported Inputs and Limits]]
- [[Architecture]]
- [[CLI and HTTP API]]
- [[MCP Server]]
- [[Privacy and Security]]
- [[Development and Roadmap]]
- [Project website](https://aliasfoxkde.github.io/ClearOCR/)
- [Studio preview](https://aliasfoxkde.github.io/ClearOCR/app/)
- [Latest developer preview release](https://github.com/aliasfoxkde/ClearOCR/releases)
- [PDF/release architecture and handoff](https://github.com/aliasfoxkde/ClearOCR/tree/main)
- [Source repository](https://github.com/aliasfoxkde/ClearOCR)

## Principles
1. **Local-first:** no mandatory cloud service, account, telemetry, or automatic model download.
2. **Deterministic-first:** classical image processing is the first path; neural inference remains optional.
3. **Explicit uncertainty:** ambiguous glyphs are rejected or flagged rather than presented as certain.
4. **Shared behavior:** adapters call the same application service.
5. **Evidence before claims:** accuracy, speed, compatibility, and release readiness require reproducible tests.
