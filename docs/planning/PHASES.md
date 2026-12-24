# Phase Plan and Exit Gates

All phases are sequential at the gate level, but research, documentation, corpus preparation, and independent test infrastructure may proceed in parallel when dependencies are explicit. The active product/release ordering is governed by [RELEASE_PREPARATION_PLAN.md](RELEASE_PREPARATION_PLAN.md); PDF adapter decisions are governed by [ADR-0006](../decisions/ADR-0006-pdf-support-architecture.md).

## Phase 0 — Foundation and scope

**Outcome:** a coherent project contract, licensing boundaries, task ledger, contribution rules, and measurable MVP definition.

Work: product scope, non-goals, application MIT license, model/dataset/dependency license policy, docs structure, security disclosure, issue/PR templates, task IDs, ADR process.

Exit: no unresolved P0 scope conflict; license separation documented; templates valid; active plan/task indexes agree.

## Phase 1 — Runnable Rust workspace

**Outcome:** a minimal, tested, reproducible workspace with explicit application workflow contracts and a deterministic reducer/effect model.

Work: root Cargo workspace, toolchain, minimal crate boundaries, shared error/config/result types, application job state, actions/events, pure reducer transitions, effect commands, typed failures, transition tests, and CI/developer commands. Keep large image/model artifacts outside reducer state. Begin with an application state module; do not create a standalone state crate by default.

Exit: clean checkout builds and tests on supported CI; all valid/invalid state transitions and invariants are tested without running OCR; effects are separate from reducers; docs match actual commands; no placeholder crate is represented as implemented.

## Phase 2 — Image ingestion and deterministic preprocessing

**Outcome:** safe, deterministic image input and normalized raster representation.

Work: decode supported raster formats and multi-page PDFs; validate bytes, metadata, page geometry and resource limits; render PDF pages incrementally; color conversion, grayscale, thresholding, denoise and deskew experiments.

Exit: fixtures produce stable normalized output; malformed and oversized files fail safely; preprocessing benchmark and image-quality matrix exist.

## Phase 3 — Deterministic fast path and segmentation

**Outcome:** a useful bounded fast path for a measured narrow domain, with explicit abstention outside it.

Work: image diagnostics, adaptive thresholding, deskew/morphology where useful, connected components, projection profiles, line/word segmentation, split/merge hypotheses, glyph normalization, interpretable features/templates, spacing and reading order.

Exit: deterministic-only corpus meets predeclared slice-specific CER/WER, segmentation and false-acceptance thresholds; ambiguous/unsupported cases abstain; performance and accepted coverage are measured.

## Phase 4 — General OCR provider and selective routing

**Outcome:** a selected general CPU/WASM fallback and a calibrated region-level router.

Work: compare pure-Rust LSTM candidates and model-backed alternatives on an identical corpus; provider lifecycle; confidence evidence; held-out calibration; false-fast-path-acceptance/coverage analysis; route reason codes; abstention.

Exit: one engine decision is documented; thresholds are selected on validation data; false acceptance, coverage, fallback and abstention are separately reported; router never silently upgrades uncertainty to accepted text.

## Phase 5 — Optional neural model runtime

**Outcome:** optional neural OCR provider integrated through the engine registry, with reproducible PP-OCRv6 Small artifact inventory and measured runtime/quality.

Work: license audit, exact PP-OCRv6 artifact manifest, ONNX compatibility, runtime adapter, native/browser parity, explicit model acquisition, supplied quantized models and INT8 experiments only when supported.

Exit: model downloads are explicit and hash-verified; parity tests pass; accuracy/latency/peak-memory/model-size table exists; unsupported components fail clearly.

## Phase 6 — CLI, HTTP API, MCP

**Outcome:** consistent automation interfaces over shared core.

Work: CLI commands and exit codes; localhost-only opt-in HTTP service; API schema/versioning; MCP tool contracts; input validation and integration tests.

Exit: same fixtures and outputs across adapters; no accidental public bind; API/MCP behavior and security docs complete.

## Phase 7 — Browser CSR/WASM

**Outcome:** browser app runs OCR locally and works offline after assets are available.

Work: wasm boundary, worker execution, PDF.js parsing/rendering worker, file/page import, progress/cancel, results, export, explicit model management, storage controls, CSP/CORS and browser matrix.

Exit: no document payload leaves browser in default flow; offline reload test passes; memory and performance measured on desktop and mobile-class devices; graceful fallback when browser APIs are unavailable.

## Phase 8 — Packaging and release

**Outcome:** supported platforms, installable artifacts, security and license evidence, release QA.

Work: Windows/Linux packaging (macOS deferred), pinned PDFium runtime packaging, optional mobile validation, SBOM, dependency audit, fuzzing, reproducible builds, checksums/signatures, release notes and support policy.

Exit: exact release commit passes required CI; artifacts tested on clean environments; all notices/model manifests included; known limitations published.

## Gate policy

A phase is not complete because its code was merged. It closes only when the exit criteria have reproducible evidence linked from task receipts or release records. Any gate exception must be explicit, scoped, approved, and recorded in an ADR or release waiver.
