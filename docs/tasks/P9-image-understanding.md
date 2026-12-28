# P9 — Image Understanding: Classification, Labels and Visual Metadata

**Status:** In progress — deterministic path implemented and verified; learned classification disabled pending corpus/model gates; layout/detection design-only.  
**Scope:** Post-MVP optional image analysis beside OCR  
**Design brief:** [Image Understanding plan](../planning/IMAGE_UNDERSTANDING.md)

All tasks retain deterministic-first, local-first and explicit-model-acquisition constraints. Task IDs use VIS to avoid collision with existing IMG image-ingestion tasks.

## VIS-001 — Capability boundaries and result contract
- Priority: P1 · Complexity: M · Dependencies: IMG-001, WS-001
- Files: planning brief, core/application domain types and contract tests.
- Define separate types for image metadata, deterministic diagnostics, image-level classification, tags, user annotations, detection regions and layout regions.
- Define taxonomy IDs/versioning, hierarchical labels, multi-label semantics, unknown/abstention, raw scores, calibration status, source/provenance and coordinate conventions.
- Keep predictions separate from user labels and deterministic metadata.
- Tests: serialization round-trip, unknown labels, duplicates, taxonomy mismatch, invalid scores, coordinate bounds and provenance invariants.
- Acceptance: documented deterministic API contract; no model-specific types leak into the shared domain.

## VIS-002 — Deterministic metadata and quality diagnostics
- Priority: P1 · Complexity: M · Dependencies: VIS-001, IMG-002, IMG-003
- Files: image/core diagnostics module, unit tests and benchmarks.
- Derive dimensions, aspect ratio, format/color characteristics and available orientation metadata.
- Evaluate deterministic brightness, contrast, sharpness/blur, skew, clipping and likely text-scale estimates. Never fabricate DPI or ground-truth quality.
- Preserve source-coordinate mapping if diagnostic transforms are added later.
- Tests: synthetic fixtures with controlled brightness, contrast, blur, rotation and geometry; pathological inputs; determinism.
- Acceptance: no model weights required; bounded/reproducible diagnostics; unavailable estimates reported as unavailable.

## VIS-003 — Taxonomy and corpus feasibility study
- Priority: P0 · Complexity: M · Dependencies: VIS-001
- Files: knowledge note, corpus manifest schema and evaluation scripts/docs.
- Validate proposed labels against user workflows; identify ambiguous/overlapping labels and class hierarchy.
- Identify legally usable datasets or establish a permissioned corpus. Record provenance, license, splits and hashes.
- Define annotation rules and measure inter-annotator agreement for ambiguous classes.
- Tests: taxonomy and manifest validation.
- Acceptance: each evaluated label has sufficient licensed examples and annotation rules, or is deferred. Do not invent corpus availability.

## VIS-004 — Baseline benchmark harness
- Priority: P1 · Complexity: M · Dependencies: VIS-003
- Files: benches, scripts and classification research note.
- Produce deterministic-only metadata/diagnostic baseline and a classifier benchmark harness.
- Capture per-class precision/recall/F1, macro/micro-F1, confusion matrix, threshold/abstention behavior, cold/warm latency, throughput, memory and artifact size.
- Record hardware, OS, runtime, compiler, corpus revision, commands and repetitions.
- Acceptance: reproducible report format and baseline on a fixed licensed split. Synthetic images test contracts, not semantic accuracy.

## VIS-005 — Classifier candidate evaluation
- Priority: P1 · Complexity: L · Dependencies: VIS-003, VIS-004, MOD-001
- Files: research note, model manifests and benchmark reports.
- Compare compact fixed-taxonomy classifiers and OCR/text-assisted heuristics. MobileNet-family or EfficientNet-Lite are candidate backbones only when task-specific data and model terms are suitable.
- Verify whether generic pretrained labels can meet the target use case; do not assume they can classify receipts/forms/invoices.
- Record model revision, weights, operators/opset, preprocessing, label mapping, license, hashes and runtime compatibility.
- Acceptance: evidence-backed recommendation. If no candidate meets quality/license/runtime requirements, leave classification disabled and retain deterministic diagnostics.

## VIS-006 — Optional classifier runtime adapter
- Priority: P1 · Complexity: L · Dependencies: VIS-005, MOD-002, MOD-003
- Files: existing optional-model crate and tests; split only with documented need.
- Add a narrow interface for image-level multi-label prediction, explicit model identity and typed failures.
- Verify artifact checksums and runtime compatibility. No implicit network access/download.
- Keep tensors, sessions and image buffers out of reducers and serializable state.
- Tests: fake/unavailable provider, missing/corrupt artifact, unsupported operator, invalid output shape, panic-free error mapping and deterministic fixture output.
- Acceptance: disabled mode works without artifacts; runtime is swappable; model failure does not corrupt OCR output.

## VIS-007 — Shared application analysis service
- Priority: P1 · Complexity: M · Dependencies: VIS-002, VIS-006
- Files: application crate, shared contracts and integration tests.
- Add a shared operation returning image metadata, diagnostics and optional labels while preserving the existing OCR operation.
- Support explicit analysis options; avoid unexpected expensive inference by default.
- Allow OCR and classification independently or combined without duplicate decoding where safe.
- Tests: orchestration, disabled model, deterministic-only result, model failure isolation, resource/input limits.
- Acceptance: one service backs all adapters; existing OCR behavior remains compatible.

