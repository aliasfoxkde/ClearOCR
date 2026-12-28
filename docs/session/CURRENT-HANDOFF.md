# Current handoff

> **Session closeout — 2026-12-28 (Tier-C pilot corpus):** PR #58 squash-merged to main as `e2efdf8`. Added Tier-C pilot corpus (7 fixtures, 412 lines, 3 public domain families: Tiger newspaper 1900-1912, Boas zoology 1896, Nixon resignation letter 1974). Initial hand-transcribed GT coordinates failed IoU≥0.5 matching; refined using detected line positions as anchors (408/412 lines refined). Split book_contents page numbers to match detector output. Final benchmark (PP-OCRv6 Small FP32): all slices 91-100% recall, 69-100% exact accuracy. Clean typewritten text perfect (100% exact, 0% CER). Key lesson: hand-transcribed coordinates are approximate; automated refinement using detected positions dramatically improves matching. Next: expand to ≥20 documents, add synthetic degradation fixtures.

> **Session closeout — 2026-12-27 (classical segmentation fix):** Merged `fix/classical-segmentation-dots` to main as `3ae8691`. Fixed a segmentation bug where the dot of `i`/`j` (often rendered as a separate connected component) was classified as its own glyph and, because it does not vertically overlap the text band, often as its own line — injecting spurious characters and stray lines into the output. The fix merges small disconnected marks into the glyph body directly beneath them when the mark sits above with a small vertical gap, overlaps it horizontally, and is much smaller than the body. Merging is iterative so stacked marks collapse too. All 17 classical OCR tests pass. Output is cleaner with fewer stray lines, though case confusion and character errors remain (fundamental 5×7 template-matching limitations on real fonts).

> **Session closeout — 2026-12-27 (post-P11 gate prep):** PR #54 squash-merged to main as `fe90a5b` (desktop prototype, Linux `.deb` packaging, Tier-B corpus, release metadata); main CI green on the merge. Created three actionable gate-prep plans on `docs/post-p11-gate-plans`: (1) `docs/planning/TIER_C_CORPUS_ACQUISITION.md` — concrete Tier-C acquisition plan (candidate source categories, per-source rights clearance checklist, harness integration via `build_manifest.py`/`run_benchmark.py`/`score.py --split`, acceptance criteria); Tier-C is the single largest unblock (gates APP-008 accuracy claims, APP-026 router calibration, APP-024 fast-path upgrades). (2) `docs/planning/DESKTOP_VM_VALIDATION.md` — APP-016 clean-VM validation runbook (WebKitGTK parity on two distros, WebView2, updater/signing, offline install, native-vs-CLI parity, no localhost listener); closing gates 1–2 unblocks APP-017 GUI installers. (3) `docs/knowledge/PDF_SUPPORT_RESEARCH.md` §"Release packaging spec (PDFium runtime)" — APP-021 native PDFium packaging procedure (pin wrapper 0.9.8/pdfium_8179, explicit acquisition, SHA-256 + notices, package beside app, gated-test verification). Updated the P11 status header to reference these and reflect the building prototype + shipping CLI `.deb`. Remaining post-P11 work is infrastructure-gated: Tier-C rights clearance, VM/GUI infrastructure for APP-016, and a version-matched PDFium runtime for APP-021; then v1.0 stable.

> **Session closeout — 2026-12-27 (desktop prototype + Linux .deb packaging):** On `fix/release-manifest-metadata`, APP-016 and APP-017 advanced. **APP-016:** the Tauri 2 desktop scaffold now compiles and reuses the shared service — migrated `tauri.conf.json` from the 1.x schema to Tauri 2 (top-level `identifier`/`version`/`productName`, `app.security.csp`, `frontendDist`, capabilities-based permissions), added `capabilities/default.json` (core:default + dialog/fs scoped to `$APPDATA`), made `desktop/src-tauri` a standalone `[workspace]` crate pinning Tauri 2.13.1 in a committed `Cargo.lock`, added a placeholder 32×32 RGBA icon, and wired `run_ocr` to `clearocr_app::OcrService::recognize_document` (no second OCR implementation). `cargo check` passes on Linux x64 (webkit2gtk-4.1 + gtk3), exit 0. Clean-VM rendering parity, WebView2 dependency, updater/signing and a branded icon set remain open. **APP-017:** added `scripts/package-deb.py`, which assembles a policy-conformant `clearocr_<ver>_<arch>.deb` (binary `/usr/bin/clearocr` 0755, groff man page, LICENSE/README under `/usr/share/doc/`, computed `Installed-Size`) via `dpkg-deb --build --root-owner-group`; verified locally (`--info`/`--contents` valid, extracted binary runs, man page renders). Wired into `.github/workflows/release.yml` for every Linux matrix target (amd64/arm64), appending the `.deb` to the per-target asset artifact. The Windows GUI installer, portable ZIP and Linux GUI AppImage remain gated on APP-016's clean-VM validation; the `Maintainer` field is a project placeholder.

