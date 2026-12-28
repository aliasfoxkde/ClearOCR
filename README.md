# ClearOCR

![ClearOCR logo](assets/clearocr-logo.svg)

**Local-first OCR for images and multi-page documents, with a shared Rust engine layer and web/native interfaces.**

> **Implementation status:** Rust application foundation and shared adapters are implemented. The deterministic recognizer is an experimental 5x7 template baseline for clean, high-contrast uppercase Latin and digits. The Web app can run this baseline locally in a WASM worker, including bounded rasterized PDF page selections, but it is not representative-quality production OCR. PDF results currently use raster-pixel geometry and are not mapped back to PDF points. A PP-OCRv6 Small ONNX inference prototype exists in `clearocr-model`; it is not connected to `clearocr-app` or approved for production. The opt-in Markdown document library remains separate from OCR.

## Current foundation

- Rust workspace with separate classical OCR, core contracts, shared application service, optional-model boundary, CLI, HTTP, MCP, and WASM crates.
- Shared application service used by the CLI, HTTP, MCP, and WASM adapters; transport adapters do not own OCR policy.
- Small pure reducer for job lifecycle transitions, with explicit invalid-transition behavior.
- Bounded image decoding and explicit recognition abstention.
- CLI for local image files and JSON output.
- Optional loopback HTTP API. Generated OpenAPI 3.1 JSON and interactive Swagger UI are exposed by the server.
- Initial MCP stdio server with an OCR tool and a capabilities resource.
- Browser interface and WASM binding using the shared application service.
- Experimental PP-OCRv6 Small native ONNX detector/recognizer prototype, pinned model manifest and local SHA-256 verification primitives; model download transport and application engine integration remain outstanding.
- CI baseline for formatting, Clippy, tests, docs, and WASM compilation.

## Quick start

    cargo test --workspace
    cargo run -p clearocr-cli -- path/to/image.png
    cargo run -p clearocr-cli -- path/to/image.png --json
    cargo run -p clearocr-server

The HTTP server binds to 127.0.0.1:8787 by default. POST JSON to /v1/ocr with an image_base64 field. Open /docs for interactive API documentation and /api-docs/openapi.json for the generated OpenAPI document.

Run the MCP adapter with cargo run -p clearocr-mcp. It communicates over stdio using JSON-RPC and exposes the ocr_image tool.

## Workspace crates

| Crate | Purpose | Status |
|---|---|---|
| clearocr-classical | Segmentation and deterministic template recognizer | Experimental baseline |
| clearocr-core | Shared domain API and bounded image decoding | Initial implementation |
| clearocr-app | Shared OCR service, engine registry and reducer-based job state | Initial implementation |
| clearocr-model | Optional neural backend | PP-OCRv6 inference prototype; not integrated into clearocr-app |
| clearocr-cli | Command-line interface | Initial implementation |
| clearocr-server | Local HTTP API and generated interactive docs | Initial implementation |
| clearocr-mcp | MCP stdio adapter | Initial implementation; client interoperability pending |
| clearocr-wasm | Browser WebAssembly binding | Experimental deterministic raster path exercised in Chromium through the shared application service |

## Limitations

The classical recognizer uses isolated connected components and a fixed 5x7 uppercase/digit template set. It does not handle touching glyphs, detached punctuation, lowercase distinctions, arbitrary fonts, handwriting, multilingual text, tables, layout understanding, or reliable document segmentation. Similarity scores are not calibrated probabilities. Rejected glyphs are emitted as replacement characters; callers must inspect the accepted flags.

No real-world accuracy or speed claim is made. A licensed representative corpus and CER/WER, exact-line accuracy, false-acceptance, abstention, latency, memory, and artifact-size measurements are required before broadening the supported domain.

## Documentation

- [Public website](https://aliasfoxkde.github.io/ClearOCR/)
- [User-facing wiki source](wiki/Home.md)
- [Project plan and tasks](TASKS.md)
- [Architecture](docs/ARCHITECTURE.md)
- [API documentation](docs/api/README.md)
- [Testing strategy](tests/README.md)
- [Knowledge base](docs/knowledge/README.md)
- [Contribution guide](CONTRIBUTE.md)
- [Third-party and model licensing](THIRD_PARTY_LICENSES.md)

## Product application plan

The responsive TypeScript/Vite app is available at [the app entry point](site/app/index.html). It includes Workspace, Documents, History, Models and Settings views. The Workspace runs the experimental deterministic baseline on queued raster images and bounded rasterized PDF page selections in a browser worker; users can review line regions, edit text while retaining raw OCR, and copy or download TXT/versioned JSON. Results remain in the current session. PDF-point mapping, full mixed-page routing and production PDF acceptance remain incomplete. Its opt-in local library stores user-authored/imported Markdown and revision history in IndexedDB and can classify text documents from their filenames. Image/PDF source references store filenames only. A static app shell and local OCR/PDF assets can reload offline after their first online visit; mobile installation/update lifecycle and OCR job/result history remain incomplete.

- [Application product specification](docs/planning/APP_PRODUCT_SPEC.md)
- [UX and interaction design](docs/planning/APP_UX_AND_INTERACTION.md)
- [PWA and cross-platform architecture](docs/planning/PWA_AND_PLATFORM_ARCHITECTURE.md)
- [P11 implementation tasks](docs/tasks/P11-ocr-application.md)
- [Release/PDF implementation handoff](docs/session/RELEASE-PREPARATION-HANDOFF.md)
- [PDF support architecture](docs/planning/PDF_SUPPORT_ARCHITECTURE.md)
- [PDF research](docs/knowledge/PDF_SUPPORT_RESEARCH.md)
- [OCR engine candidate research](docs/knowledge/OCR_ENGINE_CANDIDATES.md)
- [OCR pipeline and confidence routing](docs/planning/OCR_PIPELINE_AND_ROUTING.md)
- [OCR corpus and benchmark plan](docs/planning/OCR_CORPUS_AND_BENCHMARK_PLAN.md)
- [Release preparation plan](docs/planning/RELEASE_PREPARATION_PLAN.md)
- [Agent handoff](docs/session/APP-DEVELOPMENT-HANDOFF.md)
- [Product UI reference](docs/design/clearocr-product-reference.svg)

## Productivity workbench expansion (proposed)

The next product expansion is planned around review productivity, structured document extraction, portable profiles, local search and optional installed automation. P11 remains the active release-critical workstream; these plans do not claim implementation availability.

- [Productivity workbench plan](docs/planning/PRODUCTIVITY_WORKBENCH.md)
- [Structured document IR and extraction](docs/planning/DOCUMENT_IR_AND_EXTRACTION.md)
- [Static Web vs Local automation architecture](docs/planning/WEB_AND_LOCAL_AUTOMATION.md)
- [Proposed productivity capability matrix](docs/planning/PRODUCTIVITY_CAPABILITY_MATRIX.md)
- [Productivity validation plan](docs/planning/PRODUCTIVITY_VALIDATION.md)
- [Productivity research: MinerU, Docling and related projects](docs/knowledge/PRODUCTIVITY_RESEARCH.md)
- [P12/P13 atomic tasks](docs/tasks/P12-P13-productivity.md)
- [Productivity workbench handoff](docs/session/PRODUCTIVITY-WORKBENCH-HANDOFF.md)

## License

Application code is MIT licensed. Model artifacts, datasets, fonts, and third-party dependencies retain their own licenses. See THIRD_PARTY_LICENSES.md.