## VIS-008 — CLI, HTTP and MCP adapters
- Priority: P1 · Complexity: M · Dependencies: VIS-007, IF-001, IF-002
- Files: CLI, server, MCP adapter, API schema and adapter tests.
- Add explicit image-analysis/classification commands and API/tool operations; document limits and capability discovery.
- Preserve loopback-only default HTTP binding and explicit model policy.
- Tests: CLI outputs/exit codes, HTTP schema/validation/errors, MCP client interoperability and adapter parity.
- Acceptance: same contract/provenance across adapters; no adapter owns model/taxonomy policy.

## VIS-009 — Browser/WASM integration
- Priority: P1 · Complexity: L · Dependencies: VIS-007, WEB-001, MOD-002
- Files: WASM binding, web worker, browser UI and browser tests.
- Expose diagnostics and optional classification through the shared service.
- Run inference off the UI thread; add progress/cancellation where supported.
- Validate operators, memory, worker lifecycle and offline behavior.
- Tests: browser fixture parity, oversized inputs, unavailable model, worker failure/cancellation and offline reload after explicit caching.
- Acceptance: responsive browser; local-only default flow; claim only tested model/runtime combinations.

## VIS-010 — Label presentation and user annotations
- Priority: P1 · Complexity: M · Dependencies: VIS-001, VIS-007, WEB-001
- Files: web UI, annotation contract, persistence/export tests and wiki.
- Show label source, taxonomy, model and calibrated/uncalibrated score semantics.
- Support user add/edit/remove without mutating predictions. Define explicit local persistence/export and deletion.
- Tests: model/user label isolation, persistence round-trip, deletion, malformed imports and safe rendering.
- Acceptance: users can inspect/correct tags; no upload or training by default.

## VIS-011 — Batch analysis and quality-assisted OCR routing
- Priority: P2 · Complexity: L · Dependencies: VIS-007, VIS-008, VIS-009
- Files: application orchestration, adapters and benchmarks.
- Add bounded batch processing with explicit concurrency, progress, cancellation and per-item errors.
- Evaluate whether diagnostics/classes improve preprocessing recommendations or OCR fallback selection.
- Keep suggestions advisory until validation demonstrates a safe automatic policy.
- Tests: mixed batch failures, cancellation, resource quotas, deterministic routing and output ordering.
- Acceptance: measured quality/workflow improvement; no unbounded queue or hidden upload.

## VIS-012 — Layout analysis and region detection (separate follow-on)
- Priority: P2 · Complexity: XL · Dependencies: VIS-001, VIS-003, VIS-005, MOD-002
- Files: separate design/task proposal before implementation.
- Evaluate text/table/figure/layout detection with normalized geometry and coordinate transforms.
- Keep detection outputs separate from image-level tags and OCR results.
- Define taxonomy, box/polygon geometry, overlap semantics, IoU/mAP metrics and representative datasets.
- Acceptance: do not implement until use case, legal dataset, runtime path and thresholds are approved.

## VIS-013 — Security, performance and release gate
- Priority: P1 · Complexity: M · Dependencies: VIS-002 through VIS-010
- Files: security review, model/license register, performance reports and user documentation.
- Verify resource limits, concurrency caps, provenance/checksums, license notices and no-network guarantees.
- Audit logs/errors for image bytes, OCR text and user annotations.
- Validate native CPU and target browser/WASM combinations.
- Acceptance: quality/performance evidence and release checklist; remain opt-in and disabled where evidence is incomplete.

## Execution notes

- VIS-001 and VIS-003 may proceed as design/research tasks in parallel.
- P9 must not block OCR MVP milestones.
- Do not commit model binaries; use pinned manifests and explicit checksum-verified acquisition.
- Avoid a new crate until a real dependency/platform boundary justifies it.
- Update docs/TASKS.md and docs/ROADMAP.md with status changes.

## Execution status (2026-12-22)

Implemented and verified on branch `feat/image-understanding` (worktree
`ClearOCR-image-understanding`), based on the planning branch:

- **VIS-001 … VIS-011, VIS-013:** complete. Deterministic metadata, quality
  diagnostics, taxonomy, corpus manifest schema, benchmark harness, optional
  classifier boundary (disabled), shared analysis service, CLI/HTTP/MCP/WASM
  adapters, browser UI with local user annotations, bounded batch analysis, and
  the security/performance/release gate are implemented with tests.
- **VIS-012:** design-only note recorded
  ([VISION_LAYOUT_DETECTION.md](../knowledge/VISION_LAYOUT_DETECTION.md)); not
  implemented, per its acceptance gate.
- **Learned classification remains disabled.** No model is bundled, enabled, or
  downloaded. It stays disabled until a candidate passes the quality/license/
  runtime gates in [VISION_CLASSIFIER_EVALUATION.md](../knowledge/VISION_CLASSIFIER_EVALUATION.md).
- Evidence: [VISION_BENCHMARK.md](../knowledge/VISION_BENCHMARK.md),
  [VISION_RELEASE_GATE.md](../knowledge/VISION_RELEASE_GATE.md).