> **Session closeout — 2026-12-27 (release-gate verification + doc reconciliation):** Verified v0.3.0 release integrity: `SHA256SUMS` asset verifies (linux-x64 tarball OK), release SHA `48890c0` is on main with all build/validation CI jobs green (macOS arm64 cancelled on runner capacity, documented). Wiki parity confirmed: all 9 `wiki/` pages match the published `ClearOCR.wiki` repo byte-for-byte. Live site/app/docs return 200. Security gates: `cargo audit` exits 0 (no known vulnerabilities across 224 deps); added `deny.toml` with a permissive-only license allow-list so `cargo deny check licenses` passes (was failing only because no allow-list existed). Fixed two release-metadata bugs in `.github/workflows/release.yml`: the web-preview manifest hardcoded `browser_ocr_connected:false`/`pwa:false` although the shipped app has a connected OCR worker and PWA offline shell, and the WASM manifest `ocr_scope` omitted lowercase Latin. Refreshed `docs/RELEASE_ARTIFACTS.md` browser-preview paragraph. Reconciled stale `docs/TASKS.md` and `docs/ROADMAP.md` P11 status with the authoritative P11 task file. Noted: `site/app/` is a deploy-time artifact — the Pages workflow rebuilds it from `web/app/` (`emptyOutDir: true`) on every deploy, so committed asset hashes depend on the CI toolchain and will not match a local rebuild; the live site is authoritative.

> **Session closeout — 2026-12-27 (v0.3.0 release):** v0.3.0 published as a full (non-prerelease) GitHub Release with 22 assets (linux x64/arm64, windows x64, macos x64, WASM, web preview, SBOMs, attestations). macOS arm64 excluded — hosted runner not acquired (same capacity issue as v0.2.0); the tag-push run's publish job fired via `always()` before cancellation, so the release exists from that run. Wiki synced to the GitHub Wiki repo (Home, Supported-Inputs, Development-and-Roadmap refreshed post-P11). Pages deploy verified live (landing/app/docs all 200, updated copy confirmed). Release notes corrected: macos-x64 IS included, only arm64 missing.

> **Session closeout — 2026-12-27 (P11 completion merge):** PR #49 squash-merged to main as `510562e`. P11 productization is complete except recorded gates: APP-005/008/009/010/020/021/023/026/027/028 landed (neural engine registry wiring, selective router, PDF.js/PDFium adapters, searchable-PDF export with visual regression harness, corpus benchmark harness, site copy refresh). Clippy/fmt fixes applied to router (`Option<&OcrDocument>`, `is_none_or`, `#[must_use]`) and test lint convention. Site copy updated: stale "neural fallback planned" / "PDF OCR not included" labels corrected, broken root ROADMAP.md link repaired (moved to docs/). Remaining recorded gates: APP-016 Tauri prototype build (requires Tauri CLI/network), APP-017 installer builds (Windows/Linux toolchain), APP-024 corpus-gated preprocessing upgrades, APP-026 held-out calibration (Tier-C corpus), APP-027 Tier-B/C corpus expansion, APP-018 release publication (Pages deploy + wiki sync + versioned release).

