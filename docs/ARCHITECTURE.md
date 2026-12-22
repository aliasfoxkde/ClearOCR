# Architecture

## Principle

The primary OCR path is deterministic and non-neural. The neural model is a selective fallback, not a mandatory dependency or default inference step.

Pure algorithmic OCR has a real boundary: reliable arbitrary-font recognition across languages, handwriting, distortion, and degraded scans requires learned recognition or a substantial glyph corpus. The first implementation therefore has a narrow, explicit domain: clean printed Latin text in supported fonts and simple layouts.

## Pipeline

1. **Decode and validate:** supported raster formats, EXIF orientation, bounded dimensions and memory.
2. **Image diagnostics:** blur, contrast, skew, foreground density, and estimated text scale.
3. **Preprocess:** grayscale, local/adaptive threshold, morphology, deskew, scale normalization.
4. **Segment:** connected components; geometric filtering; line/word grouping; glyph split/merge.
5. **Classical recognition:** deterministic template and hand-designed feature scoring. No neural inference.
6. **Confidence gate:** score margin, geometry, segmentation quality, line consistency, optional lexicon checks, and image quality.
7. **Fallback:** OCRia-nano for uncertain regions where supported; otherwise full-page inference and region-aware merge.
8. **Assemble:** reading order, text, boxes, confidence signals, warnings, and engine provenance.

## Deterministic recognizer

Candidate glyph features include normalized bitmap, projection profiles, contours, aspect ratio, connected-component count, and holes. Combine template similarity and feature scores with a fixed, testable scoring function.

Templates may be generated from documented open fonts at build/test time or supplied as optional template packs. Record font licenses. Avoid a large set of brittle, manually hard-coded per-character rules.

The recognizer must expose ambiguity. A small best-versus-second-best score margin or poor segmentation should trigger fallback rather than forced classification.

## Confidence and routing

Confidence is a routing signal, not a calibrated probability by default. Evaluate false fast-path acceptance separately from false fallback. Route at region level so a difficult word does not force the entire page through the model.

Keep provenance per region: `classical`, `ocria-nano`, or `merged`.

## Runtime strategy

OCRia-nano is published as a multi-component ONNX pipeline. First reuse and benchmark its existing ONNX/reference pipeline and the documented LiteParse browser/WASM route. Do not convert to LiteRT until a conversion spike demonstrates operator coverage, parity, and a real deployment benefit.

Keep a narrow neural backend interface so core routing does not depend on ONNX Runtime, tract, LiteRT, or a particular model.

## Initial workspace

```text
clearocr/
├── Cargo.toml
├── crates/
│   ├── clearocr-core/
│   ├── clearocr-classical/
│   ├── clearocr-model/
│   ├── clearocr-cli/
│   ├── clearocr-server/
│   └── clearocr-mcp/
├── web/
├── models/                 # manifests only; no weights
├── tests/
│   ├── fixtures/
│   ├── ground-truth/
│   └── corpus-manifest/
├── benches/
├── scripts/
└── docs/
```

Do not create empty crates merely to match this diagram. Start with core + classical + a runnable prototype, then split adapters when justified.

## Core API boundary

`OcrRequest`: image/page input, language/script hints, output detail, and fallback policy.

`OcrResult`: ordered regions, text, bounding boxes, optional line/word details, confidence signals, warnings, and engine provenance.

The core must not depend on HTTP, MCP, CLI, or UI frameworks. Those are thin adapters.
