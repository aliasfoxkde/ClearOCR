# Image Understanding — Security, Performance and Release Gate

**Status:** Gate report for the shipped deterministic path. Classification
remains **disabled**; no model is bundled, enabled, or downloaded.
**Date:** 2026-12-22
**Scope:** VIS-013 (P9 image understanding).
**Commit:** `a70502a` (branch `feat/image-understanding`)

This report verifies the security, performance, and release posture of the
image-understanding capability as it ships today, and records what remains
gated. It is honest about what is measured and what is not.

## 1. Release posture

| Capability | Posture | Evidence |
|---|---|---|
| Deterministic metadata + diagnostics | **Shipped** | `vision::extract_metadata`, `vision::compute_diagnostics` |
| Deterministic attribute tags | **Shipped** | `vision::deterministic_tags` |
| Multi-label classification (learned) | **Disabled** | No provider configured; `AnalysisOptions::classify` defaults false |
| User annotations (local) | **Shipped** | `vision::annotations`, browser localStorage + export/import |
| Batch analysis | **Shipped** | `app::analyze_batch`, capped at 64 items |
| Layout / region detection | **Design only** | `VISION_LAYOUT_DETECTION.md`; not implemented |

Classification stays disabled until a candidate passes every gate in
[VISION_CLASSIFIER_EVALUATION.md](VISION_CLASSIFIER_EVALUATION.md). This is the
required posture, not a gap to paper over.

## 2. Security verification

### 2.1 Resource limits

- **Decoded pixels:** `MAX_IMAGE_PIXELS = 20_000_000` and
  `MAX_IMAGE_SIDE = 20_000` enforced in `clearocr-core` before allocation
  (`lib.rs`). Oversized inputs are rejected with a typed error, not a panic.
- **Encoded size:** HTTP adapters reject bodies over 12 MiB
  (`clearocr-server`, 413) and the axum body limit is 17 MiB.
- **Batch size:** `MAX_BATCH_ITEMS = 64`; exceeding it returns
  `AnalysisError::BatchTooLarge` rather than panicking.
- **Annotation note:** `MAX_NOTE_CHARS = 500` enforced in
  `vision::annotations::validate_annotation`.
- **Skew search:** downsampled to `SKEW_SEARCH_MAX_SIDE = 128` before the
  rotation search, bounding the diagnostic cost.

### 2.2 No-network guarantees

- No HTTP client, `TcpStream`, `reqwest`, `ureq`, or download path exists in
  `clearocr-core`, `clearocr-app`, `clearocr-model`, `clearocr-classical`, or
  the adapters. Verified by source audit.
- Model acquisition is explicit and checksum-verified
  (`ModelManifest::verify_checksum`); never automatic.
- The default build reports the classifier backend as unavailable; no weights
  are present or fetched.

### 2.3 Provenance and checksums

- `ModelProvenance` carries model ID, revision, SHA-256 checksum, and runtime
  version for learned predictions. Deterministic and user labels carry no
  provenance, keeping origin unambiguous.
- `ModelManifest` records checksum and size; `verify_checksum` compares
  SHA-256. Tests cover matching and mismatching bytes.

### 2.4 Logging and error hygiene

- No log/tracing statements emit image bytes, OCR text, or user annotations in
  `clearocr-app`, `clearocr-core::vision`, `clearocr-cli`, `clearocr-mcp`, or
  `clearocr-server`. CLI output is the user's own result on stdout/stderr.
- Errors are typed (`OcrError`, `AnalysisError`, `AnnotationError`,
  `ClassifierError`) and carry non-content messages.

### 2.5 Adapter binding

- HTTP API binds loopback by default (`127.0.0.1:8787`), overridable only via
  the explicit `CLEAROCR_LISTEN` environment variable.
- MCP exposes only OCR/analysis operations; no filesystem or shell access.

### 2.6 Prediction/annotation isolation

- `ImageAnalysis` keeps `predictions`, `tags`, and `user_annotations` in
  separate collections. A user edit can never rewrite a model or deterministic
  output. Enforced by the type contract and tested.

## 3. Performance (measured)

Deterministic diagnostics baseline, measured on the fixed synthetic harness
(`crates/clearocr-core/benches/diagnostics.rs`, 200 iterations per size):

| Image size | Total | Per call | Throughput |
|---|---:|---:|---:|
| 64×64 | 88.9 ms | 0.44 ms | 2249.6 calls/s |
| 256×256 | 550.2 ms | 2.75 ms | 363.5 calls/s |
| 512×512 | 1.572 s | 7.86 ms | 127.2 calls/s |

**Environment:** Linux 6.12.107+deb13-amd64 x86_64, AMD Ryzen 7 5700U,
rustc 1.100.1, cargo 1.100.1, commit `a70502a`, release profile, single
thread.

These are **contract and performance** measurements on synthetic images. They
do **not** establish semantic accuracy. See
[VISION_BENCHMARK.md](VISION_BENCHMARK.md) for the full protocol.

## 4. Native / WASM compatibility

- Native CPU: deterministic path verified by the workspace test suite and the
  diagnostics benchmark above.
- Browser/WASM: `clearocr-wasm` builds with `wasm-pack` (target web) and the
  browser UI was verified end-to-end in a real browser — image decode,
  deterministic analysis, tag rendering, annotation add/remove, and
  export/import all function offline with no upload.
- No learned inference runs in either path today; the classifier boundary is
  exercised only by the deterministic `FakeProvider` in tests.

## 5. Release checklist

- [x] Deterministic path ships with no model weights.
- [x] Classification disabled by default; enabling requires an explicit
      configured provider.
- [x] Resource limits enforced before allocation (pixels, side, body, batch,
      note).
- [x] No network access in core/app/model/adapter crates.
- [x] Model acquisition explicit and checksum-verified.
- [x] Logs/errors free of image bytes, OCR text, and annotations.
- [x] HTTP loopback by default; MCP exposes only OCR/analysis operations.
- [x] Predictions, tags, and user annotations kept separate.
- [x] Native CPU and browser/WASM deterministic paths verified.
- [x] Benchmark protocol and deterministic baseline recorded.
- [ ] Licensed corpus with semantic ground truth (gates VIS-003/VIS-005).
- [ ] Classifier candidate meeting quality/license/runtime gates (VIS-005).
- [ ] Layout/detection use case, dataset, runtime, and thresholds approved
      (VIS-012).

## 6. Remaining gates

The capability remains opt-in and disabled where evidence is incomplete:

1. **Semantic classification** requires a licensed corpus and a candidate that
   passes the quality/license/runtime gates. Until then, only deterministic
   tags ship.
2. **Layout/region detection** requires an approved use case, legal dataset,
   runtime path, and thresholds. Until then, it is design-only.

No claim of semantic accuracy, general document understanding, or detection is
made. The deterministic path is the supported, measured surface.