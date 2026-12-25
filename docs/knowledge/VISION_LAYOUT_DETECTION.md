# Layout Analysis and Region Detection — Design Note

**Status:** Design only; **not implemented**. No code, model, or dataset is
committed for this capability.
**Date:** 2026-12-22
**Scope:** VIS-012 (P9 image understanding). Separate follow-on capability.

This note records the design boundaries, contract sketch, geometry conventions,
evaluation plan, and the explicit gates that must be approved **before** any
implementation begins. It is a proposal, not a commitment.

## 1. Why this is separate

Layout analysis and region detection are a different capability from
image-level classification:

- **Classification** answers "what kind of image is this?" — no coordinates.
- **Detection** answers "where is the object/region?" — geometry required.
- **Layout analysis** answers "what is the semantic role and reading order of
  each region?" — geometry plus relationships.

Conflating them would blur the provenance contract, the evaluation metrics, and
the runtime budget. The existing `clearocr-vision/1` taxonomy is
image-level only; region geometry is reserved but not yet defined in the shared
domain. Detection must not be added to the classification path.

## 2. Capability boundaries

| Capability | Output | Geometry | Status |
|---|---|---|---|
| Image classification | Whole-image labels | None | Implemented (deterministic tags; model disabled) |
| Object/region detection | Boxes/polygons + labels | Required | **Design only** |
| Layout analysis | Region roles + reading order | Required | **Design only** |
| OCR text regions | Text content + text geometry | Required | Out of scope here (OCR track) |

Detection and layout are P2. They must not block the OCR MVP or the
classification track.

## 3. Contract sketch (proposed, not implemented)

A future region result would carry, per region:

- `region_id`: stable identifier within one analysis.
- `label_id`: a region taxonomy ID (separate from the image-level taxonomy).
- `geometry`: normalized coordinates (see §4).
- `score`: raw detector score, separate from the acceptance threshold.
- `accepted`: threshold decision, distinct from `score`.
- `source`: `deterministic` | `model` | `user` (mirrors `PredictionSource`).
- `calibration`: `uncalibrated` | `calibrated` (mirrors `CalibrationStatus`).
- `provenance`: model ID, revision, checksum, runtime version (mirrors
  `ModelProvenance`).
- `evidence`: optional references (metadata keys, OCR region IDs). Never image
  content.

Region results would live in a **separate collection** from image-level
`predictions` and `user_annotations`, so a region edit can never rewrite an
image-level label and vice versa.

## 4. Geometry and coordinate conventions

- **Normalized coordinates** in `[0.0, 1.0]` relative to the **original** input
  image, before any preprocessing transform.
- Axis-aligned boxes: `{ x_min, y_min, x_max, y_max }` with
  `0 <= x_min < x_max <= 1` and `0 <= y_min < y_max <= 1`.
- Polygons: ordered vertex lists in the same normalized space; closed
  implicitly (last vertex connects to first).
- **Coordinate mapping:** if preprocessing (deskew, rotation, crop) changes the
  raster, every region must be mapped back to original-image coordinates, or
  the transform must be recorded so consumers can invert it. Diagnostics that
  already sample the source (e.g. skew correction) must preserve this mapping.
- Overlap semantics: define whether overlapping regions are allowed and how
  containment/nesting is represented (e.g. a table inside a page region).

## 5. Taxonomy (proposed, not frozen)

A region taxonomy would be distinct from `clearocr-vision/1`. Candidate region
roles:

- `region.text_block`
- `region.table`
- `region.figure`
- `region.header`
- `region.footer`
- `region.column`
- `region.list`
- `region.form_field`
- `region.signature`
- `region.stamp_or_seal`
- `region.other`

These are proposals. Class usefulness, overlap, and data availability must be
validated before freezing. Do not invent a taxonomy without representative
licensed data.

## 6. Evaluation plan

Detection/layout require different metrics than classification:

- **IoU-based precision/recall** at one or more IoU thresholds (e.g. 0.5, 0.75).
- **mAP** (mean average precision) across region classes.
- **Per-class** precision/recall/F1 and support.
- **Overlap/NMS** behavior and duplicate suppression.
- **Reading-order** accuracy for layout (e.g. normalized edit distance on
  region sequence) where applicable.
- **Abstention**: regions below threshold are dropped, not forced.

A fixed licensed corpus with region annotations is required. Synthetic images
test contracts and geometry plumbing, not semantic accuracy.

## 7. Runtime and licensing gates

Before implementation, all of the following must be approved:

1. **Use case.** A demonstrated user need that detection/layout serves and that
   classification/OCR alone cannot.
2. **Legal dataset.** A licensed corpus with region annotations, provenance,
   license, splits, and hashes recorded (per the corpus manifest schema).
3. **Runtime path.** A detector/layout model that runs on native CPU and the
   browser/WASM path, with supported operators/opset, within the size/latency
   budget.
4. **Thresholds.** Acceptance thresholds and abstention behavior set on a
   validation split, not the test split.
5. **License review.** Model weights and training data licenses recorded in
   `docs/THIRD_PARTY_LICENSES.md`; SPDX identifier in the manifest.

If any gate fails, detection/layout stays unimplemented. That is an acceptable,
documented outcome.

## 8. What is explicitly NOT done

- No region geometry types are added to the shared domain yet.
- No detector or layout model is bundled, enabled, or downloaded.
- No region taxonomy is frozen.
- No detection API is exposed through CLI, HTTP, MCP, or WASM.
- No dataset is committed.

## 9. References

- [Image Understanding plan](../planning/IMAGE_UNDERSTANDING.md)
- [P9 task specification](../tasks/P9-image-understanding.md)
- [Image-understanding taxonomy and corpus feasibility](VISION_TAXONOMY.md)
- [Classifier candidate evaluation](VISION_CLASSIFIER_EVALUATION.md)
- [ONNX Runtime and browser execution](ONNX_RUNTIME_WEB.md)
- [ADR-0003: optional and separately licensed model artifacts](../decisions/ADR-0003-model-separation.md)