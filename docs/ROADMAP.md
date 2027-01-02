# ClearOCR Roadmap

Roadmap milestones are evidence-gated. Detailed work is in [TASKS.md](TASKS.md); phase exit criteria are in [docs/planning/PHASES.md](planning/PHASES.md). The active PDF-first implementation sequence and release priorities are in [RELEASE_PREPARATION_PLAN.md](planning/RELEASE_PREPARATION_PLAN.md), with the concise agent entry point at [RELEASE-PREPARATION-HANDOFF.md](session/RELEASE-PREPARATION-HANDOFF.md).

| Milestone | Phase | Outcome | Gate |
|---|---:|---|---|
| M0 | 0 | Scope, licences, governance and docs | Merged |
| M1 | 1 | Runnable Rust workspace and app foundation | Linux/Windows CI, tests, lint, docs and WASM pass |
| M2 | 2 | Safe image ingestion and deterministic preprocessing | Decode/resource limits and malformed-input tests |
| M3 | 3 | Constrained classical OCR | Corpus meets CER/WER and false-acceptance targets |
| M4 | 4 | Confidence and selective fallback | Calibration, abstention and fallback measured |
| M5 | 5 | Optional license-cleared neural OCR | Exact licences, hashes, runtime compatibility and parity |
| M6 | 6 | CLI, local HTTP API and MCP | Shared contract and adapter tests |
| M7 | 7 | Browser/WASM OCR application | Worker, review, privacy, offline and mobile/browser matrix |
| M8 | 8 | Windows/Linux application release | Clean-install QA, SBOM, notices, provenance and assets |
| P11 | Productization | Complete OCR workflow, PWA, responsive UX and desktop packages | P11 acceptance criteria and release gates |

## Current status

