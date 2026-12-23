# ClearOCR application development handoff

**Branch:** design/ocr-application-phase  
**Base:** main at e4be356a453e0d0e733e55fbdde0bd149ce05408  
**Phase:** P11 — OCR application productization  
**Status:** Product spec, UI reference, atomic tasks and interactive /app/ shell preview are prepared. OCR execution is not wired into the preview.

## Copy/paste agent instructions

Read, in order:
1. docs/planning/APP_PRODUCT_SPEC.md
2. docs/planning/APP_UX_AND_INTERACTION.md
3. docs/planning/PWA_AND_PLATFORM_ARCHITECTURE.md
4. docs/tasks/P11-ocr-application.md
5. docs/design/README.md and docs/design/clearocr-product-reference.svg
6. docs/ARCHITECTURE.md, TASKS.md, ROADMAP.md and core/application crate code.

### Repository reality

- Rust workspace, shared app service, reducer baseline, CLI, loopback HTTP, MCP stdio, WASM binding and constrained deterministic recognizer exist.
- Recognizer is experimental Otsu/connected-components/fixed 5×7 templates for clean uppercase Latin/digits; not general OCR.
- clearocr-model has no ONNX inference.
- site/app in this branch is a front-end preview. It selects/previews files and navigates states but must not generate fake OCR text.
- PP-OCRv6 Small is a candidate only. Verify revisions, dictionaries, full pipeline, runtime, model/dependency license closure and real-world quality.
- OCRia-nano and licensed derivatives are excluded from product/release without separate written license due competing OCR/document-parsing restrictions.
- Do not merge stale/diverged PR #18 as implementation. Re-audit separately if needed.

### Execution rules

- Create focused implementation branches from current main. Keep this design branch reviewable.
- Complete the smallest independent task, then update task status/handoff.
- One shared OCR result/engine contract for native, WASM, CLI, HTTP and MCP.
- Keep image/model buffers, ONNX sessions and browser objects out of reducer state.
- UI components stay independent of engine internals. Fake-provider fixtures are test-only and labelled.
- Local by default: no account, analytics, cloud OCR, automatic downloads or hidden uploads.
- Do not advertise PDF, offline OCR, camera, languages or desktop installers until implemented/tested.
- Preserve originals and map geometry back to original-source coordinates.
- macOS remains out of CI/release scope for this phase.

### First implementation sequence

1. Review site/app at desktop/mobile sizes.
2. Implement APP-001/002 capability matrix and versioned engine/result contracts.
3. Implement APP-003/004 TypeScript/Vite shell and responsive navigation, preserving static Pages.
4. Implement APP-005 bounded local import/preview and verify document bytes never leave browser.
5. Implement APP-007 and engine adapter tests.
6. Execute APP-008 model/corpus decision and integrate only license-cleared full pipeline.
7. Implement worker, overlays/editor/export, then PWA storage/offline/model manager.
8. Prototype desktop host after the same end-to-end workflow works in browser/native.
9. Publish Web/WASM, Windows x64 and Linux x64 only after green CI and clean-environment QA.

### Validation commands

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo doc --workspace --no-deps
    cargo check -p clearocr-wasm --target wasm32-unknown-unknown

Document web typecheck/build/test commands with package scripts. Add browser tests for import, responsive layout, worker lifecycle, offline reload, no-document-network-egress, editor/export parity and accessibility.

P11 is complete only when workflow, engine quality, privacy/security, browser/mobile matrix, offline behavior, Windows/Linux installers, checksums/notices/SBOM and known limitations have linked evidence.
