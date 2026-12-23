# Current handoff

## Repository state

- Main branch contains the documentation/governance foundation and the initial implementation merged through PR #5.
- PR #5 implementation merge commit: `9f95d59950d6c6e0c3f6cfb6f33c6a07bbf6a566`.
- PR #5, **Build ClearOCR application foundation, wiki, and project website**, was squash-merged.
- The merged implementation includes the Rust workspace, shared `clearocr-app` service, pure reducer/job lifecycle state, CLI, loopback HTTP API, generated OpenAPI/Swagger UI, MCP stdio adapter, WASM binding, and initial tests.
- Public site source is under `site/`; deployment workflow is `.github/workflows/pages.yml`.
- User-facing wiki source is under `wiki/`.

## Dependency and workflow consolidation — 2026-12-22

- PR #14 was squash-merged as `53d00158c782c0ec72468bfc38102e54fa3097c4`. It upgrades `utoipa` and `utoipa-swagger-ui` together (v6/v10), moves direct `base64` to v0.23, and declares Rust 1.88. The coordinated update avoids resolving incompatible `utoipa` 5.x and 6.x API types in the server.
- PR #15 was squash-merged as `7f9a89b5cc3af8a38f19b486611645e6bfabe0f9`. It updates the pinned checkout action to v7.0.1 and the Pages actions to configure-pages v6, upload-pages-artifact v5, and deploy-pages v5.
- Dependabot PRs #7–#13 were closed as superseded by the two consolidated PRs. There are no open PRs at the latest repository check.
- The latest main-branch Rust CI run has Linux and WASM successful; Windows is still running and macOS is queued. Do not mark M1 validated until every required job completes successfully.
- The latest Pages deployment attempt still fails in `actions/configure-pages` because the repository has no Pages site configured. An admin must set Settings → Pages → Build and deployment → Source to GitHub Actions.

## Validation status

Post-merge GitHub Actions runs have been queued. Do not treat the implementation as fully validated until the main-branch Rust CI and Pages workflow complete.

On the preceding implementation commit, formatting, Clippy, and the WASM compile check passed on Linux/Windows and WASM. The workspace test run exposed two test issues, now corrected in the merged head:
- The MCP malformed-image test supplied invalid base64, which correctly exercises JSON-RPC invalid-params rather than a tool execution error. It now supplies valid base64 encoding of malformed image bytes.
- The MCP stdio process test did not close the child stdin pipe before waiting for process exit. It now explicitly drops stdin.

The final merged commit still needs a complete successful post-merge CI run covering Linux, Windows, macOS, workspace tests, docs, and WASM.

## Website and GitHub Pages

- Static landing page: `site/index.html`.
- Responsive styles and favicon: `site/assets/`.
- Documentation hub: `site/docs/`.
- `site/app/` is an explicit coming-soon placeholder, not a working OCR app.
- Pages workflow deploys the `site/` directory on pushes to main.
- Repository settings currently report Pages disabled. A repository admin must select **Settings → Pages → Build and deployment → Source → GitHub Actions**. See [GitHub's Pages workflow setup](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site).

## Wiki

The wiki content is maintained in `wiki/` with Home, Sidebar, Getting Started, Supported Inputs and Limits, Architecture, CLI/HTTP, MCP, Privacy/Security, and Development/Roadmap pages.

The repository has Wiki enabled, but the separate `ClearOCR.wiki` repository currently returns 404 and is not available for direct page publishing through the connected GitHub tools. Once the first GitHub Wiki page is saved and the wiki repository exists, mirror these source pages into it. Do not claim the GitHub Wiki tab is populated yet.

## Immediate follow-up

1. Confirm the post-merge main CI matrix is green; fix any new failures on a focused branch.
2. Enable GitHub Pages with GitHub Actions as the source and verify the published site and `/app/` placeholder.
3. Initialize/verify the separate GitHub Wiki repository, then mirror the maintained `wiki/` pages and sidebar.
4. Run a real MCP client handshake and tool call; verify the running HTTP API, generated OpenAPI JSON, and Swagger UI.
5. Review image decoding limits, CLI file handling, and MCP framing for resource exhaustion.
6. Keep the recognizer labeled experimental until a licensed real-image corpus supports quality claims.

## Scope boundaries

ONNX inference, model distribution, robust document processing, production browser worker/offline support, mobile validation, authentication for non-loopback API deployments, and release packaging remain unimplemented.

## PaddleOCR integration research — 2026-12-23 (complete)

Branch `research/paddleocr-ecosystem-enhancements` contains complete PP-OCRv6 neural inference research:

- **Phase 1 complete:** Native Rust ONNX Runtime integration in `crates/clearocr-model/src/inference.rs`
  - PP-OCRv6 detection + recognition pipeline
  - DB postprocessing (contour detection, polygon extraction)
  - CTC decoding for recognition
  - Integration tests (skip when models not available)
  
- **Phase 2 complete:** PaddleOCR.js browser integration validated
  - Custom Hugging Face ONNX archives tested successfully
  - WASM backend functional; WebGPU not available in headless Chromium
  - Bundle size: 31.2 MB (det 9.9 MB + rec 21.2 MB)
  - Latency: ~2384ms total, ~3x slower than native
  - Worker mode tested; caching strategies documented

- **Phase 3 complete:** Model acquisition with checksum verification in `crates/clearocr-model/src/acquisition.rs`
  - Model manifest with URLs
  - SHA256 verification
  - Note: `download_file` is placeholder; needs production HTTP client

- **Phase 4 complete:** Benchmarks, ADR, and documentation
  - Comprehensive benchmarks: Tiny (6.3 MB), Small (31.1 MB), Medium (138.6 MB), OCRia-nano (12.4 MB)
  - PP-OCRv6 Small recommended: 100% exact-line accuracy, 0% CER/WER on synthetic corpus
  - ADR-0005 created: `docs/decisions/ADR-0005-paddleocr-integration.md`
  - Benchmark report: `experiments/paddleocr/BENCHMARK_REPORT.md`
  - Detailed benchmarks: `experiments/paddleocr/docs/BENCHMARKS.md`

**Dependencies added:**
- `ort` 2.0.0-rc.15 with `load-dynamic` and `ndarray` features
- `ndarray` 0.17
- `sha2` 0.10
- `image` workspace dependency

**Validation status:**
- Code compiles successfully
- All tests pass (6 lib tests, 2 integration tests)
- Integration tests require `CLEAROCR_TEST_MODELS` and `ONNXRUNTIME_LIB` environment variables
- Browser integration tested with PaddleOCR.js 0.4.2 and ONNX Runtime Web 1.31.1
- Benchmarks completed across 11 slices, 14 documents

**Research conclusion:**
PP-OCRv6 Small is recommended as the optional neural OCR backend. It provides perfect accuracy on the synthetic corpus with acceptable footprint (31.1 MB) and performance (native ~778ms, browser ~2384ms). The research phase is complete; production integration decision pending real-world corpus validation.

**Next steps:**
1. Validate on real-world corpora with licensed test images
2. Decide on production integration vs research-only status
3. Implement production integration into `clearocr-app` service if approved
4. Evaluate model quantization (INT8, FP16) for reduced footprint
