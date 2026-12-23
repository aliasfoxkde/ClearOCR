# Task index

## Implemented source baseline (validation pending)

- [x] Documentation and governance foundation merged to main.
- [x] Rust workspace and crate boundaries for classical, core, application, model boundary, CLI, HTTP, MCP, and WASM.
- [x] Shared application service used by the command-line, HTTP, MCP, and WASM adapters.
- [x] Pure reducer baseline for job lifecycle transitions, including invalid-transition tests.
- [x] Experimental Otsu + connected-component + 5x7 template OCR path with per-glyph abstention.
- [x] CLI JSON output and local HTTP OCR endpoint.
- [x] MCP stdio tool and capability resource baseline.
- [x] Runtime-generated OpenAPI document and Swagger UI route.
- [x] Unit and initial adapter integration test sources.
- [x] Browser WASM binding source; complete browser OCR UI remains unimplemented.
- [x] Responsive GitHub Pages landing page, documentation hub, favicon, and deployment workflow source.
- [x] User-facing wiki source and sidebar under `wiki/`.

## Outstanding validation and implementation

- [ ] Confirm post-merge Linux, Windows, macOS, workspace tests, Clippy, docs, and WASM CI all pass on main.
- [ ] Enable GitHub Pages in repository settings with GitHub Actions as the source and verify the deployed site.
- [ ] Initialize/verify the separate GitHub Wiki repository and mirror the maintained `wiki/` pages into the Wiki tab.
- [ ] Verify utoipa/Swagger UI dependency and generated schema against the live API.
- [ ] Add full HTTP success/error contract tests, CLI exit-code/output tests, and MCP protocol client interoperability.
- [ ] Add explicit MCP oversized-frame and malformed-protocol tests.
- [ ] Harden image decoding against decompression bombs and resource exhaustion.
- [ ] Add cancellation/effect execution only when asynchronous pipeline stages exist.
- [ ] Improve segmentation for detached marks, punctuation, touching glyphs, and line layouts.
- [ ] Build a licensed real-image corpus and report CER/WER, false acceptance, abstention, and latency.
- [ ] Implement optional ONNX inference only after model component licensing and runtime verification.
- [ ] Complete browser offline, worker, cancellation, and desktop/mobile testing.
- [ ] Complete packaging, SBOM, security review, platform matrix, and release.

## Proposed post-MVP extension

- [ ] P9 — Image understanding: deterministic image diagnostics, optional multi-label classification, user-managed labels, and later layout/region analysis. This is a separate optional capability track and must not block the OCR MVP. See [P9 task specification](docs/tasks/P9-image-understanding.md) and [design plan](docs/planning/IMAGE_UNDERSTANDING.md).
## Proposed research and integration track

- [x] P10 — PaddleOCR integration feasibility: **research phase complete** 2026-12-23. PP-OCRv6 Small recommended (100% exact-line accuracy, 0% CER/WER on synthetic corpus, 31.1 MB footprint). Native Rust ONNX Runtime pipeline implemented; browser PaddleOCR.js integration validated. See [benchmark report](experiments/paddleocr/BENCHMARK_REPORT.md), [detailed benchmarks](experiments/paddleocr/docs/BENCHMARKS.md), and [ADR-0005](docs/decisions/ADR-0005-paddleocr-integration.md). Remaining: validate on real-world corpora with licensed test images, decide on production integration. See [P10 task specification](docs/tasks/P10-paddleocr-integration-spike.md) and [PP-OCRv6 knowledge](docs/knowledge/PP_OCRV6.md).

See [phase task files](docs/tasks/README.md). A task is complete only when its acceptance evidence exists.
