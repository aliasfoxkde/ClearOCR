# ClearOCR Desktop Host

Tauri 2 desktop application prototype for ClearOCR.

## Architecture

- **Host process:** Rust (Tauri 2)
- **UI:** Existing `web/app` TypeScript UI loaded in system WebView
- **Service:** `clearocr-app` Rust crate called in-process via Tauri commands
- **No second OCR implementation:** Desktop host is one more adapter over the shared service boundary

## Platform Support

- **Windows x64:** WebView2 runtime (preinstalled on supported Win10/11)
- **Linux x64:** WebKitGTK
- **macOS:** Out of v1 scope

## Development

The crate is standalone (its own `[workspace]` table) so it pins Tauri 2
versions independently of the core workspace and is not subject to the
workspace-wide `unsafe_code = deny` lint that the Tauri/WebKitGTK dependency
tree does not satisfy.

```bash
cd desktop/src-tauri
cargo check          # compile-check the host + wired clearocr-app service
cargo tauri dev      # run with hot reload (requires the Tauri CLI)
```

## Build

```bash
cd desktop/src-tauri
cargo tauri build    # produces installers (requires the Tauri CLI)
```

`cargo check`/`cargo build` compile the host and the in-process `clearocr-app`
service without the Tauri CLI; the CLI is only needed for `tauri dev`/`tauri
build` (bundling, icons, installers). The `run_ocr` command is wired to
`clearocr_app::OcrService::recognize_document` — the same shared service the
CLI/HTTP/MCP adapters use (no second OCR implementation).

**Build status (2026-12-27):** `cargo check` passes on Linux x64 (webkit2gtk-4.1
+ gtk3 present). The scaffold was migrated from the Tauri 1.x config schema to
Tauri 2 (`frontendDist`, top-level `identifier`, `app.security.csp`,
capabilities-based permissions, RGBA `icons/icon.png`). A placeholder 32×32
RGBA icon is committed; a branded icon set is a packaging follow-up. Clean-VM
rendering parity, WebView2 dependency and updater/signing gates remain open
(see Validation Gates below).

## Constraints

- Narrow Tauri commands only; no generic "run arbitrary JS/Rust" bridge
- Explicit native file dialogs for intake; no silent filesystem scanning
- Platform application data dirs for models/cache; never the repo or temp dirs
- CSP, navigation and custom protocol restricted to the app bundle; no remote content
- Shared schema, exports, engine registry and model manager code paths — desktop-specific forks are prohibited
- Model acquisition stays explicit and checksum-verified (ADR-0003); the desktop host does not auto-download models

## Validation Gates (before adoption)

1. **WebKitGTK rendering parity:** Prove on two clean Linux distributions (e.g. Fedora + Debian/Ubuntu)
2. **WebView2 runtime dependency:** Document on clean Windows VMs
3. **Updater/signing:** Validate update flow, artifact signing and rollback on clean VMs
4. **Offline installation:** Installers must work with no network
5. **Tauri 2 maturity:** Pin exact Tauri 2.x version in lockfile; track security advisories

## References

- [ADR-0007 Desktop Host Selection](../docs/decisions/ADR-0007-desktop-host-selection.md)
- [PWA/Platform Architecture](../docs/planning/PWA_AND_PLATFORM_ARCHITECTURE.md)
- [Tauri 2 Documentation](https://tauri.app/)