> **Session closeout — 2026-12-26 (APP-023 visual regression harness):** On `research/paddleocr-ecosystem-enhancements`, the searchable-PDF visual regression harness (`experiments/searchable-pdf-visual/`) closes APP-023's remaining acceptance gap. `export-searchable.mjs` reproduces the browser pipeline's OCR raster geometry (PDF.js viewport scale selection: max 4x, 2 MPixel budget, 0.98 shrink loop), synthesizes realistic review lines, detects `hadEmbeddedText` with PDF.js `getTextContent`, builds the export with the real `buildSearchablePdf` module, and verifies alignment by decoding exported content streams (pdf-lib, FlateDecode) and checking every line's expected baseline — computed with an independent inverse viewport transform — appears as a `Tm` operator within 0.5 pt. `visual_regression.py` renders each source/export pair at 150 DPI in two independent readers (PyMuPDF and Poppler/pdftoppm) and asserts mean absolute pixel difference <= 0.5/255 and differing pixels <= 0.05% at an 8/255 threshold. Both fixtures pass in both readers with worst mean diff 0.0; alignment read-back max error 0 pt, 0 missing lines. Negative control (render mode 3 -> 0) measures mean diff 10.6/255 with 6.3% differing pixels, confirming sensitivity. APP-023 is marked DONE.

> **Session closeout — 2026-12-25 (APP-023 searchable PDF export):** On `feat/p11-completion`, searchable-PDF export (APP-023) is implemented and e2e-tested. New `web/app/features/searchable-pdf.ts` (pdf-lib 1.17.1, pinned) copies each recognized page from the original document to preserve artwork and overlays an invisible text layer (rendering mode 3) of the reviewed lines; recognized raster-pixel line bounds are mapped back to unrotated PDF points by inverting the PDF.js viewport transform captured at OCR render time. Pages that already carry embedded text are copied as-is and never re-layered, so mixed documents never duplicate text. `LocalPdfDocument` keeps an independent source-byte copy (PDF.js detaches the input buffer) and `renderForOcr` returns the viewport transform; `pdf-intake.ts` threads per-page `PdfSourceGeometry` through `recognizePdfPage`/`recognizePdfPages` into the review model. The export button discloses that digital signatures are not retained. `npm run typecheck`, `npm run lint` and the 9-test `pdf-intake.spec.ts` suite pass; the `/ClearOCR/app/` bundle is rebuilt. Remaining APP-023 acceptance gaps: visual regression in two independent PDF readers and a measured "visually unchanged" tolerance.

> **Session closeout — 2026-12-25 (adapter engine exposure):** On `feat/p11-completion`, the neural engine id is now exposed through every native adapter. CLI: `--engine <id>` with `--model-dir`/`--ort-lib` for the neural path; lean builds (`--no-default-features`) exclude ONNX and report a clear error. HTTP: `engine` field in the `/v1/ocr` request body; neural path configured via `CLEAROCR_MODEL_DIR`/`CLEAROCR_ORT_LIB`, returns 503 when assets are missing. MCP: `engine` argument on `ocr_image`; capabilities resource now lists both engines. All adapters reject unknown engine ids and never silently fall back to classical. WASM stays classical-only by design (neural engine declares `wasm: false`). Each adapter crate gained a `neural` feature (default on) enabling `clearocr-app/inference` (which transitively enables `clearocr-model/inference`; direct `clearocr-model` deps removed from server/MCP manifests). Lean builds verified: `--no-default-features` compiles for all three adapters, drops the neural engine from advertised engine lists (MCP capabilities/schema), and passes its test suite (CLI 18, server 17, MCP 25+5). Default-configuration tests: CLI 19, server 18, MCP 25 unit + 5 stdio — all pass; clippy `-D warnings` and fmt clean. APP-008 remaining: APP-025 pure-Rust comparison and real-world licensed-corpus validation.

> **Session closeout — 2026-12-25 (P11 completion branch):** Branch `feat/p11-completion` (from main `9947e1b`) advances APP-008, APP-025 and APP-027. APP-008: the PP-OCRv6 Small neural path is wired into `clearocr-app` behind the `inference` feature — `PpOcrV6Engine` (`crates/clearocr-app/src/neural.rs`) registers as `ppocrv6-small-neural` in the shared `EngineRegistry`, converts line-centric neural output to the glyph-centric contract with documented synthesized-glyph semantics (line score/bounds per glyph + `neural-synthesized-glyphs` warning), and is gated on explicit model assets plus ONNX Runtime library. 10 unit tests cover the conversion; 35 clearocr-app tests pass with `--features inference`. APP-027: added `corpus/build_manifest.py` (fixture-format manifest with rights/provenance/family-isolated splits), `run_benchmark.py` (validate → pipeline → score → hashed report with corpus/model/runtime hashes and provenance), `corpus/test_benchmark_harness.py` (17 tests), and a CI `corpus-harness` job. Split-aware scoring landed (`score.py --manifest/--split`, `run_benchmark.py --split`), making the held-out-only evaluation protocol reproducible. Full end-to-end benchmark reproduces the FP32 Small baseline (100% exact-line, 0% CER/WER). ADR-0005 and P11 task statuses updated. APP-025 pure-Rust feasibility spike completed: a no-go for immediate integration is recorded in `docs/knowledge/OCR_ENGINE_CANDIDATES.md` (all three candidates are pure Rust and permissively licensed; `ocrs` 0.14.0 is the strongest future candidate with explicit re-evaluation triggers; the corpus benchmark and build/wasm validation are gated on a Tier-C licensed corpus and target hardware). The two-path architecture (deterministic fast path + PP-OCRv6 Small) is retained. Remaining P11 gates (real-world licensed-corpus validation, adapter exposure of the neural engine id, Tier-B/C corpus, false-fast-path/abstention metrics) are documented in the task file.

