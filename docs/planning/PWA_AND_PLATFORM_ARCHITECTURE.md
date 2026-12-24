# ClearOCR PWA and cross-platform architecture

**Status:** Proposed P11 architecture. **Targets:** Web/PWA, Windows x64 and Linux x64. macOS deferred.

## Architecture

- clearocr-core owns image limits, input contracts, OCR options/results, geometry and errors.
- clearocr-app owns job orchestration, state transitions and engine selection.
- Engine crates implement a narrow provider contract and return a shared result schema.
- clearocr-wasm exposes a typed browser-safe boundary; it is not a second OCR implementation.
- Native desktop commands call clearocr-app in-process.
- CLI/HTTP/MCP remain separate adapters.
- Browser UI is workflow/presentation, not OCR algorithm code.

## Web stack

Recommended: TypeScript, Vite, lightweight semantic components/web components unless a larger framework proves necessary. Bind existing Rust WASM API through generated wasm-bindgen JS. Run decode/OCR in a worker; evaluate OffscreenCanvas/transferable buffers and provide a tested single-thread fallback. Avoid CDN-only dependencies; pin/self-host after license review.

The current `/app/` route is built from the TypeScript/Vite app under `web/app/`. A bounded PDF.js browser inspection slice is experimental: it can open local files, render a selected page and extract embedded text, but does not hand pages to OCR. WASM OCR integration and PWA behavior remain planned.

## PDF platform adapters

- Browser/PWA: pin and self-host Mozilla PDF.js display API, worker and required support assets. Configure the worker through Vite so it is served under the GitHub Pages subpath. Parse/render off the main thread; virtualize page thumbnails; pass bounded page rasters through the existing WASM OCR adapter.
- Native Windows/Linux: add optional clearocr-pdf over pinned pdfium-render and a pinned PDFium shared library. Package the library with each native release and preserve its license/dependency notices. Do not download PDFium at runtime.
- Keep PDF-specific parser objects out of the shared core result contract. Both paths produce the same normalized page source metadata and reversible raster-pixel-to-PDF-point transform.
- Treat PDFium calls as serialized for one instance; PDFium is not guaranteed thread-safe and pdfium-render serializes calls behind a mutex. Use a bounded renderer worker.
- Embedded PDF text extraction is a distinct page source, separate from OCR. It carries provenance but no fabricated confidence. Mixed PDFs choose per page.
- Never execute PDF actions, fetch linked/remote resources or extract attachments. Prompt for passwords explicitly and retain them only in memory.
- See [PDF support architecture](PDF_SUPPORT_ARCHITECTURE.md) and [research](../knowledge/PDF_SUPPORT_RESEARCH.md).

## PWA shell

Required: manifest.webmanifest, versioned service worker, app-shell precache, HTTPS, correct WASM/worker MIME types, install enhancement, online/offline capability status, update notification and storage/cache controls. Do not replace an active job silently.

Cache app/runtime/model assets only. Never precache user docs or arbitrary cross-origin requests. Cache Storage/IndexedDB are not guaranteed durable or encrypted. OCR is not offline-ready until engine/model assets are cached too.

## Model lifecycle

1. Show exact name/purpose/languages/source/revision/bytes/licence.
2. User confirms download.
3. Fetch pinned revision from approved origin.
4. Stream to temporary storage with byte limit/progress/cancel.
5. Verify SHA-256 and validate config/pair/runtime/shapes.
6. Atomically install and recover from interrupted/corrupt downloads.
7. Include model provenance in results/exports.
8. Provide remove/clear with storage accounting.

No implicit download or online fallback.

## Browser storage/privacy

Memory-only job is default. Optional IndexedDB history only after explicit opt-in and with documented retention. Browser can evict storage; history is not backup. Delete all objects/thumbnails/exports/cache references. Never log document content. Local storage is not a secure vault. Cross-device sync is excluded.

## Mobile

Use file input with capture="environment" as progressive enhancement; keep gallery/file picker fallback. Use getUserMedia only for actual live capture and explicit permission. Paste/share intents are optional. Support 44px controls, safe areas, keyboard-aware editor. Do not require SharedArrayBuffer, WebGPU or filesystem APIs. Validate iOS Safari/PWA, Android Chrome/PWA and desktop Chromium/Firefox/Edge.

## Desktop recommendation

Prototype Tauri 2:
- Reuse TypeScript UI and Rust application service.
- Use narrow commands and explicit native file dialogs.
- Use platform application data dirs.
- Do not expose unauthenticated localhost HTTP merely to connect UI.
- Restrict CSP, navigation, filesystem scope and custom protocol.
- Share schema, exports, engine registry and model manager.

Prove Windows WebView2 and Linux WebKit/GTK prerequisites, updater/signing, CSP and offline installation on clean VMs before adopting. Alternative native GUI is acceptable only if it avoids duplicated OCR workflow logic.

## Release artifact matrix

| Target | Artifacts | Notes |
|---|---|---|
| Web/PWA | GitHub Pages deployment and versioned assets archive | Static app + WASM + worker/runtime |
| WASM | JS glue, wasm, notices, PDF.js display/worker assets and manifest | ABI/schema version and checksum |
| Windows x64 | GUI installer (MSI/EXE), portable ZIP, CLI/server/MCP and PDFium runtime | Native Windows runner; clean install |
| Linux x64 | AppImage and/or DEB, portable TAR.GZ, CLI/server/MCP and PDFium runtime | State runtime dependencies |
| macOS | None | Deferred |

A WASM module alone is not the complete app; a CLI executable is not a desktop GUI. Every binary needs version/tag, source commit, target triple, build workflow, SHA-256, SBOM/licence report, notices, runtime requirements, install/uninstall and smoke-test evidence.

## CI/release

CI runs ubuntu-latest and windows-latest plus separate wasm32-unknown-unknown build/check. macOS is excluded for this release. Run fmt, Clippy, tests, docs, WASM compile; web typecheck/lint/unit/browser tests/build/offline. Build native assets on native runners. Version-tag release workflow generates checksums/SBOM/provenance and uploads release assets. Never publish from an unreviewed PR branch.

## Security

Validate contents/resource limits; restrict paths; bound archive extraction (traversal, symlinks, file count, bytes); strict model schemas; restrictive CSP; treat OCR output/names as untrusted; bound concurrency/request/page count/dimensions/time/memory. HTTP remains loopback-only. Review dependency licenses/advisories and archive SBOM per release.

## Acceptance gates

- **Web/PWA:** installable where supported, offline shell reload, no document egress, worker OCR and PDF parsing/rendering, model lifecycle, deletion tests and browser/mobile matrix.
- **Desktop:** clean install on Windows/Linux, OCR workflow and CLI parity, documented data/model paths, no localhost listener, uninstall behavior.
- **Release:** exact commit passes CI; artifacts/checksums/licenses clear; PDF.js/PDFium notices included; clean-environment PDF/OCR smoke tests; no macOS claim; limitations published.