- M0 governance/docs is merged.
- M1 Rust workspace/adapters are merged; Linux/Windows/WASM CI is green on current main. M1 gate satisfied.
- Static marketing/docs are under site/. GitHub Pages is enabled with Actions as the source; the site is live at `https://aliasfoxkde.github.io/ClearOCR/`.
- site/app runs the experimental deterministic OCR end to end (bounded raster queue, self-hosted WASM worker with cancel/progress, synchronized region review overlay with split/merge/delete/reorder, TXT/Markdown/JSON/searchable-PDF export). A PWA offline shell precaches the app shell without caching document content. The PDF workbench (page navigation, page-range selection, bounded raster rendering, embedded-text extraction with provenance) is connected.
- Deterministic recognizer remains experimental 5×7 glyph templates for clean high-contrast Latin (upper/lower) and digits. Segmentation upgraded 2026-12-24 (PR #27): overlap-based line grouping, touching-glyph valley splitting, and line/space structure; 83.7% exact-line on the synthetic baseline. Image-quality diagnostics are wired into the result contract (PR #30). Web raster preprocessing (rotate/crop/scale/grayscale/threshold/brightness/contrast) is merged.
- PP-OCRv6 Small is integrated into `clearocr-app` behind the `inference` feature (`ppocrv6-small-neural` in `EngineRegistry`), exposed via CLI/HTTP/MCP adapters. The explicit model download transport is implemented (PR #32: SHA-256 verify, atomic install, quota, bounded retry, CLI `model fetch|status|clear|license`). Neural inference is opt-in and never automatic. The Tier-C corpus is rights-reviewed and expanded to 50 fixtures / 3775 lines across 5 public-domain families with frozen family-isolated splits; PP-OCRv6 Small FP32 benchmark validation is recorded (held-out recall 1.000, exact-line 0.980, CER 0.0011).
- PDF is a first-class v1 input target. Browser PDF.js is integrated; native PDFium remains a contract/render prototype gated on a separately supplied, version-matched PDFium runtime.
- P11 is complete: all APP-001–028 tasks DONE and v0.6.0 published 2026-12-29 (full non-prerelease release, checksum-verified assets, live Pages, synced wiki). Documented limitations remain: macOS arm64 assets excluded (runner capacity), Windows PDFium load validation closed via a dedicated CI gate (APP-021, PR #84; packaging/notice closure still open), APP-024 fast-path upgrade corpus gate measured and closed as blocked (Tier-B measurement 2027-01-02: 5×7 engine exact-line accuracy 0 on real-font renders; template-matched corpus would be circular — neural fallback is the production path), APP-026 classical router low-risk acceptance impossible on real scans (neural fallback is the production path).
- The expanded OCR plan adds deterministic fast-path improvements, a pure-Rust LSTM/ocrs feasibility comparison (ADR-0005) and confidence-gated region routing. The router is implemented and measured on Tier-A and Tier-C data with validation-only threshold calibration recorded; low-risk acceptance on the 5×7 classical path is impossible on real scans (geometry-limited coverage), so the neural fallback is the production path.
- PDF remains first-class v1 input. The release end-state includes a functional web app at `/ClearOCR/app/`, refreshed public website/docs, Windows/Linux artifacts, published GitHub Wiki sync and a versioned GitHub Release. The current release is `v0.7.0` (2026-12-31) with SHA-256 checksums, CycloneDX SBOMs and provenance attestations.

## Proposed post-MVP extensions (not release gates)

| Track | Outcome | Entry criteria |
|---|---|---|
| P9 — Image understanding | Deterministic image diagnostics, optional image/document classification, multi-label tagging and user annotations; later layout and region analysis | OCR MVP remains independently shippable; taxonomy, licensed corpus, capability contract and runtime feasibility are validated |
| P12/P13 — Productivity workbench and structured extraction | Review Mode, profiles/history, ClearOCR document IR, source-linked structured extraction and optional installed-only automation | P11 release acceptance; P13 contract changes additionally require schema-v2 audit and migration ADR |

**P12/P13 status (2026-12-31):** P12 is complete (all P12-001–012 DONE, Web-slice evidence). P13 is complete: IR/extraction/parity (P13-001–007, P13-015), CLI profile validate (P13-008 partial), HTTP workflow/job API (P13-009), MCP workflow tools (P13-010), folder watch and batch scan (P13-011: `clearocr watch` for OS-scheduler invocation, 15 acceptance tests), and the P0 structured-IR security gate (P13-014: four defects closed, 29 regression tests) implemented. P13-012 evaluation completed 2026-12-31: no demonstrated format/quality gap; no adapter. P13-013 spike completed 2026-12-31: OpenCodifier MCP server cache bug blocks reliable integration; no integration, revisit after upstream fix.

P9 is an optional extension, not a new dependency for M0–M8. Its detailed design and atomic execution tasks are in [IMAGE_UNDERSTANDING.md](planning/IMAGE_UNDERSTANDING.md) and [P9 task specification](tasks/P9-image-understanding.md).

## Optional research tracks (not MVP/release gates)

| Track | Outcome | Gate |
|---|---|---|
| P10 — PaddleOCR ecosystem | Establish whether PP-OCRv6, PaddleOCR.js and selected document-analysis components are a good fit for native CPU and browser use | Verified artifacts/licenses, representative corpus, native/browser proof-of-concepts and comparative benchmark |

P10 does not make PaddleOCR a dependency and does not delay M0–M8. See [ecosystem research](knowledge/PADDLEOCR_ECOSYSTEM.md), [atomic tasks](tasks/P10-paddleocr-integration-spike.md), and [agent handoff](session/PADDLEOCR-IMPLEMENTATION-HANDOFF.md).

**P9 status (2026-12-22):** the deterministic path is implemented and verified — image metadata, quality diagnostics, attribute tags, a bounded taxonomy, an optional (disabled) classifier boundary, shared analysis service across CLI/HTTP/MCP/WASM, browser label presentation with local user annotations, bounded batch analysis, and a security/performance/release gate. Learned classification remains **disabled** pending a licensed corpus and a candidate that passes the quality/license/runtime gates; layout/region detection is **design-only**. Evidence: [VISION_BENCHMARK.md](knowledge/VISION_BENCHMARK.md), [VISION_RELEASE_GATE.md](knowledge/VISION_RELEASE_GATE.md).

## Constraints

No general OCR claims without representative corpus evidence. Scores are not probabilities until calibrated. Models remain optional, explicitly acquired, checksum-verified and separately licensed. Browser/native share one contract. Primary processing stays local. macOS is deferred. A phase closes only with reproducible evidence.
