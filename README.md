# ClearOCR

**Fast, local-first OCR with a deterministic path first and an optional neural fallback.**

> **Implementation status:** initial Rust baseline. The deterministic recognizer currently uses a small 5x7 template alphabet and is suitable only for experimentation with clean, high-contrast printed Latin. It is not yet a general-purpose OCR engine. Neural inference and browser WASM are not implemented.

## Working in this baseline

- Shared Rust API in `clearocr-core`.
- Deterministic CPU path: grayscale conversion, Otsu thresholding, connected components, approximate line/space grouping, template matching, and per-glyph abstention.
- CLI for local image files.
- Optional loopback HTTP API accepting base64-encoded images.
- MCP stdio adapter exposing an `ocr_image` tool.
- Explicit model-backend capability response; no model downloads or bundled weights.
- GitHub Actions workflow for formatting, Clippy, and tests.

## Quick start

```sh
cargo test --workspace
cargo run -p clearocr-cli -- path/to/image.png
cargo run -p clearocr-cli -- path/to/image.png --json
cargo run -p clearocr-server
```

The HTTP server binds to `127.0.0.1:8787` by default. POST JSON to `/v1/ocr`:
```json
{"image_base64":"<base64-encoded-image>","min_score":0.66}
```

## Workspace crates

| Crate | Purpose | Status |
|---|---|---|
| `clearocr-classical` | Segmentation and deterministic template recognizer | Experimental baseline |
| `clearocr-core` | Shared public OCR API | Implemented |
| `clearocr-model` | Optional neural backend boundary | Metadata only; ONNX not implemented |
| `clearocr-cli` | Command-line interface | Implemented |
| `clearocr-server` | Local HTTP API | Implemented |
| `clearocr-mcp` | MCP stdio adapter | Initial JSON-RPC tool surface; interoperability pending |

## Limitations

The recognizer uses isolated connected components and a fixed 5x7 uppercase/digit template set. It does not handle touching glyphs, detached punctuation, lowercase distinctions, arbitrary fonts, handwriting, multilingual text, tables, layout understanding, or reliable document segmentation. Similarity scores are not calibrated probabilities. Rejected glyphs are emitted as `�`; callers must inspect `accepted`.

No real-world accuracy or speed claim is made. A licensed representative corpus and CER/WER, exact-line accuracy, false-acceptance, abstention, latency, memory, and artifact-size measurements are required before broadening the supported domain.

## Documentation and assets

- [Project plan and tasks](TASKS.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Knowledge base](docs/knowledge/README.md)
- [Contribution guide](CONTRIBUTE.md)
- [Third-party and model licensing](THIRD_PARTY_LICENSES.md)
- [Brand assets](assets/README.md)

## License

Application code is MIT licensed. Model artifacts, datasets, fonts, and third-party dependencies retain their own licenses. See [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
