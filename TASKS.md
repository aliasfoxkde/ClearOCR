# Task index

## Merged foundation

- [x] Documentation and governance foundation.
- [x] Rust workspace/crates for classical, core, application, model boundary, CLI, HTTP, MCP and WASM.
- [x] Shared application service across CLI, HTTP, MCP and WASM.
- [x] Pure reducer baseline for job lifecycle.
- [x] Experimental Otsu + connected-component + 5×7 OCR with per-glyph abstention.
- [x] CLI JSON, local HTTP, OpenAPI/Swagger UI and MCP stdio baseline.
- [x] Browser WASM binding source.
- [x] Static marketing site, docs hub and wiki source.
- [x] Adapter/input-limit regression tests for CLI, HTTP, MCP and core.

## Productization phase — P11

- [x] APP-001/002 — capability matrix and shared engine/result contracts. APP-001 frozen v1 scope with evidence labels in `docs/planning/APP_CAPABILITY_MATRIX.md`; APP-002 versioned `OcrDocument` contract in `clearocr-core` wired through CLI/HTTP/MCP/WASM with round-trip, invalid-geometry and acceptance tests.
- [x] APP-003/004 — production TypeScript/Vite app build and responsive shell. Verified with locked-dependency typecheck/build and real-browser viewport, keyboard-focus and navigation checks; OCR, PDF and PWA remain disconnected.
- [x] APP-019 — shared multi-page document/page source contract and schema-v1 migration. Raster/PDF transforms and embedded-text provenance are typed and validated; core and downstream adapter tests pass.
- [ ] APP-005/006 — local file intake, queue, preview and image/PDF preparation.
- [ ] APP-007/008 — engine registry and license-cleared OCR engine.
- [ ] APP-009/010/011 — worker, region review/editor and exports.
- [ ] APP-012/013/014 — opt-in local history, PWA/offline and model manager.
- [ ] APP-015/016/017/018 — accessibility/mobile QA, desktop host, Windows/Linux/Web/WASM packaging and release.

See [P11 tasks](docs/tasks/P11-ocr-application.md) and [agent handoff](docs/session/APP-DEVELOPMENT-HANDOFF.md).

### PDF-first release preparation

- [x] Research and architecture decision for PDF.js browser + PDFium native adapters (ADR-0006); implementation remains TODO.
- [ ] APP-020 — self-hosted PDF.js browser/PWA adapter and page virtualization.
- [ ] APP-021 — optional native clearocr-pdf / PDFium adapter and Windows/Linux runtime packaging.
- [ ] APP-022 — explicit embedded-text extraction and per-page OCR policy.
- [ ] APP-023 — searchable PDF export using reviewed text and source-coordinate mapping.
- [ ] Complete remaining P11 tasks per [release preparation plan](docs/planning/RELEASE_PREPARATION_PLAN.md).

See [PDF research](docs/knowledge/PDF_SUPPORT_RESEARCH.md), [PDF architecture](docs/planning/PDF_SUPPORT_ARCHITECTURE.md), [ADR-0006](docs/decisions/ADR-0006-pdf-support-architecture.md) and [release handoff](docs/session/RELEASE-PREPARATION-HANDOFF.md).

## Other tracks

- [ ] P9 — Image understanding: deterministic image diagnostics, optional multi-label classification, user-managed labels, and later layout/region analysis. This is a separate optional capability track and must not block the OCR MVP. See [P9 task specification](docs/tasks/P9-image-understanding.md) and [design plan](docs/planning/IMAGE_UNDERSTANDING.md).

## Proposed research and integration track

- [x] P10 — PaddleOCR integration feasibility: **research phase complete** 2026-12-23. PP-OCRv6 Small recommended (100% exact-line accuracy, 0% CER/WER on synthetic corpus, 31.1 MB footprint). Native Rust ONNX Runtime pipeline implemented; browser PaddleOCR.js integration validated. See [benchmark report](experiments/paddleocr/BENCHMARK_REPORT.md), [detailed benchmarks](experiments/paddleocr/docs/BENCHMARKS.md), and [ADR-0005](docs/decisions/ADR-0005-paddleocr-integration.md). Remaining: validate on real-world corpora with licensed test images, decide on production integration. See [P10 task specification](docs/tasks/P10-paddleocr-integration-spike.md) and [PP-OCRv6 knowledge](docs/knowledge/PP_OCRV6.md).

## Outstanding validation

- [x] Confirm Linux/Windows main CI and WASM jobs complete (main `6375dc8` green: ubuntu, windows, WASM).
- [x] Enable GitHub Pages in repository settings and verify deployment (live at `https://aliasfoxkde.github.io/ClearOCR/`).
- [x] Populate GitHub Wiki from maintained wiki source (all nine pages published and byte-identical to `wiki/`).
- [ ] Complete external MCP SDK interoperability test.
- [ ] Continue decompression-bomb/resource-exhaustion tests beyond current basic limits.
- [ ] Build a licensed real-image OCR corpus.
- [ ] Integrate the existing PP-OCRv6 inference prototype through the shared engine registry only after P10/P11 licence, compatibility and real-world quality gates.
- [ ] Implement PDF ingestion/rendering and page-level orchestration; PDF support is a v1 product requirement, not available in the current build.

P9 image understanding is optional post-MVP. P10 PaddleOCR research is separate. Neither replaces or blocks P11.
