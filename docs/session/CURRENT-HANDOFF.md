# Current handoff

## Repository state

- Main branch contains the documentation/governance foundation and the initial implementation merged through PR #5.
- Current main commit at this handoff: `9f95d59950d6c6e0c3f6cfb6f33c6a07bbf6a566`.
- PR #5, **Build ClearOCR application foundation, wiki, and project website**, was squash-merged.
- The merged implementation includes the Rust workspace, shared `clearocr-app` service, pure reducer/job lifecycle state, CLI, loopback HTTP API, generated OpenAPI/Swagger UI, MCP stdio adapter, WASM binding, and initial tests.
- Public site source is under `site/`; deployment workflow is `.github/workflows/pages.yml`.
- User-facing wiki source is under `wiki/`.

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
