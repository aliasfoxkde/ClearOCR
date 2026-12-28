# Development and Roadmap

## Local checks
```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc --workspace --no-deps
rustup target add wasm32-unknown-unknown
cargo check -p clearocr-wasm --target wasm32-unknown-unknown
```

## Engineering rules
- Keep OCR algorithms pure where practical; keep I/O and model execution at explicit boundaries.
- Keep adapters thin and route them through `clearocr-app`.
- Keep reducer state small; never store images or model sessions in it.
- Treat model weights and datasets as separately licensed artifacts.
- Do not broaden accuracy claims without reproducible corpus evaluation.

## Roadmap
| Phase | Goal | Status |
|---|---|---|
| P0 | Scope, governance, docs | Complete |
| P1 | Rust workspace and application foundation | In progress; CI validation required |
| P2 | Safe image ingestion and preprocessing | Incomplete |
| P3 | Constrained classical OCR and corpus evaluation | Experimental baseline |
| P4 | Confidence, abstention, selective fallback | Partial baseline; evaluation incomplete |
| P5 | Optional ONNX fallback | Not implemented |
| P6 | CLI, HTTP, MCP | Initial source; interoperability/validation pending |
| P7 | Browser CSR/WASM app | Static client-side OCR workspace, bounded PDF page OCR, reviewed searchable-PDF export, opt-in Studio storage and PWA shell are implemented; production quality and platform acceptance gates remain open |
| P8 | Packaging, security review, release | Developer-preview Linux x64/arm64 and Windows x64 CLI/MCP, WASM and web preview published; macOS unavailable; production gates remain open |

The docs/ROADMAP.md and docs/TASKS.md remain authoritative.


## Consolidated release direction

P11 core workflows are implemented, including PDF-to-OCR, optional PP-OCRv6 integration, confidence-aware routing and reviewed searchable-PDF export. Release acceptance still requires clean-VM desktop validation, complete GUI packages, native PDFium runtime packaging, Tier-C family-isolated validation/held-out evaluation and exact-source publication checks. Task IDs and acceptance gates are in [P11 OCR application](https://github.com/aliasfoxkde/ClearOCR/blob/main/docs/tasks/P11-ocr-application.md) and the [release handoff](https://github.com/aliasfoxkde/ClearOCR/blob/main/docs/session/RELEASE-PREPARATION-HANDOFF.md).

Do not treat model quantization or P9 image understanding as a release dependency. Medium INT8 remains exploratory; P9 remains post-v1.
