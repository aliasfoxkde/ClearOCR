# P7 — Browser CSR/WASM Application

## WEB-001 — WASM boundary and worker
- Priority: P1 · Complexity: M · Dependencies: API-001
- Decide which core logic compiles to WASM and whether image decoding remains in browser; run CPU-bound work in a worker; support cancellation and progress.
- Acceptance: UI remains responsive during large inputs; bounded memory.

## WEB-002 — User workflow
- Priority: P1 · Complexity: L · Dependencies: WEB-001
- Implement import, preview, progress, text/region output, copy/export, error and uncertainty states; preserve user control over fallback.
- Acceptance: accessible keyboard flow and end-to-end browser tests.

## WEB-003 — Explicit model management
- Priority: P1 · Complexity: M · Dependencies: MOD-005
- Download only after explicit action; show size/license/hash/status; manage storage and remove weights.
- Acceptance: network audit proves no hidden model fetch.

## WEB-004 — Offline and browser compatibility
- Priority: P1 · Complexity: L · Dependencies: WEB-001, WEB-003
- Test current stable Chromium, Firefox and Safari; validate mobile separately; service worker cache versioning; fallback when threads/WebGPU unavailable.
- Acceptance: documented matrix and offline reload test; no platform claim without evidence.
