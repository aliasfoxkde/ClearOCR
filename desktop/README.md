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

```bash
cd desktop/src-tauri
cargo tauri dev
```

## Build

```bash
cd desktop/src-tauri
cargo tauri build
```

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
