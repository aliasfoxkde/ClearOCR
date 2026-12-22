# ClearOCR

A free, open-source, local-first OCR application with a deterministic, non-neural fast path and an optional neural fallback.

**Core rule:** use classical image processing and recognition first. Invoke OCRia-nano only for regions that the deterministic path cannot confidently recognize.

ClearOCR is a practical OCR utility—not a hosted document-processing platform or a new inference framework.

## Goals

- Fast CPU-first OCR for clean, supported printed text without neural inference.
- Selective OCRia-nano fallback for ambiguous, degraded, or unsupported regions.
- One shared Rust OCR core for CLI, HTTP API, and MCP.
- Browser-first client-side operation using WebAssembly.
- Native builds for Linux, Windows, and macOS; mobile support validated as a separate delivery target.
- Optional, quantized model assets with explicit downloads and license notices.
- Reproducible accuracy, latency, memory, and model-size benchmarks.

## Processing flow

```text
Image -> decode/normalize -> deterministic preprocessing
      -> segmentation -> classical glyph recognition
      -> confidence/consistency gate
           | confident: return result
           | uncertain: OCRia-nano fallback
      -> merge regions, preserve provenance, return
```

The initial classical recognizer deliberately targets clean printed Latin text and a controlled font/template domain. It must reject uncertain recognition rather than silently produce plausible-looking errors. This is not a claim that hand-written rules can recognize arbitrary fonts, handwriting, or every language.

## Interfaces

- **Web:** local browser UI; deterministic path works without model download.
- **CLI:** batch and single-image processing; text and JSON output.
- **HTTP API:** optional local service with upload limits.
- **MCP:** small OCR tool surface backed by the same Rust core.
- **Native:** Linux, Windows, macOS first; Android/iOS after runtime and packaging validation.

## Current status

Planning and repository foundation. No OCR engine has been implemented yet. Follow [ROADMAP.md](ROADMAP.md) and [docs/IMPLEMENTATION_PLAN.md](docs/IMPLEMENTATION_PLAN.md).

## Repository map

- `crates/`: planned Rust core and interface adapters.
- `web/`: planned browser application and WASM integration.
- `models/`: manifests and model download metadata only; never commit weights.
- `tests/`: golden fixtures and ground-truth metadata.
- `benches/`: reproducible benchmark harnesses.
- `docs/`: architecture, implementation, licensing, and benchmark guidance.

## License

The application license will be selected before implementation. Third-party dependencies, model weights, fonts, dictionaries, and datasets retain their own licenses. See [third-party licensing](docs/THIRD_PARTY_AND_MODEL_LICENSES.md).
