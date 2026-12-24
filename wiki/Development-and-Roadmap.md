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
| P7 | Browser CSR/WASM app | WASM package and developer-preview Studio/PDF inspector are published; OCR workflow and PWA remain incomplete |
| P8 | Packaging, security review, release | Developer-preview Linux x64/arm64 and Windows x64 CLI/MCP, WASM and web preview published; macOS unavailable; production gates remain open |

The root ROADMAP.md and TASKS.md remain authoritative.


## Consolidated release direction

The active release branch covers a functional web app, first-class multi-page PDF, deterministic fast path, pure-Rust OCR candidate selection, confidence-gated routing, reviewed results, searchable PDF export, Windows/Linux packages, refreshed website/docs, GitHub Pages deployment and Wiki sync. Task IDs, acceptance gates and agent instructions are in `docs/tasks/P11-ocr-application.md` and `docs/session/RELEASE-PREPARATION-HANDOFF.md`.

Do not treat model quantization or P9 image understanding as a release dependency. Medium INT8 remains exploratory; P9 remains post-v1.