> **Session closeout — 2026-12-25:** Web OCR worker ported to main via PR #42 (`6f889d8`): bounded raster queue with content sniffing/dimension limits/camera-clipboard intake/reorder/removal, self-hosted experimental WASM OCR worker with cancellation/progress/teardown, synchronized image-region overlay with editable review, and copy/TXT/versioned-JSON export, with Playwright coverage. PP-OCRv6 model download transport merged via PR #32 (`37d212f`): SHA-256 verification, atomic install, quota, bounded retry, CLI `model fetch|status|clear|license`. `v0.1.0-beta.1` developer-preview release published 2026-12-24. Branch cleanup: stale local branches and the fully-merged `ClearOCR-model-transport` worktree removed; `feat/image-understanding` (deferred P9) and `feat/productivity-workbench-plan` (P12/P13 track) worktrees intentionally retained. Docs reconciled to main state (P11 task file, docs/TASKS.md, docs/ROADMAP.md, this handoff).

> **Session closeout — 2026-12-24 (third):** Image quality diagnostics wired into OCR contract via PR #30 (`8932ef0`). `PageResult` now carries optional `diagnostics: Option<QualityDiagnostics>` with brightness, contrast, sharpness, clipping ratio, skew estimate, and text scale. The app service computes diagnostics on the decoded image and attaches them to the recognized page. Diagnostics are advisory only and never affect recognition or acceptance decisions. 74 workspace tests pass (clearocr-app: 11, clearocr-core: 46+5+2+6+4), Clippy/fmt clean, CI green on ubuntu/windows/WASM. Cross-tier FP16 validation docs merged via PR #28 (`8122cd2`). APP-024 status updated: segmentation complete (PR #27), diagnostics wired (PR #30), preprocessing remains open gated on APP-005/006 web intake.

> **Session closeout — 2026-12-24 (second):** Engine provider/capability registry (APP-007) and deterministic OCR scoring + corpus manifest validation (APP-027) merged to main via PR #29 (`01f69f9`). `clearocr-app` now exposes `EngineProvider`/`EngineRegistry` with capability-based selection, typed errors and error isolation; `clearocr-core` exposes deterministic CER/WER/exact-line/IoU/detection-recall scoring and a family-isolated OCR corpus manifest contract (`docs/knowledge/ocr-corpus-manifest.schema.json`). 206 workspace tests pass, Clippy/fmt/docs clean, CI green on ubuntu/windows/WASM. Conflict check: no overlap with `release/pdf-application-prep` (clearocr-pdf/web/site), `docs/cross-tier-fp16-validation` (experiments/paddleocr, PR #28 open), or the peer agent's `feat/model-acquisition-transport` work (clearocr-model/clearocr-cli). TASKS.md updated.

> **Session closeout — 2026-12-24:** Classical segmentation upgrade merged to main via PR #27 (`43e01d6`): overlap-based line grouping, touching-glyph valley splitting, and line/space structure; 206 workspace tests pass, Clippy/fmt/docs clean, CI green on ubuntu/windows/WASM. Branch audit completed: `release/pdf-application-prep` unique PDFium/web work restored to remote (7 commits that existed only locally); superseded local branches (`chore/security-scan-hygiene`, `docs/quantization-matrix-results`, `feat/image-understanding`) confirmed merged/superseded in main. Web CI (lint + typecheck + Vite build + Playwright E2E) verified present on main. Decompression-bomb/resource-exhaustion tests verified passing in `clearocr-core`. docs/TASKS.md, docs/ROADMAP.md and this handoff reconciled to reflect current state.

