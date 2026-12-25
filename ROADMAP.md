# ClearOCR Roadmap

Roadmap milestones are evidence-gated. Detailed work is in [TASKS.md](TASKS.md); phase exit criteria are in [docs/planning/PHASES.md](docs/planning/PHASES.md). The active PDF-first implementation sequence and release priorities are in [RELEASE_PREPARATION_PLAN.md](docs/planning/RELEASE_PREPARATION_PLAN.md), with the concise agent entry point at [RELEASE-PREPARATION-HANDOFF.md](docs/session/RELEASE-PREPARATION-HANDOFF.md).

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
- M1 Rust workspace/adapters are merged; Linux/Windows/WASM CI is green on current main (`43e01d6`). M1 gate satisfied.
- Static marketing/docs are under site/. GitHub Pages is enabled with Actions as the source; the site is live at `https://aliasfoxkde.github.io/ClearOCR/`.
- site/app includes experimental local raster OCR through a WASM worker plus PDF inspection and an opt-in Markdown library. A selected PDF page or ordered range of up to 20 pages can be queued as bounded rasters for OCR; exact PDF-point geometry remains incomplete. Production OCR, full editing/export and PWA workflows remain incomplete.
- Deterministic recognizer remains experimental 5×7 glyph templates for clean high-contrast uppercase Latin/digits. Segmentation upgraded 2026-12-24 (PR #27): overlap-based line grouping, touching-glyph valley splitting, and line/space structure; 83.7% exact-line on the synthetic baseline.
- A PP-OCRv6 Small native ONNX inference prototype exists in `clearocr-model`; it is not yet integrated into `clearocr-app`, and model acquisition is incomplete. Production use remains gated on exact artifact/licence/runtime review and real-world corpus validation.
- PDF is a first-class v1 input target. Browser PDF.js inspection and an optional `clearocr-pdf` PDFium adapter exist; PDF-to-OCR orchestration and pinned native runtime packaging remain open.
- P11 is the active productization/release plan. P9 image understanding remains post-v1. P10 PaddleOCR feasibility produced a native inference prototype and browser proof-of-concept; model download transport and application-service integration remain incomplete. APP-001/002 are implemented.
- Current P11 browser work adds bounded image intake, tonal and right-angle rotation preparation with raster source mapping, experimental WASM-worker OCR with tested restart after worker failure, source-linked line edits with rerun confirmation, copy/TXT/versioned JSON export, and selected-page/range PDF raster queueing. APP-005/009/010/011 remain in progress; production engine, PDF source-point mapping, full review/export and release gates remain open. APP-027's manifest validator is compiled into core and checks source-family splits, path safety, declared counts and fixture hashes; representative licensed corpus evidence remains unavailable.
- The expanded OCR plan adds deterministic fast-path improvements, a pure-Rust LSTM/ocrs feasibility comparison and confidence-gated region routing. The selected engine is not decided until same-corpus native/WASM evidence exists.
- PDF remains first-class v1 input. The release end-state includes a functional web app at `/ClearOCR/app/`, refreshed public website/docs, Windows/Linux artifacts, published GitHub Wiki sync and a versioned GitHub Release.

## Proposed post-MVP extensions (not release gates)

| Track | Outcome | Entry criteria |
|---|---|---|
| P9 — Image understanding | Deterministic image diagnostics, optional image/document classification, multi-label tagging and user annotations; later layout and region analysis | OCR MVP remains independently shippable; taxonomy, licensed corpus, capability contract and runtime feasibility are validated |

P9 is an optional extension, not a new dependency for M0–M8. Its detailed design and atomic execution tasks are in [IMAGE_UNDERSTANDING.md](docs/planning/IMAGE_UNDERSTANDING.md) and [P9 task specification](docs/tasks/P9-image-understanding.md).

## Optional research tracks (not MVP/release gates)

| Track | Outcome | Gate |
|---|---|---|
| P10 — PaddleOCR ecosystem | Establish whether PP-OCRv6, PaddleOCR.js and selected document-analysis components are a good fit for native CPU and browser use | Verified artifacts/licenses, representative corpus, native/browser proof-of-concepts and comparative benchmark |

P10 does not make PaddleOCR a dependency and does not delay M0–M8. See [ecosystem research](docs/knowledge/PADDLEOCR_ECOSYSTEM.md), [atomic tasks](docs/tasks/P10-paddleocr-integration-spike.md), and [agent handoff](docs/session/PADDLEOCR-IMPLEMENTATION-HANDOFF.md).

**P9 status (2026-12-22):** the deterministic path is implemented and verified — image metadata, quality diagnostics, attribute tags, a bounded taxonomy, an optional (disabled) classifier boundary, shared analysis service across CLI/HTTP/MCP/WASM, browser label presentation with local user annotations, bounded batch analysis, and a security/performance/release gate. Learned classification remains **disabled** pending a licensed corpus and a candidate that passes the quality/license/runtime gates; layout/region detection is **design-only**. Evidence: [VISION_BENCHMARK.md](docs/knowledge/VISION_BENCHMARK.md), [VISION_RELEASE_GATE.md](docs/knowledge/VISION_RELEASE_GATE.md).

## Proposed productivity expansion (not P11 release gates)

| Track | Outcome | Entry criteria |
|---|---|---|
| P12 — Productivity workbench | Review Mode, uncertainty navigator, page manager, split/merge, cleanup, export profiles, local search and portable workflows | P11 completes; user workflows and priorities are validated |
| P13 — Structured extraction and Local automation | Rust-native document IR, tables/forms/field templates, source-linked validation, CLI/profile execution, optional API/MCP and opt-in folder automation | P12 foundations; schema migration and provider/license/resource gates pass |
| P14 — Advanced workflows | Document comparison, smarter boundary suggestions, advanced extraction and optional semantic providers | Demonstrated demand, licensed corpus and measurable product benefit |

These are proposed extensions, not current implementation claims. Read the [productivity workbench plan](docs/planning/PRODUCTIVITY_WORKBENCH.md), [document IR plan](docs/planning/DOCUMENT_IR_AND_EXTRACTION.md), [Web/Local architecture](docs/planning/WEB_AND_LOCAL_AUTOMATION.md), [research](docs/knowledge/PRODUCTIVITY_RESEARCH.md), [capability matrix](docs/planning/PRODUCTIVITY_CAPABILITY_MATRIX.md), [validation plan](docs/planning/PRODUCTIVITY_VALIDATION.md), [P12/P13 tasks](docs/tasks/P12-P13-productivity.md) and [concise handoff](docs/session/PRODUCTIVITY-WORKBENCH-HANDOFF.md). ADR-0007 records the proposed static Web + optional installed Local boundary.

## Constraints

No general OCR claims without representative corpus evidence. Scores are not probabilities until calibrated. Models remain optional, explicitly acquired, checksum-verified and separately licensed. Browser/native share one contract. Primary processing stays local. macOS is deferred. A phase closes only with reproducible evidence.
