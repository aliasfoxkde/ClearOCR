# Image Understanding: Classification, Labels and Visual Metadata

**Status:** Proposed post-MVP capability plan; no implementation is implied  
**Created:** 2026-12-22  
**Execution index:** [P9 — Image Understanding](../tasks/P9-image-understanding.md)

## Recommendation

Extend ClearOCR with a small, local-first image-understanding layer that describes an input and improves OCR routing. Do not turn the OCR engine into a generic multimodal/document-understanding platform.

Prioritize: (1) deterministic image diagnostics and metadata, (2) image/document classification with a bounded taxonomy, (3) multi-label tagging with model predictions kept separate from user annotations, (4) OCR-aware layout analysis, and (5) object/region detection only when there is a demonstrated use case and a suitable dataset.

This is a post-MVP extension. It must not delay or weaken deterministic OCR, safe image ingestion, confidence/abstention, or the optional OCR fallback milestones.

## 1. Capability boundaries

| Capability | Output | Priority | Notes |
|---|---|---:|---|
| Image metadata | Dimensions, format, color mode, orientation metadata | P0 | Deterministic; report source metadata accurately. |
| Image quality diagnostics | Blur/sharpness, contrast, brightness, skew, estimated text scale, clipping warnings | P0 | Deterministic signals; estimates are not ground truth. |
| Image/document classification | One or more whole-image classes | P1 | Fixed, versioned taxonomy; allow unknown/abstain. |
| Image tagging | Multiple whole-image labels and attributes | P1 | Separate deterministic tags, model predictions and user labels. |
| OCR-aware routing hints | Rotate, deskew, enhance contrast, use neural OCR | P1 | Advisory first; no hidden actions. |
| Document layout analysis | Text blocks, columns, tables, figures, headers, reading order | P2 | Separate geometry/layout capability. |
| Object/region detection | Boxes or polygons with labels | P2 | Separate model and API; require a defined use case. |
| Semantic extraction / visual Q&A | Answers or structured meaning | Later / out of scope | Different quality, privacy and provenance contract. |

### Initial taxonomy proposal

Start with a small hierarchy describing the image/input type rather than the meaning of its text:

- document.page
- document.receipt
- document.invoice
- document.form
- document.letter
- document.book_page
- document.whiteboard
- document.presentation
- document.screenshot
- document.chart_or_graph
- document.table
- image.photo
- image.diagram
- image.other
- unknown

Some labels overlap: a page may also be an invoice; a screenshot may contain a chart. Use multi-label semantics, parent/child relationships and explicit exclusivity rules instead of forcing every input into one class. Treat this as a proposal; validate class usefulness and data availability before freezing it.

Do not assume generic ImageNet labels can identify receipts, invoices, forms or screenshots. Those require task-relevant training/evaluation data, OCR-derived features, or both.

### Do not conflate these capabilities

- **Classification:** image-level labels; no coordinates.
- **Tagging:** multi-label image-level attributes.
- **Detection:** localized objects/regions with geometry.
- **OCR:** text content and text-region geometry.
- **Layout analysis:** semantic roles and relationships among regions.
- **User annotation:** user-authored labels/corrections, never silently mixed with predictions.

## 2. Contract and data model

Design the contract before selecting a model. A prediction should carry:

- Stable taxonomy label ID, display name and optional parent label.
- Scope (image initially; region reserved for detection).
- Raw model score, separate from the accepted/rejected threshold decision.
- Calibration status; do not call an uncalibrated score a probability.
- Prediction source: deterministic, model or user.
- Model ID, revision and artifact checksum for learned output.
- Taxonomy version and inference/runtime version.
- Optional evidence references, such as contributing metadata or OCR region IDs, without logging image content.

Keep model predictions, deterministic tags and user annotations in separate collections. User changes must not rewrite model outputs. Persistence/export must preserve provenance and support deletion.

Reserve normalized coordinates (0.0–1.0 relative to the original image) for future region geometry, with explicit coordinate mapping when preprocessing or deskewing changes the raster.

## 3. Processing architecture

Retain the existing shared-service architecture:

1. Decode input and enforce byte, pixel and side limits.
2. Collect safe image metadata.
3. Run inexpensive deterministic diagnostics.
4. Optionally use OCR/layout features if already enabled and available.
5. Invoke a configured classifier only when requested or enabled by explicit policy.
6. Merge outputs without erasing source/provenance.
7. Return labels, diagnostics, limitations and model/runtime metadata through the shared application contract.

CLI, HTTP, MCP and WASM adapters must call the same application service. They must not implement their own classifiers or taxonomy logic.

Keep inference behind the optional model boundary. Do not add a mandatory runtime or download weights automatically. Preserve offline operation after assets have been explicitly acquired. Browser inference must run off the UI thread.

Do not create a new workspace crate pre-emptively. First determine whether classification can be isolated within the existing optional-model and application crates. Extract a dedicated vision crate only if target-specific dependencies, ownership or testability justify it.

## 4. Model strategy

Do not select a model by parameter count or benchmark headline alone.

Evaluate these approaches:

