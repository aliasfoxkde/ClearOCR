# ClearOCR release artifacts

ClearOCR currently ships developer-preview binaries and a static web preview. These files are not a production OCR suite.

## Rust binaries

The Windows and Linux command-line packages contain `clearocr` and `clearocr-mcp` executables for the listed architecture. The release workflow also attempts macOS x64 and arm64 builds; publish availability depends on GitHub assigning Apple runners. The MCP process uses stdio and the same shared deterministic OCR service as the CLI. Both have a deliberately narrow experimental recognition scope: clean, high-contrast printed Latin letters (upper and lower case) and digits. Scores are not calibrated probabilities, and uncertain output requires review.

The browser preview is distributed separately. It currently supports local PDF inspection, the opt-in Studio library for Markdown/text editing, metadata, tags and revisions, and experimental on-device raster OCR (queue, WASM worker, review overlay, export; since PR #42). The WASM package exposes the shared experimental OCR service to JavaScript and is wired into the web app worker.

## Not included

- A native desktop GUI or installer. Windows/macOS/Linux packages are command-line and MCP tools.
- AI model weights or automatic model acquisition.
- PDFium binaries. Native PDFium integration requires a separately supplied, version-matched runtime; this preview release does not claim native PDF support.
- Apple code signing or notarization. A macOS package is not available unless its release build completes.

## Integrity

Each release contains SHA-256 checksums, CycloneDX SBOMs for the Rust and web dependency sets, and GitHub artifact provenance attestations. Verify downloaded files against `SHA256SUMS`. Attestations bind the files to the tagged source and GitHub Actions workflow; they do not establish OCR quality.

## MCP setup

Point an MCP host at the extracted `clearocr-mcp` executable using its stdio transport. The server does not download models or call a remote inference service. See the repository README for current protocol and recognition limits.
