# ClearOCR

![ClearOCR logo](assets/clearocr-logo.svg)

**Local-first OCR for images and multi-page documents, with a shared Rust engine layer and web/native interfaces.**

> **Implementation status:** Rust application foundation and shared adapters are implemented. The deterministic recognizer is an experimental 5×7 template baseline for clean, high-contrast Latin letters and digits. PP-OCRv6 Small is integrated behind the optional `inference` feature and uses explicit, checksum-verified model acquisition; its production quality gate remains open. The Web app runs the deterministic baseline locally in a WASM worker and supports bounded PDF page OCR and searchable-PDF export. OCR remains experimental, and PDF-to-source mapping and native PDFium packaging have separate acceptance gates.

## Current foundation

- Rust workspace with separate classical OCR, core contracts, shared application service, optional-model boundary, CLI, HTTP, MCP, and WASM crates.
- Shared application service used by the CLI, HTTP, MCP, and WASM adapters; transport adapters do not own OCR policy.
- Small pure reducer for job lifecycle transitions, with explicit invalid-transition behavior.
- Bounded image decoding and explicit recognition abstention.
- CLI for local image files and JSON output.
- Optional loopback HTTP API. Generated OpenAPI 3.1 JSON and interactive Swagger UI are exposed by the server.
- Initial MCP stdio server with an OCR tool and a capabilities resource.
- Browser interface and WASM binding using the shared application service.
- Optional PP-OCRv6 Small ONNX detector/recognizer integrated with the shared engine registry behind `inference`; explicit checksum-verified CLI model acquisition (`clearocr model fetch|status|clear|license`). The neural engine requires locally acquired assets and remains subject to the documented quality gate.
- CI baseline for formatting, Clippy, tests, docs, and WASM compilation.

## Quick start

    cargo test --workspace
    cargo run -p clearocr-cli -- path/to/image.png
    cargo run -p clearocr-cli -- path/to/image.png --json
    cargo run -p clearocr-server

Full CLI reference (flags, exit codes, examples, stdin): [docs/CLI.md](docs/CLI.md).

The HTTP server binds to 127.0.0.1:8787 by default. POST JSON to /v1/ocr with an image_base64 field. Open /docs for interactive API documentation and /api-docs/openapi.json for the generated OpenAPI document.

Run the MCP adapter with cargo run -p clearocr-mcp. It communicates over stdio using JSON-RPC and exposes the ocr_image tool.

## Workspace crates

| Crate | Purpose | Status |
|---|---|---|
| clearocr-classical | Segmentation and deterministic template recognizer | Experimental baseline |
| clearocr-core | Shared domain API and bounded image decoding | Initial implementation |
| clearocr-app | Shared OCR service, engine registry and selective router | Shared adapters; optional PP-OCRv6 provider behind `inference` |
| clearocr-model | Optional neural backend and explicit model acquisition | PP-OCRv6 assets are opt-in and checksum verified |
| clearocr-cli | Command-line interface | Initial implementation |
| clearocr-server | Local HTTP API and generated interactive docs | Initial implementation |
| clearocr-mcp | MCP stdio adapter | Initial implementation; client interoperability pending |
| clearocr-wasm | Browser WebAssembly binding | Initial implementation; browser QA pending |

## Limitations

The classical recognizer uses isolated connected components and a fixed 5x7 template set (upper/lowercase Latin, digits). It does not handle touching glyphs, arbitrary fonts, handwriting, multilingual text, tables, layout understanding, or reliable document segmentation. Similarity scores are not calibrated probabilities. Rejected glyphs are emitted as replacement characters; callers must inspect the accepted flags.

No real-world accuracy or speed claim is made. A licensed representative corpus and CER/WER, exact-line accuracy, false-acceptance, abstention, latency, memory, and artifact-size measurements are required before broadening the supported domain.

## Documentation

- [Public website](https://aliasfoxkde.github.io/ClearOCR/)
- [User-facing wiki source](wiki/Home.md)
- [Project plan and tasks](docs/TASKS.md)
- [Architecture](docs/ARCHITECTURE.md)
- [API documentation](docs/api/README.md)
- [Testing strategy](tests/README.md)
- [Knowledge base](docs/knowledge/README.md)
- [Contribution guide](.github/CONTRIBUTE.md)
- [Third-party and model licensing](docs/THIRD_PARTY_LICENSES.md)

## Product application plan

The responsive TypeScript/Vite app is available at [the app entry point](site/app/index.html). It includes Workspace, Studio, History, Models and Settings views. Studio provides opt-in local Markdown/text editing, filename-derived editable classification, user-authored tags, source/date metadata and revision history in IndexedDB. The Workspace runs experimental deterministic OCR locally with bounded intake, a cancellable WASM worker, source-linked review and text/JSON export. PDF.js supports bounded page rendering, embedded-text extraction and per-page OCR routing; searchable-PDF export preserves page artwork and adds a reviewed text layer. PDFium native packaging and clean-platform acceptance remain open. PWA cache and update behavior is implemented, while platform install behavior and OCR job/result history remain incomplete.

## Productivity workbench expansion

P12/P13 remain proposed post-P11 work. The product direction, Web/Local boundary, document IR, capability matrix and validation protocol are tracked separately from the frozen v1 capability contract.

- [Productivity workbench plan](docs/planning/PRODUCTIVITY_WORKBENCH.md)
- [Structured document IR and extraction](docs/planning/DOCUMENT_IR_AND_EXTRACTION.md)
- [Static Web vs Local automation](docs/planning/WEB_AND_LOCAL_AUTOMATION.md)
- [Productivity capability matrix](docs/planning/PRODUCTIVITY_CAPABILITY_MATRIX.md)
- [Productivity validation plan](docs/planning/PRODUCTIVITY_VALIDATION.md)
- [P12/P13 atomic task specification](docs/tasks/P12-P13-productivity.md)
- [Current workbench handoff](docs/session/PRODUCTIVITY-WORKBENCH-HANDOFF.md)

Preview package contents and platform availability are listed in [release capabilities](docs/RELEASE_ARTIFACTS.md) and the [GitHub Releases page](https://github.com/aliasfoxkde/ClearOCR/releases).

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

## License

Application code is MIT licensed. Model artifacts, datasets, fonts, and third-party dependencies retain their own licenses. See docs/THIRD_PARTY_LICENSES.md.
