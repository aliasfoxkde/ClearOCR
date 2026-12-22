# P1 — Runnable Rust Workspace

## WS-001 — Create minimal Cargo workspace
- Priority: P0 · Complexity: M · Dependencies: FND-001
- Files: `Cargo.toml`, `rust-toolchain.toml`, crate manifests
- Steps: create workspace with only necessary members; use resolver 2; centralize shared dependency versions; define MSRV after dependency audit; avoid speculative crates.
- Acceptance: clean `cargo metadata`, `cargo check --workspace`, `cargo test --workspace`.

## WS-002 — Add core contracts
- Priority: P1 · Complexity: M · Dependencies: WS-001
- Files: `crates/clearocr-core/src/{lib,error,config,result}.rs`
- Steps: define typed errors; request/options; document/region/text result structures; diagnostics and fallback reason enum; avoid coupling to runtime.
- Acceptance: serialization/API contract tests; no image decoding or inference in core types.

## WS-003 — CI and local developer gates
- Priority: P1 · Complexity: M · Dependencies: WS-001
- Files: `.github/workflows/ci.yml`, `AGENTS.md`, `docs/standards/DEVELOPMENT.md`
- Steps: add fmt/check/test/clippy/doc jobs; cache safely; pin action SHAs; use least-privilege permissions; add Windows/macOS after Linux baseline.
- Acceptance: CI passes on exact PR head; commands documented and verified.
