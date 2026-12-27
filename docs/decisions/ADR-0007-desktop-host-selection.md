# ADR-0007 — Desktop Host Selection

- **Status:** Accepted (decision); prototype and clean-VM validation pending
- **Date:** 2026-12-25
- **Related:** P11, APP-016/017/018; [ADR-0002 Rust core](ADR-0002-rust-core.md); [PWA/platform architecture](../planning/PWA_AND_PLATFORM_ARCHITECTURE.md)

## Context

ClearOCR ships a browser/PWA app today. The product specification calls for Windows x64 and Linux x64 desktop artifacts (APP-017) with no macOS artifacts in v1. A desktop host must reuse the existing TypeScript UI and the shared Rust `clearocr-app` service without creating a second OCR implementation, must preserve the local-only/no-telemetry constraints, and must support native file dialogs, bounded filesystem access and an updater.

The platform architecture document already recommends prototyping Tauri 2 and lists the prerequisites that must be proven on clean VMs before adoption.

## Options considered

| Option | UI reuse | Service reuse | Footprint | Risk |
|---|---|---|---|---|
| **Tauri 2** | Existing `web/app` TypeScript UI unchanged | `clearocr-app` called in-process via Tauri commands | Small (system WebView) | WebKitGTK rendering differences; WebView2 runtime dependency |
| Electron | Existing UI unchanged | Node.js sidecar or Rust via NAPI — extra bridge | Large (bundled Chromium, ~150 MB+) | Contradicts Rust-first (ADR-0002); heavier; Node backend duplicates service surface |
| PWA only | Current app | WASM binding | None (browser) | No native dialogs, no PDFium native path, no filesystem scope, install limited by browser |
| Neutralino/others | Existing UI | JS backend | Small | Immature ecosystem, weak Rust integration, maintenance risk |

## Decision

**Tauri 2 is the selected desktop host**, subject to the clean-VM validation gates below. Rationale:

1. **No second OCR implementation.** Tauri commands call the same `clearocr-app` Rust service in-process (ADR-0002). The CLI, HTTP, MCP and WASM adapters already prove the service boundary; the desktop host is one more adapter, not a new engine path.
2. **UI reuse without duplication.** The existing `web/app` TypeScript UI loads in the system WebView unchanged. No React/Electron rewrite, no second component tree.
3. **Rust-first alignment.** The host process is Rust; PDFium (`clearocr-pdf`), model acquisition and the engine registry are already Rust crates reachable from Tauri commands.
4. **Platform coverage matches scope.** WebView2 on Windows x64 (preinstalled on supported Win10/11), WebKitGTK on Linux x64. macOS is out of v1 scope, so WebKit on macOS is not a factor.
5. **Native capabilities via first-party plugins.** `tauri-plugin-dialog` (file dialogs), `tauri-plugin-fs` (scoped filesystem), `tauri-plugin-updater` (signed updates). No unauthenticated localhost HTTP listener is introduced; UI↔service communication uses Tauri IPC only.
6. **Footprint.** System WebView keeps installers small versus bundling Chromium.

## Constraints carried into implementation

- Narrow Tauri commands only; no generic "run arbitrary JS/Rust" bridge.
- Explicit native file dialogs for intake; no silent filesystem scanning.
- Platform application data dirs for models/cache; never the repo or temp dirs.
- CSP, navigation and custom protocol restricted to the app bundle; no remote content.
- Shared schema, exports, engine registry and model manager code paths — desktop-specific forks are prohibited.
- Model acquisition stays explicit and checksum-verified (ADR-0003); the desktop host does not auto-download models.

## Risks and open validation gates (before adoption)

1. **WebKitGTK rendering parity.** The app uses `OffscreenCanvas`, `createImageBitmap`, canvas `convertToBlob` and CSS grid. WebKitGTK supports these in principle, but rendering/behavior differences from Chromium must be proven on two clean Linux distributions (e.g. Fedora + Debian/Ubuntu) before the Linux artifact ships.
2. **WebView2 runtime dependency.** Windows artifacts must document the WebView2 runtime requirement and the evergreen bootstrapper behavior on clean Windows VMs.
3. **Updater/signing.** Update flow, artifact signing and rollback must be validated on clean Windows and Linux VMs.
4. **Offline installation.** Installers must work with no network; model download remains a separate explicit user action.
5. **Tauri 2 maturity.** Pin an exact Tauri 2.x version in the lockfile; track security advisories.

None of these gates is passable in the current environment (no Windows VM, no second Linux distribution, no GUI test infrastructure). They are recorded as explicit prerequisites for APP-017 packaging, not as completed evidence.

## Consequences

- APP-016 prototype: scaffold a Tauri 2 crate (`clearocr-desktop`) reusing `web/app` and `clearocr-app`; validate on clean VMs per the gates above.
- APP-017 packaging consumes the validated desktop host; artifacts attach to versioned GitHub Releases.
- If any gate fails (e.g. WebKitGTK cannot run the OCR workflow), the fallback is PWA-only desktop usage with the native CLI as the power-user path — recorded here so the decision is reversible with evidence.

## Change log

- 2026-12-25: Initial decision record. Tauri 2 selected; prototype and clean-VM validation gates open.
