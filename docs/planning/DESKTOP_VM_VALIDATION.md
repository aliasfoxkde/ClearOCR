# Desktop Host (APP-016) — Clean-VM Validation Runbook

**Status:** Actionable runbook; execution requires VM/GUI infrastructure not available in the development environment.
**Scope:** the Tauri 2 desktop host in `desktop/src-tauri/` (ADR-0007). The prototype compiles and reuses the shared `clearocr-app` service; the gates below are the remaining acceptance criteria before the desktop host ships.
**Decision source:** [ADR-0007 Desktop Host Selection](../decisions/ADR-0007-desktop-host-selection.md).

## Current state

- `cargo check` passes on Linux x64 (webkit2gtk-4.1 + gtk3 present), exit 0.
- `run_ocr` is wired to `clearocr_app::OcrService::recognize_document` — the same shared service as the CLI/HTTP/MCP adapters (no second OCR implementation).
- Config migrated to Tauri 2: top-level `identifier`/`version`/`productName`, `app.security.csp`, `frontendDist`, capabilities-based permissions.
- `Cargo.lock` pins Tauri 2.13.1.
- **Host-local build evidence (2026-12-28):** on Debian 13 x86_64 (WebKitGTK 2.54.0, GTK 3.24.49), managed offline `cargo check --manifest-path desktop/src-tauri/Cargo.toml` and `cargo build --manifest-path desktop/src-tauri/Cargo.toml` pass. The tracked desktop lockfile was refreshed to include the shared application service's current dependency graph while retaining Tauri 2.13.1. These checks do not cover GUI launch, rendering parity, installers or clean-VM gates.
- Icon is a placeholder 32×32 RGBA; a branded icon set is a packaging follow-up.

## Gate 1 — WebKitGTK rendering parity (two clean Linux distributions)

Prove the TypeScript UI (`web/app/`) renders and runs identically under WebKitGTK on two clean distributions. Recommended: **Fedora** (latest) and **Debian/Ubuntu** (LTS).

On each clean VM:

1. Install the runtime deps declared in `tauri.conf.json` (`libwebkit2gtk-4.1-0`, `libgtk-3-0`) plus the build deps.
2. Build the frontend: `cd web/app && npm ci && npm run build`.
3. Build the host: `cd desktop/src-tauri && cargo tauri build` (requires the Tauri CLI).
4. Launch the built binary and verify:
   - [ ] The app window opens and the UI renders without layout drift vs the browser build.
   - [ ] The OCR worker runs end to end (queue → WASM worker → review overlay → export) on a synthetic fixture.
   - [ ] `OffscreenCanvas`/canvas paths behave identically to the browser build (the PWA parity concern from ADR-0007).
   - [ ] No console errors attributable to WebKitGTK.
5. Record the distro version, WebKitGTK version and a screenshot per distro.

**Pass:** identical functional behavior on both distros; any divergence documented and resolved.

## Gate 2 — WebView2 runtime dependency (clean Windows VM)

Prove the Windows build runs on a clean Windows 10/11 VM.

1. On a clean Windows VM, install the built MSI/NSIS installer.
2. Verify WebView2 runtime is present (preinstalled on supported Win10/11) or the installer bundles/ bootstraps it.
3. Launch and verify the same functional checks as Gate 1 step 4.
4. Record the Windows version and WebView2 runtime version.

**Pass:** app runs on a clean VM with no manual runtime installation beyond the documented dependency.

## Gate 3 — Updater / signing / rollback

Validate the update flow on clean VMs.

- [ ] Artifact signing configured and verified (Windows: Authenticode; Linux: package signing where applicable).
- [ ] Update flow: an older installed version updates to a newer build.
- [ ] Rollback: a failed/bad update reverts to the previous version.
- [ ] Update checks are explicit and local-only by default (no silent telemetry/phone-home).

**Pass:** sign → update → rollback all verified on a clean VM.

## Gate 4 — Offline installation

Installers must work with no network.

- [ ] Install the package on a VM with networking disabled.
- [ ] Launch and run OCR on a local fixture with no network.
- [ ] Confirm no runtime download is attempted (model acquisition stays explicit; the desktop host does not auto-download models).

**Pass:** full install + OCR works offline.

## Gate 5 — Native-vs-CLI parity and no localhost listener

- [ ] `run_ocr` output matches the CLI `clearocr` output for the same input (same shared service, same contract).
- [ ] The desktop host opens **no** localhost HTTP listener (unlike the server adapter); verify no port is bound.
- [ ] Filesystem scope is restricted to `$APPDATA` (capabilities `default.json`); no silent filesystem scanning.
- [ ] CSP (`default-src 'self'; script-src 'self'`) blocks remote content; verify no remote requests.

**Pass:** parity confirmed, no listener, scope and CSP enforced.

## Gate 6 — Tauri 2 maturity

- [ ] Exact Tauri 2.x version pinned in `Cargo.lock` (currently 2.13.1).
- [ ] Security advisories tracked for the pinned Tauri/WebKitGTK/WebView2 versions.
- [ ] Re-run `cargo audit` / `cargo deny` against the desktop dependency tree.

## Execution order

Gates 1–2 (rendering parity) are the prerequisite for APP-017 GUI installers (Windows installer + portable ZIP, Linux AppImage). Gates 3–6 can proceed in parallel once a build exists. Record results (distro/OS versions, screenshots, pass/fail) in the P11 task file APP-016 evidence.

## What this unblocks

Closing Gates 1–2 unblocks **APP-017** GUI installer builds (Windows GUI installer + portable ZIP, Linux GUI AppImage). The Linux CLI `.deb` already ships (APP-017 partial).
