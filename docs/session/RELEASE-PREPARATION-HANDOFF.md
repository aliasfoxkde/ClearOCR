# ClearOCR — Consolidated Release and Publication Handoff

> **Historical audit snapshot:** The original branch inventory and implementation sequence date from 2026-12-23. For current P11 status and evidence use [P11 tasks](../tasks/P11-ocr-application.md) and the [2026-12-28 branch handoff](PRODUCTIVITY-WORKBENCH-HANDOFF.md).

**Branch:** `main` (the former `release/pdf-application-prep` delivery branch was fully merged via PRs #33–#38 and deleted; this handoff is retained as the consolidated release record)
**Base:** `main` at `c87b0d043d67882d6f46602707daaa7db940b6ca`
**Branch head at start of audit:** `8ad6dabde079cba7e64f983baf00698d649b55b2`
**Audit date:** 2026-12-23 (America/Chicago)
**Audit checkpoint after plan/task consolidation:** `023a69766c7cc258f4588fa92980d7c889a38f1d` (61 commits ahead of `main`, 0 behind, before this final metadata reconciliation).
**Status:** Implementation in progress. APP-003/004, APP-007 and APP-019 are complete; APP-020 and APP-021 have experimental adapter slices. Since this audit, main additionally carries the PP-OCRv6 model download transport (PR #32), image-quality diagnostics (PR #30), and the browser OCR worker/review/export port (PR #42). PDF-to-OCR integration, native runtime packaging/validation, OCR engine validation and release packaging remain open.

## Copy/paste instructions for the same agent

Work from current `main` on a focused branch. This handoff records the consolidated release track; the former `release/pdf-application-prep` branch is merged and deleted. Do not start a competing branch or rewrite completed design work.

The end goal is a working local-first OCR product, not just a Rust library or a polished mockup:
- real OCR in the web app, CLI, HTTP and MCP through one shared application service;
- first-class multi-page PDF import and page-level source/text handling;
- fast deterministic path plus confidence-gated general OCR fallback;
- editable/reviewable results, TXT/JSON and searchable-PDF output;
- Windows/Linux distribution and a production web app under GitHub Pages;
- refreshed public website, docs, wiki, release notes and downloadable artifacts.

### 1. Read the authoritative documents

1. `docs/planning/RELEASE_PREPARATION_PLAN.md` — release phases, dependencies and publication gates.
2. `docs/planning/OCR_PIPELINE_AND_ROUTING.md` — deterministic fast path, confidence contract and selective fallback.
3. `docs/planning/OCR_CORPUS_AND_BENCHMARK_PLAN.md` — licensed corpus, split policy, scoring and benchmark evidence.
4. `docs/knowledge/OCR_ENGINE_CANDIDATES.md` — Tesseract/ocrs/PP-OCR candidate comparison and feasibility gates.
5. `docs/planning/PDF_SUPPORT_ARCHITECTURE.md` and `docs/decisions/ADR-0006-pdf-support-architecture.md` — mandatory PDF design.
6. `docs/knowledge/PDF_SUPPORT_RESEARCH.md` — PDF.js/PDFium research.
7. `docs/tasks/P11-ocr-application.md` — APP IDs, dependencies and acceptance tests.
8. `docs/planning/APP_PRODUCT_SPEC.md`, `APP_UX_AND_INTERACTION.md`, `PWA_AND_PLATFORM_ARCHITECTURE.md`, `APP_CAPABILITY_MATRIX.md`, `RELEASE_CRITERIA.md`.
9. `docs/decisions/ADR-0005-paddleocr-integration.md`, `docs/tasks/P10-paddleocr-integration-spike.md`, and `experiments/paddleocr/BENCHMARK_REPORT.md`.
10. Inspect `crates/clearocr-core`, `clearocr-app`, `clearocr-classical`, `clearocr-model`, CLI/HTTP/MCP/WASM adapters, `site/`, CI and Pages workflows.

### 2. Reconcile branches/worktrees before coding

The remote audit found only:
- `main`;
- `release/pdf-application-prep`;
- `docs/medium-int8-followup`.

There are no open PRs. At audit close, the release branch is 59 commits ahead of main and 0 behind. The earlier pre-consolidation head passed Rust quality/WASM CI in run `51504888686`; the final docs-only head has no returned status-check record.

The one-commit `docs/medium-int8-followup` branch and PR #24 contain the re-run FP32 Small synthetic benchmark and raw/scored result JSON. The raw/scored artifacts and evidence are copied into this branch; relevant ADR/P10/benchmark notes are reconciled here with corrected scope. Do not merge the whole PR blindly: it describes Medium INT8 as a future target, but no working static-quantized model or quality result exists. Dynamic INT8 Small has a detector Resize shape mismatch. Keep Small FP32 as the current comparison reference; keep Medium INT8 as optional future research, not a release dependency.

The remote audit cannot see local-only branches/worktrees. Before changing local state run:
```sh
git status --short
git branch -avv
git worktree list
git log --all --oneline --decorate --graph -40
```
Inspect the local-only P9/image-understanding worktree if it exists. Preserve its work; P9 remains post-v1 and must not be merged unless a concrete release dependency is proven. Do not delete worktrees or branches with uncommitted or unique commits. Record disposition of every unique change.

Current local inventory after reconciliation (2026-12-24): the release worktree is clean and current with `origin/main` (`b0e3dea`). `/nas/Temp/repos/ClearOCR` is a clean local `main` checkout at `8f78dc1`, four commits behind `origin/main`; it was not modified. `/nas/Temp/repos/ClearOCR-image-understanding` is clean at `0db3f38` on `feat/image-understanding` and remains post-v1. `/nas/Temp/repos/ClearOCR-model-transport` is on `feat/model-acquisition-transport` at `e7bfd5d` with unique uncommitted transport changes and a related stash; preserve both. `/nas/Temp/repos/ClearOCR-productivity-workbench` is on `feat/productivity-workbench-plan` at `d92f89e` with an uncommitted handoff edit; preserve it. No worktree or unique changes from these branches were modified as part of this release validation.

### 3. Non-negotiable technical decisions

- Keep one shared Rust application/OCR policy layer; adapters must not implement independent recognition or routing logic.
- PDF is first-class v1 input. Browser uses self-hosted PDF.js + worker; native Windows/Linux uses optional `clearocr-pdf` with pinned PDFium/`pdfium-render`.
- One format-neutral page/document contract. Keep PDF parser/runtime handles outside core result types.
- Migrate schema v1 compatibly. Preserve raster behavior and add explicit text origin, source geometry, reversible page-pixel-to-PDF-point transforms, engine provenance and confidence semantics. Do not relabel old similarity scores as probabilities.
- Embedded PDF text is not OCR and receives no OCR confidence. Handle mixed documents per page.
- Original input remains immutable. Render/process pages incrementally; bound bytes/pages/pixels/memory/time/concurrency. No PDF JavaScript/actions, remote resource fetches, attachment extraction or cloud rendering.
- Deterministic fast path is an optimization for regions it can prove it handles, not the general engine. Improve diagnostics, adaptive preprocessing, segmentation and glyph features; do not merely add ad-hoc template exceptions.
- Evaluate pure-Rust LSTM candidates (`tesseract-core`, `tesseroxide`) and `ocrs` against existing PP-OCRv6 Small. Select at most one general fallback based on identical-corpus results and native/WASM viability. No dependency gets added solely because it compiles.
- PP-OCRv6 Small prototype is not integrated into `clearocr-app`. Explicit checksum-verified model acquisition transport exists, but inference integration and quality/runtime/licensing gates remain open. No silent model download.
- Medium INT8 is not the target production model until static quantization, dynamic-shape compatibility, accuracy, latency and memory are measured. Dynamic INT8 Small currently fails shape compatibility.
- Confidence is a routing signal; use held-out calibration and false-acceptance/coverage analysis. Preserve raw engine scores and route reasons. Disagreement triggers review, not automatic truth selection.
- P9 image understanding, handwriting, table extraction, PDF/A/PDF-UA and macOS remain out of this release scope.

### 4. Implementation sequence

1. Reconcile local/remote changes and create a short branch inventory in the session notes. Confirm this branch has no uncommitted conflicts and keep main stable.
2. Complete APP-003/004: production TypeScript/Vite app and responsive shell. Add web lint/typecheck/unit/build/browser CI; ensure the `/ClearOCR/app/` subpath works.
3. Complete APP-019, then APP-020/021/022: schema migration, browser PDF.js, native PDFium and explicit embedded-text policy. Test raster compatibility and transforms.
4. Complete APP-005/006 bounded intake, queue, page selection and reversible preprocessing, then APP-007 provider registry.
5. Complete APP-027 licensed corpus and reproducible benchmark harness. Freeze source-family split manifests and ground-truth geometry before tuning.
6. Run APP-024 deterministic fast-path upgrade and APP-025 pure-Rust OCR feasibility against the same frozen corpus; record the candidate comparison and select at most one general fallback.
7. Complete APP-008 selected engine integration and APP-026 region-level confidence calibration/routing. Integrate only selected engine(s) through the shared service; PP-OCRv6 is optional and explicit.
8. Complete APP-009 worker/progress/cancel, APP-010 review/editor, APP-011 exports, then APP-023 searchable PDF.
9. Complete APP-012/013/014 history, PWA/offline and explicit model lifecycle.
10. Complete APP-015/016/017 accessibility, mobile QA, desktop host decision, Windows/Linux packages and CLI/server/MCP distribution.
11. Complete APP-028 public-site/docs-hub refresh and production app launch integration. Remove preview/coming-soon messaging only for features that have passed acceptance.
12. Close APP-018: security/licence/reproducible build gates, changelog/release notes, versioned GitHub Release, checksums/SBOM/provenance, merge this consolidated PR into main, verify GitHub Pages deploy, then sync the separate GitHub Wiki from tracked `wiki/` files.

Implement vertical slices with focused commits/PRs where practical, but keep the canonical release plan and tasks in this branch. Do not report a task complete based on compilation alone.

### 5. Required validation

Rust baseline:
```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc --workspace --no-deps
cargo check -p clearocr-wasm --target wasm32-unknown-unknown
```

Also add:
- web package lock, lint, typecheck, unit/component tests, production build and browser E2E;
- browser tests at root and GitHub Pages subpath, including reload, offline behavior and no hidden network egress;
- same licensed OCR corpus for deterministic-only, each fallback, and hybrid route;
- CER/WER, exact-line, recall/IoU, false fast-path acceptance, accepted coverage, fallback/abstention, cold/warm latency, memory and artifact sizes;
- PDF text/image/mixed pages, rotation/CropBox/MediaBox, Unicode, malformed/encrypted input, page abuse, cancellation, resource caps, geometry round trip and searchable-PDF checks in two independent readers;
- clean Windows/Linux install, upgrade, uninstall and CLI/desktop smoke tests;
- no private/copyrighted document fixtures without explicit rights. Keep data provenance and hashes.

### 6. Public release and deployment requirements

At the initial audit, `site/index.html` was early-project marketing copy and `site/app/` was a static interface preview with no OCR, PDF or PWA. APP-003/004 now build the responsive TypeScript/Vite app to `site/app/`; its Run OCR action remains disconnected, and there is no PWA. APP-020 adds experimental local PDF inspection, preview rendering and embedded-text extraction, but does not hand PDF pages to OCR. An opt-in IndexedDB Markdown document library now supports user text, filename-only source references, editable category suggestions, exports and local revisions; this is distinct from OCR job history. Preserve truthful language until capabilities pass their gates.

The Pages workflow now runs the locked Vite build before deploying `site/` on pushes to `main`; ensure website and production `site/app/` assets are part of the final PR. After merge:
- confirm Pages workflow success and inspect the live root, docs hub and `/ClearOCR/app/`;
- validate all relative assets and deep links under the repository subpath;
- verify no CDN-only runtime/model dependencies and no private document egress;
- sync the separate GitHub Wiki repository from `wiki/` and verify parity;
- publish release assets and changelog only for completed capabilities;
- update README, capability matrix, install guides, known limitations and public website to match tested behavior.

### Current truth

The current integrated Web app runs bounded experimental raster OCR in a self-hosted WASM worker and supports PDF.js page rendering, embedded-text extraction, per-page OCR routing and searchable-PDF export. Review, split/merge/order, local Studio storage, explicit model acquisition and the PWA offline/update shell are implemented. PP-OCRv6 Small is integrated behind the optional `inference` feature and shared adapters; model acquisition is explicit and checksum-verified. The 24-fixture Tier-C pilot has rights evidence, family-isolated development/validation/held-out labels, and a descriptive score for its one-family held-out split. Corpus expansion and adequate multi-family evaluation remain open. Native PDFium runtime packaging, Tauri clean-VM QA, GUI release packages, current-source deployment and release consolidation remain open. The deterministic and neural paths remain experimental within their recorded domains; no broad accuracy claim is approved.

## Implementation progress — 2026-12-23

- **Branch reconciliation:** the local worktree began at `8ad6dab` while `origin/release/pdf-application-prep` advanced by 46 documentation/research commits. Preserved those updates in a merge and kept `main` unchanged. The existing `feat/image-understanding` worktree was not modified; P9 remains out of scope.
- **PR #24 / main reconciliation:** merged `origin/main` at `50ee9db81d959d8ce9c4a22cbe52b05c2a7d36dc` into this branch as `e94f943`, retaining the corrected Small FP32 reference and Medium INT8 research-only limitations. The later quantization matrix commit `88c7048` was reconciled as `ca2ce37`. On 2026-12-24, fetched and merged current `origin/main` at `b0e3dea` (including PR #29 and its provider registry, core vision work and updated task evidence) as `14872cf`. The release branch is clean and current with `origin/main`; `origin/release/pdf-application-prep` remains at `b92884a`. Historical release CI `51514111466` and main CI `51515055525` succeeded; the current local merge candidate has not run on GitHub CI.
- **APP-003/004:** added a strict TypeScript/Vite shell with separate shell and local-queue modules, ESLint, lockfile, production Pages build and CI verification. `npm ci && npm run verify` passes. Playwright checked subpath loading, 320/360/768/1280-pixel layouts, navigation, visible focus and no browser console errors.
- **APP-019:** core schema v2 adds raster/PDF page metadata, bounded reversible transforms and explicit OCR/embedded-text provenance. Schema-v1 JSON migration preserves raster coordinate meaning. Core and downstream app/CLI/server/MCP/WASM tests, core Clippy/docs, WASM target check and workspace formatting pass.
- **APP-020 progress:** pinned PDF.js 6.5.438 and self-hosted parser/renderer workers plus CMaps, fonts and WASM assets under `/ClearOCR/app/`. Local PDFs are limited to 64 MiB/500 pages; previews to 2 MP with per-page geometry bounds. `npm run verify` now runs Playwright E2E against a built preview; both tests pass for a generated two-page CropBox/rotation/Unicode fixture, embedded-text extraction, parser/renderer asset requests, same-origin-only network requests, cancellation and malformed input. The parser gets bytes only. This is not full APP-020 acceptance: no PDF-to-OCR handoff, representative corpus, adversarial resource tests, worker-only proof or exact MediaBox/CropBox pair. The public PDF.js page API exposes only its effective visible rectangle, so schema geometry is not fabricated.
- **APP-021 progress:** commit `218533f` adds `clearocr-pdf` with `pdfium-render` 0.9.8 and `pdfium_8179` bindings, explicit library-path binding, bounded PDF/page/render limits, embedded-text extraction, RGBA raster output and shared transforms. Three unit tests pass. A gated integration test passes against an explicitly downloaded Linux PDFium 8179 archive (SHA-256 `b4766a6bf2856efbcc6c3cc7d6ae9022bdc6bb36ddc1acdd92d1f1873f773f4b`) for two-page text extraction, rotated page rendering and geometry. This binary is local validation evidence only, not a selected or shipped runtime. Formatting and crate Clippy pass. Windows integration, shipped binary hashes/notices, malformed/encrypted behavior and installation remain open.
- **Validation after main reconciliation (2026-12-24):** `cargo fmt --all -- --check` passes. Individual `cargo clippy -p <crate> --all-targets -- -D warnings`, `cargo test -p <crate>`, and `cargo doc -p <crate> --no-deps` passed for all nine workspace crates (`clearocr-app`, `clearocr-classical`, `clearocr-core`, `clearocr-model`, `clearocr-cli`, `clearocr-server`, `clearocr-mcp`, `clearocr-wasm`, and `clearocr-pdf`). Counts: 209 tests passed; the PDFium runtime integration test was ignored because `CLEAROCR_PDFIUM_PATH` was not configured in this session. `cargo check -p clearocr-wasm --target wasm32-unknown-unknown` and `cargo check -p clearocr-pdf --target x86_64-pc-windows-gnu` passed. `npm run verify` passed (lint, typecheck, production build, Pages asset-path checks and five Chromium E2E tests). Exact `--workspace` invocations remain unrun: the host policy requires the managed queue for workspace-wide validation, and its configured allowlist rejects this repository path. Native Windows/Linux installation, current pinned-PDFium runtime integration, representative/adversarial PDF corpus, and browser worker-isolation remain unverified. APP-020/021/022 and PDF intake/geometry work remain incomplete; APP-027 corpus/benchmark and the APP-024/025/026 OCR pipeline gates remain required before production engine selection.

## Application workflow progress — 2026-12-24

- **APP-012 partial implementation:** added an explicit opt-in local Markdown library in IndexedDB with create/import, safe Markdown preview/editor, filename-derived categories that can be overridden, Markdown/TXT exports, source-filename-only image/PDF references, per-document revisions, restore, delete and erase controls. It does not store original image/PDF bytes or imply OCR output. Browser storage is not encrypted and may be evicted. `npm run verify` passes five Chromium E2E scenarios, including reload persistence, revision restore, filename classification and filename-only source references. Quota/eviction behavior and OCR job/result integration remain open.
- **APP-028 progress:** shared `clearocr-site-nav` and `clearocr-site-footer` components now drive the landing page, docs hub and app. All share Home/Docs/GitHub navigation; the footer has project, app, docs, roadmap, licensing, contribution and release links. The landing page says the browser app is an experimental local preview. Shared links were inspected on served landing/docs routes; app production output and E2E pass at `/ClearOCR/app/`. Deployment and release acceptance remain open.

## Release delivery evidence — 2026-12-24

- PRs #33–#38 were merged. `main` is at `24316d13ce7ac2637b31371e3ee57e69a5f52b80`; release source tag `v0.1.0-beta.1` points to `ab5293f97477ac0380ef3b2f5eba180c6bf14968`. GitHub Pages deployment `51661662189` and release workflow run `51673048879` succeeded.
- Published release: [v0.1.0-beta.1](https://github.com/aliasfoxkde/ClearOCR/releases/tag/v0.1.0-beta.1). It contains Linux x64/arm64 and Windows x64 CLI+MCP archives, a WASM package, a static web preview, two CycloneDX SBOMs, manifests, notices, release notes and SHA256SUMS. All 18 checksummed assets passed `sha256sum -c`; GitHub REST attestation records were present for all 18 digests. The local GitHub CLI (2.46.0) lacks `gh attestation`, so client-side CLI verification was unavailable.
- Linux x64 archive smoke check passed: `clearocr --version` reported `clearocr 0.1.0`; `clearocr-mcp` returned a valid initialize response. No macOS package was produced: the Intel build started but did not finish within the hosted runner window, and the ARM job did not acquire a runner. macOS remains unavailable.
- Live Pages checks returned HTTP 200 and showed the updated landing page, docs hub and Studio at `/ClearOCR/app/`. The landing page links to Studio and the project; app, docs and footer share navigation/footer components.
- `npm run verify` passed lint, typecheck, production build, Pages-subpath asset checks and five Chromium E2E tests. `actionlint .github/workflows/release.yml` and Python compile of the packaging script passed. Rust CI on merged PRs passed workspace fmt/Clippy/test/docs and WASM checks.
- The release is a developer preview. Browser OCR, OCR job/result history, native desktop GUI, native PDFium shipping, searchable PDF export and PWA/offline support are not delivered. PDF inspection is experimental. Neural model acquisition is explicit and checksum-verified, but PP-OCRv6 inference remains unintegrated. Existing quality and acceptance gaps remain; see the task ledger and capability matrix.
- Scriptum Studio-inspired interface notes are in `APP_UX_AND_INTERACTION.md`; implemented scope is source provenance, editable classification/tags, Markdown editing, revision restore and exports. Region comparison, OCR-region review and export preview remain planned.
- Impeccable findings on `web/index.html` and `web/styles.css` were marked attribution unknown. Running the current detector on both files returned no findings; no ignore/suppression was added.