1. **Deterministic-only baseline:** dimensions, aspect ratio, grayscale/color distribution, contrast, sharpness, skew and OCR-derived signals. Must work without weights.
2. **Small fixed-taxonomy classifier:** CPU-friendly model in a validated runtime format, trained/evaluated on representative document/image labels. Generic pretrained labels are not a substitute.
3. **Text-assisted classifier:** OCR text/structure features to help distinguish receipts, invoices, forms, letters and document types. Preserve uncertainty when OCR is weak.
4. **Optional general visual tagging:** only if users need broad semantic labels beyond document/OCR routing. Compare against the fixed-taxonomy approach.

For the first model spike, compare compact convolutional classifier backbones such as MobileNet-family or EfficientNet-Lite variants only as candidates. The dataset and model head determine whether they can classify ClearOCR's actual target labels. Open-vocabulary vision-language models are a separate, heavier option; do not make them the default CPU/WASM path without compelling measurements.

For every candidate record: model source/card/revision/license; dataset and taxonomy; format, operators/opset and preprocessing; checksum and artifact size; native CPU and browser WASM compatibility; cold/warm latency, throughput and peak memory; per-class precision/recall/F1; confusion matrix; threshold calibration and abstention behavior.

## 5. Evaluation and acceptance

Use the same held-out corpus for deterministic and learned candidates. Split by source/document where possible to avoid near-duplicate leakage. Record corpus manifest and hashes.

Required classification metrics:
- Per-class precision, recall and F1.
- Macro-F1 and micro-F1.
- Confusion matrix and class support.
- Multi-label precision/recall and exact-set accuracy where relevant.
- Threshold/calibration analysis and unknown/abstention rate.
- Performance by scan/photo/screenshot, resolution, rotation, blur, lighting, compression and class balance.

Required system metrics:
- Cold-start and warm latency, throughput and peak resident/browser memory.
- Model bytes, total download bytes and cache footprint.
- Native CPU and browser WASM compatibility matrix.
- End-to-end OCR impact: does analysis actually improve routing, OCR quality, user time or failure detection?

A classification score is not confidence until calibrated. Predictions must be allowed to return unknown or no labels. No automatic action should rely on a low-confidence class.

Acceptance requires licensed corpus provenance, license review, deterministic regression tests, adapter parity, explicit model acquisition/checksum verification and measured usefulness. A plausible demo is not evidence of accuracy.

## 6. User-facing feature sequence

### Initial useful experience
- Show image metadata and quality warnings before/alongside OCR.
- Add an explicit “Classify image” / “Suggest labels” action.
- Display predicted labels with source and uncertainty.
- Let users add, edit and remove their own tags.
- Explain whether a label was derived deterministically or predicted by a model.
- Export OCR output and image analysis as versioned JSON; add CSV only when useful for batch workflows.

### Follow-on features
- Batch classification/tagging with bounded concurrency, progress and cancellation.
- Filters by document type, tag, quality warning and OCR status.
- Before/after image-enhancement preview; never silently overwrite the source.
- Orientation/deskew recommendations with reversible transforms.
- Layout analysis for text, table, figure and column regions.
- Object/region detection with boxes/polygons only after taxonomy and use cases are defined.

Do not store documents or annotations remotely by default. Do not use user corrections to train models without separate, explicit opt-in and dataset governance.

## 7. Security, privacy and licensing

- Treat inputs and model outputs as untrusted.
- Enforce decoded-pixel, memory, time and concurrency budgets before inference.
- Keep logs free of image bytes, OCR text and user annotations.
- No hidden uploads, telemetry or automatic training.
- Model weights and datasets retain their own licenses; review training-data terms and artifact redistribution terms.
- Pin/checksum model artifacts; acquisition must be user-initiated and recoverable.
- Face recognition, identity matching and sensitive-trait inference are not part of this plan.

## 8. Delivery sequence

P9 is independent of the initial OCR MVP release gate:

1. Define taxonomy and stable result contracts.
2. Deliver deterministic metadata and diagnostics.
3. Build a licensed evaluation corpus and benchmark harness.
4. Prototype fixed-taxonomy classification candidates.
5. Add the optional model adapter only after compatibility and quality gates.
6. Integrate image analysis into the shared app service and every adapter.
7. Add UI labeling/editing and batch operations.
8. Treat layout analysis and region detection as separately scoped follow-on capabilities.

See [P9 atomic tasks](../tasks/P9-image-understanding.md).

## 9. Decision points for the implementation agent

Return evidence-backed recommendations before irreversible choices:

- Is document classification best served by a compact visual model, OCR-derived features or a hybrid?
- Which labels have legally usable representative data?
- Can one model meet native CPU and browser WASM constraints, or should providers differ behind one contract?
- Does classification improve OCR routing enough to justify added model and maintenance burden?
- Should user tags persist in a local sidecar/export, browser storage or both?
- What evidence justifies a separate vision crate?

Choose the simplest approach that passes acceptance. Do not expand to generic object recognition or semantic extraction merely because a model makes it possible.

## References

- [ClearOCR architecture](../ARCHITECTURE.md)
- [Image input contract](../knowledge/IMAGE_INPUTS.md)
- [OCR evaluation methodology](../knowledge/OCR_EVALUATION.md)
- [ONNX Runtime Web notes](../knowledge/ONNX_RUNTIME_WEB.md)
- [Optional model runtime tasks](../tasks/P5-model-runtime.md)
- [ADR-0003: optional and separately licensed model artifacts](../decisions/ADR-0003-model-separation.md)
