# Architecture Decisions

## ADR-001 — Deterministic first, neural fallback
**Status:** Proposed

Use deterministic image processing and classical glyph recognition first, initially for clean printed Latin. Reject ambiguous regions and route them to OCRia-nano.

**Trade-off:** The narrow fast-path domain will not cover arbitrary fonts, handwriting, or broad multilingual OCR.

## ADR-002 — Reuse the published OCRia ONNX pipeline first
**Status:** Proposed

Integrate and benchmark existing ONNX assets and reference orchestration. Test the documented browser/WASM route. Do not convert to LiteRT until a spike proves operator coverage, output parity, and benefit.

## ADR-003 — Quantize component-by-component
**Status:** Proposed

Use supplied INT8/UINT8 variants as baselines, then test eligible INT8 and INT4 components independently. Permit mixed precision.

## ADR-004 — Shared core, thin adapters
**Status:** Proposed

CLI, HTTP, MCP, and browser interfaces call the same request/result pipeline. Protocol and UI code stay outside the OCR core.