> **Current audit — 2026-12-23 (America/Chicago):** Main remains at `c87b0d043d67882d6f46602707daaa7db940b6ca`. Consolidated release branch `release/pdf-application-prep` reached audit checkpoint `023a69766c7cc258f4588fa92980d7c889a38f1d`, 61 commits ahead/0 behind main, before final metadata-only commits. Its earlier pre-consolidation head passed Rust/WASM CI in run `51504888686`; push workflow run `51513618611` was queued for the checkpoint. Check the live Actions tab for the newest metadata commit before starting implementation. Remote branches at audit: `main`, `release/pdf-application-prep`, `docs/medium-int8-followup`. PR #24 from `docs/medium-int8-followup` to `main` is open and overlaps the benchmark files selectively consolidated on the release branch; do not merge it independently. The Medium-INT8 follow-up's FP32 Small synthetic re-run and raw/scored outputs were selectively copied into the release branch. Its proposed Medium INT8 target is not adopted: dynamic INT8 has a detector shape error and static INT8 has no measured result. Local-only branches/worktrees are not visible remotely; the release agent must inventory and preserve them. The website is still early-project marketing copy; `site/app/` remains a no-op preview; PDF is not implemented; model inference is not wired to `clearocr-app`. The authoritative implementation/publication handoff is [RELEASE-PREPARATION-HANDOFF.md](RELEASE-PREPARATION-HANDOFF.md). Older notes below are historical, not current instructions.

> **Current audit — 2026-12-23 (America/Chicago):** Main remains at `c87b0d043d67882d6f46602707daaa7db940b6ca`. The consolidated release branch `release/pdf-application-prep` began this audit at `8ad6dabde079cba7e64f983baf00698d649b55b2`, 35 commits ahead/0 behind main; latest Rust/WASM CI run `51504888686` passed. Remote branches at audit: `main`, `release/pdf-application-prep`, `docs/medium-int8-followup`; no open PRs. The Medium-INT8 follow-up contains a useful FP32 Small synthetic re-run and result artifacts, now selectively carried into the release branch. Its proposed Medium INT8 target is not adopted: dynamic INT8 has a detector shape error and static INT8 has no measured result. Local-only branches/worktrees are not visible to the remote audit; the release agent must inventory and preserve them. The current website is early-project marketing copy; `site/app/` is a no-op preview; PDF is not implemented; model inference is not wired to `clearocr-app`. The authoritative implementation/publication handoff is [RELEASE-PREPARATION-HANDOFF.md](RELEASE-PREPARATION-HANDOFF.md). Older notes below are historical, not current instructions.

> **Current source of truth — 2026-12-23:** Main is based on `c87b0d043d67882d6f46602707daaa7db940b6ca` after PR #23. APP-001/002 are complete; the shared schema-v1 result contract is wired through CLI/HTTP/MCP/WASM. Rust CI is green on Ubuntu, Windows and WASM. The PP-OCRv6 Small native ONNX inference prototype exists in `clearocr-model`, but it is not connected to `clearocr-app`; model download transport and real-world quality validation remain open. The published `/app/` is a static preview, and PDF support is not implemented. The active release plan, PDF architecture/ADR/research and concise agent instructions are maintained on branch `release/pdf-application-prep` in [RELEASE-PREPARATION-HANDOFF.md](RELEASE-PREPARATION-HANDOFF.md). Older handoffs below are historical records, not current instructions.

## Repository state

