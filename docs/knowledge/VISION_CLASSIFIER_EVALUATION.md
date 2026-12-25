# Classifier Candidate Evaluation

**Status:** No candidate validated; classification remains **disabled**.
**Date checked:** 2026-12-22
**Scope:** VIS-005 (P9 image understanding).

This note records the evaluation criteria for an optional image-level classifier
and the honest current decision. It does **not** claim any model meets the
requirements, because none has been measured against a licensed corpus yet.

## 1. Decision (current)

**Classification is disabled.** The deterministic path (metadata, quality
diagnostics, attribute tags) ships. No learned classifier is bundled, enabled, or
downloaded. This is the required posture until a candidate passes every gate
below.

The optional boundary already exists and is exercised by tests:
- `clearocr-model` defines `ClassifierProvider`, `Prediction`, `ClassifierError`,
  a pinned `ModelManifest` with checksum verification, and a deterministic
  `FakeProvider` for tests.
- The default build reports the backend as unavailable; no weights are present.

## 2. Requirements a candidate must satisfy

A candidate is only adopted if **all** hold:

1. **Task fit.** It can distinguish the `clearocr-vision/1` taxonomy labels, or a
   documented subset. Generic pretrained labels (e.g. ImageNet-1k) are **not**
   assumed to classify receipts/forms/invoices; that mapping must be demonstrated.
2. **Quality.** Measured on a fixed licensed split with the VIS-004 harness:
   per-class precision/recall/F1, macro/micro-F1, and abstention behavior meet
   agreed thresholds. Thresholds are set on validation, not test.
3. **License.** Weights and any training data are under a license that permits the
   intended use and redistribution terms are recorded in
   `docs/THIRD_PARTY_LICENSES.md`. SPDX identifier recorded in the manifest.
4. **Runtime.** Runs on the target runtimes: native CPU and the browser/WASM path
   (ONNX Runtime Web or equivalent), with the operators/opset supported.
5. **Size/latency.** Artifact size and cold/warm latency fit the product budget.
6. **Provenance.** Pinned revision, SHA-256 checksum, size, source, and taxonomy
   version recorded in a `ModelManifest`. Acquisition is explicit and
   checksum-verified; never automatic.

## 3. Candidate backbones (to investigate, not endorsed)

These are candidate families only. None is selected.

| Backbone family | Rationale | Open questions |
|---|---|---|
| MobileNetV3 / MobileNetV2 | Compact, CPU/WASM-friendly | License of pretrained weights; fine-tune data |
| EfficientNet-Lite0/1 | Strong accuracy/size tradeoff | Larger than MobileNet; opset support in WASM |
| Small custom CNN on fixed taxonomy | Bounded label space, small model | Requires labeled corpus (VIS-003) |
| OCR/text-assisted heuristic | Uses decoded text as a signal | Heuristic, not learned; limited scope |

## 4. Evaluation procedure (once a corpus exists)

1. Acquire a licensed corpus per [VISION_TAXONOMY.md](VISION_TAXONOMY.md) and the
   manifest schema; record provenance, license, splits, hashes.
2. Freeze train/validation/test splits. Tune acceptance thresholds on validation.
3. Run the VIS-004 harness (`vision::evaluate_metrics`) for each candidate:
   per-class P/R/F1, macro/micro-F1, confusion matrix, abstention rate.
4. Measure cold/warm latency, throughput, peak memory, artifact size on native and
   WASM targets.
5. Record model revision, weights hash, operators/opset, preprocessing, label
   mapping, license, and runtime compatibility in a manifest.
6. Compare against the deterministic-only baseline and the `FakeProvider`.

## 5. Fallback

If no candidate meets quality, license, and runtime requirements, classification
stays disabled and ClearOCR retains deterministic diagnostics only. That is an
acceptable, documented outcome — not a failure to paper over.