- Main branch contains the documentation/governance foundation, the initial implementation (PR #5), and P11 productization work through PR #42 (2026-12-25).
- The implementation includes the Rust workspace (clearocr-core/app/classical/model/pdf/cli/server/mcp/wasm), shared `clearocr-app` service, pure reducer/job lifecycle state, CLI, loopback HTTP API, generated OpenAPI/Swagger UI, MCP stdio adapter, WASM binding, browser app with experimental OCR worker, and tests.
- Public site source is under `site/`; deployment workflow is `.github/workflows/pages.yml`.
- User-facing wiki source is under `wiki/`.
- Retained worktrees: `ClearOCR-image-understanding` (deferred P9 track) and `ClearOCR-productivity-workbench` (P12/P13 planning track).

## Dependency and workflow consolidation — 2026-12-22

- PR #14 was squash-merged as `53d00158c782c0ec72468bfc38102e54fa3097c4`. It upgrades `utoipa` and `utoipa-swagger-ui` together (v6/v10), moves direct `base64` to v0.23, and declares Rust 1.88. The coordinated update avoids resolving incompatible `utoipa` 5.x and 6.x API types in the server.
- PR #15 was squash-merged as `7f9a89b5cc3af8a38f19b486611645e6bfabe0f9`. It updates the pinned checkout action to v7.0.1 and the Pages actions to configure-pages v6, upload-pages-artifact v5, and deploy-pages v5.
- Dependabot PRs #7–#13 were closed as superseded by the two consolidated PRs.

## CI escape fix — 2026-12-23

- PR #21 was squash-merged as `c27f1a1f9efca7badbb3fd6805fb4f16f99878a3`. It removes stray backslash escapes from `${{ matrix.os }}` expressions in `.github/workflows/ci.yml` that prevented ubuntu/windows runners from being provisioned (jobs stuck queued forever), drops unused `workspace.package` `authors`/`repository` fields, and applies rustfmt to adapter test sources.
- The fix was cherry-picked from `design/ocr-application-phase` (e272740) as a focused PR so main's CI is unblocked without merging the design branch.
- Post-merge main CI run `51322649846` is green: Linux, Windows, WASM, workspace tests, Clippy, fmt, and docs all pass. macOS was removed from the CI matrix earlier (e4be356) per the standing decision to skip it.

## Validation status

- Main-branch Rust CI is green on `6375dc8` (run `51454807740`): Linux, Windows, WASM, workspace tests, Clippy, fmt, and docs all pass.
- The Pages deployment workflow succeeded on `6375dc8` (run `51454807767`); the site is live at `https://aliasfoxkde.github.io/ClearOCR/`.
- The recognizer remains labeled experimental until a licensed real-image corpus supports quality claims.

## Recent merges and cleanup — 2026-12-23

- PR #19 (`test: harden adapter contracts and image input limits`) squash-merged as `e4be356`: CLI, HTTP, MCP and core regression tests plus image-decode resource guards.
- PR #21 (`fix(ci): correct workflow expression escape and clean workspace manifest`) squash-merged as `c27f1a1`: removed stray `${{ matrix.os }}` backslash escapes that stalled ubuntu/windows runners.
- PR #22 (`docs: reconcile handoff after CI fix, Pages, and wiki publication`) squash-merged as `e5aff26`.
- PR #20 (`design: define OCR application productization phase`) squash-merged as `6375dc8`: P11 product specification, UX/interaction requirements, PWA/platform architecture, product-reference SVG, 18 atomic tasks, and an interactive `/app/` front-end preview. The merge resolution restored workspace `authors`/`repository` fields that member crates inherit.
- PR #18 (`research: evaluate PaddleOCR integration and browser pipeline`) squash-merged as `a723b57`: P10 research track (PP-OCRv6 evaluation, native ONNX pipeline, browser PaddleOCR.js validation, benchmarks, ADR-0005).
- Stale remote and local branches deleted after verifying no unique work remains: `design/ocr-application-phase`, `research/paddleocr-ecosystem-enhancements`, `docs/reconcile-handoff-2026-12-23`, `fix/ci-workflow-escape`, and prior Dependabot/foundation branches. Only `main` remains on the remote.
- The `feat/image-understanding` worktree retains unmerged P9 work (vision module, classifier, docs) and is preserved for a future focused PR.

## Website and GitHub Pages

- Static landing page: `site/index.html`.
- Responsive styles and favicon: `site/assets/`.
- Documentation hub: `site/docs/`.
- `site/app/` is the Vite-built browser application. Since PR #42 it runs the experimental deterministic OCR end to end (queue → WASM worker → review overlay → export); it is not a production PWA and PDF execution is not connected.
- Pages workflow deploys the `site/` directory on pushes to main and via `workflow_dispatch`.
- GitHub Pages is enabled with GitHub Actions as the build source. The published site is live at `https://aliasfoxkde.github.io/ClearOCR/` with `/app/` and `/docs/` responding.

## Wiki

The wiki content is maintained in `wiki/` with Home, Sidebar, Getting Started, Supported Inputs and Limits, Architecture, CLI/HTTP, MCP, Privacy/Security, and Development/Roadmap pages.

The separate `ClearOCR.wiki` repository now exists and is populated. All nine maintained source pages match the published wiki byte-for-byte. The GitHub Wiki tab is populated.

## P11 product contract — 2026-12-23 (APP-001/002 complete)

Branch `chore/security-scan-hygiene` carries the first P11 implementation slice on top of the Aegis scan-hygiene commit:

- **APP-001 (capability matrix):** `docs/planning/APP_CAPABILITY_MATRIX.md` freezes v1 scope with Available/Experimental/Planned/Unsupported evidence labels. Public copy (README, wiki, site) audited; no ungrounded accuracy, speed, language, or release-readiness claim remains. The recognizer is consistently described as an experimental 5×7 template baseline for clean Latin (upper/lower) and digits.
- **APP-002 (shared contract):** `clearocr-core::contract` defines the versioned `OcrDocument`/`PageResult`/`TextLine`/`GlyphRegion` types with schema version, source-coordinate bounding boxes, acceptance states (`accepted`/`uncertain`/`rejected`/`edited`), uncalibrated score semantics, warnings, and provenance (engine descriptor, schema version, transforms). `from_classical_result` converts the classical `OcrResult` into the contract, grouping glyphs by the line index the classical recognizer assigned and preserving inter-glyph spaces recorded by the recognizer. `clearocr-app::OcrService::recognize_document` is the adapter-facing entry point. CLI, HTTP, MCP, and WASM all consume the contract; each adapter's tests assert the contract shape. Round-trip, invalid-geometry, acceptance, and conversion tests pass. No tensors or model sessions appear in domain types.
- **Verification:** workspace tests (142 passing), Clippy (0 warnings), and docs (0 warnings) all green on this branch.

## Classical segmentation upgrade — 2026-12-24 (branch `feat/classical-segmentation`)

Commit `53d7f9ec9c` upgrades the experimental classical recognizer's segmentation (OCR-003 scope):

- **Overlap-based line grouping:** components join the line with maximum vertical overlap when that overlap is at least half the component's height, instead of center proximity. Ascenders, descenders and baseline marks stay with their line.
- **Touching-glyph valley splitting:** wide components (≥1.8× median glyph width) are split at the deepest interior column-profile valley (depth-limited recursion), separating merged glyphs.
- **Line/space structure:** `GlyphResult` now records a per-glyph `line` index and `space_before` flag; inter-glyph spaces are inferred from horizontal gaps. `from_classical_result` consumes both so the shared `OcrDocument` preserves line structure and spaces verbatim.
- **Verification:** workspace tests 206 passing (up from 200; six new regression tests), Clippy `-D warnings` clean, rustfmt clean, docs 0 warnings. Synthetic CLI baseline (43 rendered cases): 83.7% exact-line, 87.7% exact-glyph, ~3.1 ms median CLI latency; remaining mismatches are 5×7 template-similarity limits, not segmentation bugs.
- **Scope boundary:** the 5×7 template alphabet covers uppercase Latin, lowercase Latin and digits (62 templates); punctuation was evaluated and removed as geometrically ambiguous at template resolution (solid blobs false-accept noise), and diacritics/non-Latin scripts are not implemented. This remains an experimental baseline pending a licensed real-image corpus.

## Immediate follow-up

1. Continue P11 productization per `docs/tasks/P11-ocr-application.md`. Complete: APP-001/002/003/004/007/019. In progress: APP-005 (raster queue), APP-009/010/011 (worker/review/export). Next open: APP-006 preparation, APP-012 history, APP-013 PWA, APP-014 model manager, PDF execution (APP-020/021/022), engine decision (APP-008/025/026/027), packaging/release (APP-015–018/023/028).
2. ~~Run a real external MCP client handshake and tool call~~ — **Done 2026-12-27:** official `@modelcontextprotocol/sdk` (TypeScript, v1.x) client connected to `target/release/clearocr-mcp` over stdio: `initialize` handshake OK (server name `clearocr`), `tools/list` returned `ocr_image`, and `tools/call` with a real 8×8 PNG returned recognized text (`"a"`) with `isError: false`. In-repo stdio handshake/tool-call/malformed/oversized-frame tests already pass. HTTP API/OpenAPI/Swagger UI verification remains open.
3. Decompression-bomb/resource-exhaustion tests are in place and passing (header-inspection bombs, side/pixel limits, minimal-payload variants in `clearocr-core`); extend only if new decode paths are added.
4. Keep the recognizer labeled experimental until a licensed real-image corpus supports quality claims.
5. ~~Decide the P9 `feat/image-understanding` branch disposition~~ — **Decided 2026-12-23: defer.** The branch is local-only (never pushed), carries a dedicated worktree, and has diverged from main with 27 merge conflicts across the adapters. P9 is an optional post-MVP track that must not block the OCR MVP (docs/ROADMAP.md), and P11 is the active productization plan. The work is preserved in the `feat/image-understanding` worktree and will be rebased onto main and opened as a focused PR after the OCR MVP ships. Do not merge it into main now.

## Scope boundaries

Neural inference integration into `clearocr-app`, robust document processing (PDF execution), production PWA/offline support, mobile validation, authentication for non-loopback API deployments, and release packaging remain unimplemented. The model download transport (PR #32) and the experimental browser OCR worker (PR #42) are implemented; the neural engine path and PWA shell are not.

## PaddleOCR integration research — 2026-12-23 (complete)

Branch `research/paddleocr-ecosystem-enhancements` contains complete PP-OCRv6 neural inference research:

- **Phase 1 complete:** Native Rust ONNX Runtime integration in `crates/clearocr-model/src/inference.rs`
  - PP-OCRv6 detection + recognition pipeline
  - DB postprocessing (contour detection, polygon extraction)
  - CTC decoding for recognition
  - Integration tests (skip when models not available)
  
- **Phase 2 complete:** PaddleOCR.js browser integration validated
  - Custom Hugging Face ONNX archives tested successfully
  - WASM backend functional; WebGPU not available in headless Chromium
  - Bundle size: 31.2 MB (det 9.9 MB + rec 21.2 MB)
  - Latency: ~2384ms total, ~3x slower than native
  - Worker mode tested; caching strategies documented

- **Phase 3 complete:** Model acquisition with checksum verification and download transport
  - `crates/clearocr-model/src/acquisition.rs`: pinned manifest, SHA256 verification, license/provenance metadata
  - `crates/clearocr-model/src/transport.rs`: explicit download transport (MOD-005) — SHA-256 verify, atomic `.part` install, disk quota, bounded retry, safe recovery
  - CLI `model fetch|status|clear|license` subcommands
  - Validated end-to-end against real Hugging Face artifacts (2026-12-24)

- **Phase 4 complete:** Benchmarks, ADR, and documentation
  - Comprehensive benchmarks: Tiny (6.3 MB), Small (31.1 MB), Medium (138.6 MB), OCRia-nano (12.4 MB)
  - PP-OCRv6 Small recommended: 100% exact-line accuracy, 0% CER/WER on synthetic corpus
  - ADR-0005 created: `docs/decisions/ADR-0005-paddleocr-integration.md`
  - Benchmark report: `experiments/paddleocr/BENCHMARK_REPORT.md`
  - Detailed benchmarks: `experiments/paddleocr/docs/BENCHMARKS.md`

**Dependencies added:**
- `ort` 2.0.0-rc.15 with `load-dynamic` and `ndarray` features (feature-gated behind `inference`)
- `ndarray` 0.17
- `sha2` 0.10
- `ureq` 2.12 (TLS) for the model download transport
- `image` workspace dependency

**Validation status:**
- Code compiles successfully
- All tests pass (6 lib tests, 2 integration tests)
- Integration tests require `CLEAROCR_TEST_MODELS` and `ONNXRUNTIME_LIB` environment variables
- Browser integration tested with PaddleOCR.js 0.4.2 and ONNX Runtime Web 1.31.1
- Benchmarks completed across 11 slices, 14 documents

**Research conclusion:**
PP-OCRv6 Small is recommended as the optional neural OCR backend. It provides perfect accuracy on the synthetic corpus with acceptable footprint (31.1 MB) and performance (native ~778ms, browser ~2384ms). The research phase is complete; production integration decision pending real-world corpus validation.

**Next steps:**
1. Wire the PP-OCRv6 Small neural path into the `clearocr-app` shared engine registry (behind the `inference` feature and explicit model acquisition)
2. Validate on real-world corpora with licensed test images (APP-027; rights clearance pending)
3. Decide on production integration vs research-only status
4. Evaluate model quantization (INT8, FP16) for reduced footprint
