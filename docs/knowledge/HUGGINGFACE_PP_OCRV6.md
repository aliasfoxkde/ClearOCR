# Hugging Face PP-OCRv6 Artifacts and Integration Notes

**Reviewed:** 2026-12-22  
**Publisher:** PaddlePaddle on Hugging Face  
**Status:** Research inventory; artifacts are not approved, pinned or bundled for release.

## Executive finding

The Hugging Face collection is not just a set of generic weights. It exposes distinct detector and recognizer repositories for all three PP-OCRv6 tiers, including ONNX exports:

- PP-OCRv6_tiny_det_onnx + PP-OCRv6_tiny_rec_onnx
- PP-OCRv6_small_det_onnx + PP-OCRv6_small_rec_onnx
- PP-OCRv6_medium_det_onnx + PP-OCRv6_medium_rec_onnx

This materially lowers the barrier to a native ONNX and browser SDK prototype. ClearOCR does not need to begin by exporting Paddle inference weights. However, the ONNX graphs are only the inference components: preprocessing, detector postprocessing, crop/rectification, recognizer decoding, dictionaries, coordinate conversion and result assembly remain required.

**First prototype:** Small detector + Small recognizer ONNX pair. Use matching tier pairs; do not mix detector and recognizer tiers without a separate experiment.

## 1. Hugging Face team article

[PP-OCRv6 on Hugging Face: 50-Language OCR from 1.5M to 34.5M Parameters](https://huggingface.co/blog/PaddlePaddle/pp-ocrv6) — published 2026-06-22.

The article provides:
- PP-OCRv6 Tiny, Small and Medium parameter counts and internal benchmark summary.
- Architecture overview: PPLCNetV4, RepLKFPN for detection and EncoderWithLightSVTR for recognition.
- PaddleOCR engine backend examples for Paddle Inference, Transformers and ONNX Runtime.
- Explicit links to the online demo and model collection.
- Confirmation that the collection includes safetensors, Paddle inference models and ONNX model exports.

Important distinction: the article's Python engine="onnxruntime" example uses the PaddleOCR pipeline API. It does **not** prove that a raw ONNX graph is a complete OCR service or that it can be loaded into Rust without reproducing the preprocessing and postprocessing contract.

The article says Small and Medium support 50 languages; Tiny is 49 languages according to the Tiny model family material. Language claims should still be verified against the exact recognizer dictionary and evaluation corpus for each artifact.

## 2. Collection inventory

[PP-OCRv6 Hugging Face collection](https://huggingface.co/collections/PaddlePaddle/pp-ocrv6) contained 20 entries when reviewed:
- six safetensors repositories (detector and recognizer for each tier);
- six Paddle inference repositories (detector and recognizer for each tier);
- six ONNX repositories (detector and recognizer for each tier);
- the PP-OCRv6 paper;
- the PP-OCRv6 online demo Space.

The ONNX pairs are the most directly relevant to ClearOCR's runtime experiments:

| Tier | Detector ONNX repository | Recognizer ONNX repository | ONNX graph sizes observed | Combined ONNX graph bytes (approx.) |
|---|---|---|---:|---:|
| Tiny | [tiny_det_onnx](https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_det_onnx) | [tiny_rec_onnx](https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_rec_onnx) | 1.78 MB + 4.46 MB | 6.24 MB |
| Small | [small_det_onnx](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx) | [small_rec_onnx](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx) | 9.88 MB + 21.2 MB | 31.08 MB |
| Medium | [medium_det_onnx](https://huggingface.co/PaddlePaddle/PP-OCRv6_medium_det_onnx) | [medium_rec_onnx](https://huggingface.co/PaddlePaddle/PP-OCRv6_medium_rec_onnx) | 62.0 MB + 76.6 MB | 138.6 MB |

These are rounded file sizes shown by Hugging Face for inference.onnx, not parameter counts or total installed footprints. They exclude YAML/JSON configs, runtime libraries, dictionaries if separately packaged, cache overhead, browser worker bundles and temporary tensors. The full repository sizes are larger (for example, Small detector repo ~10.1 MB and recognizer repo ~21.5 MB).

Each tier also has corresponding Paddle-format and safetensors repositories. These are different artifact formats and should not be treated as interchangeable with the ONNX exports.

### Model repository contents

The inspected ONNX repository trees contain:
- inference.onnx — executable ONNX graph;
- inference.yml — model name plus preprocessing/postprocessing configuration (the recognizer config also carries a large character dictionary);
- inference.json — accompanying model metadata/configuration;
- README and Git attributes.

Examples:
- [Small detector file tree](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx/tree/main)
- [Small recognizer file tree](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx/tree/main)
- [Small detector inference.yml](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx/blob/main/inference.yml)
- [Small recognizer inference.yml](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx/blob/main/inference.yml)

The Small detector YAML identifies PP-OCRv6_small_det, BGR image decoding, resize/normalization operations, CHW conversion and DB postprocessing settings. The Small recognizer YAML identifies PP-OCRv6_small_rec, a 3×48×320 recognition image shape, CTC/NRTR-related label encoding and a CTC decoder character dictionary. These values are part of the model's execution contract, not incidental metadata.

## 3. Implications for PaddleOCR.js

The official SDK README documents custom detector and recognizer model assets. The custom archive contract requires an **uncompressed ustar TAR** containing inference.onnx and inference.yml; the model_name field in YAML must match the configured detector/recognizer model name. A gzipped .tar.gz is not accepted by the documented parser.

This suggests a concrete test:
1. Download a pinned Small detector ONNX repository revision and its inference.yml.
2. Build an uncompressed ustar archive with the expected filenames and verify the YAML model_name.
3. Repeat for the Small recognizer.
4. Initialize PaddleOCR.js with explicit custom model names and Blob/asset URLs.
5. Compare results against the official PP-OCRv6 Small preset.
6. Verify whether inference.json is required by any path; do not assume it is needed by the SDK or strip it without checking the actual loader contract.

This is a feasibility hypothesis, not a claim that the Hugging Face artifacts have already been tested with the SDK. Test custom archive parsing, YAML parser support, ONNX operators, dynamic dimensions, model initialization and disposal before adopting it.

References:
- [PaddleOCR.js SDK README — custom models and archive contract](https://github.com/PaddlePaddle/PaddleOCR/blob/main/paddleocr-js/packages/core/README.md)
- [PaddleOCR.js source and architecture](https://github.com/PaddlePaddle/PaddleOCR/tree/main/paddleocr-js)

## 4. Native ONNX implications

A native Rust ONNX Runtime adapter can load the graph, but cannot assume that model inference alone returns recognized text. It must implement or reuse compatible:
- detector preprocessing and output decoding;
- DB postprocessing and polygon extraction;
- resize/scale bookkeeping and original-image coordinate mapping;
- perspective crop/rectification and padding conventions;
- recognizer resize/normalization;
- CTC decoding and the exact model dictionary;
- confidence handling, line sorting and result assembly.

The article's PaddleOCR Python engine="onnxruntime" route is useful as an upstream parity baseline. It still executes the PaddleOCR preprocessing/postprocessing pipeline and has Python/runtime requirements. It is not equivalent to a direct Rust-only ONNX integration.

The browser SDK may provide the quickest complete pipeline prototype because it owns OpenCV.js, ONNX Runtime Web, pipeline preprocessing and decoding. Native and browser outputs still need parity tests; same ONNX files do not guarantee same preprocessing or postprocessing.

## 5. Licensing and artifact pinning

The inspected Hugging Face ONNX model pages display apache-2.0 metadata. The Hugging Face collection also contains multiple formats and separate detector/recognizer repositories. Do not infer the exact revision's license from the collection as a whole.

Before an artifact is used or redistributed:
- pin the exact repository commit/revision for every detector and recognizer independently;
- capture each file's immutable revision URL, byte size and SHA-256;
- retain model card and repository license evidence with the manifest;
- verify all files required by the chosen runtime, not just inference.onnx;
- inspect model card, YAML, JSON, file history and attribution/NOTICE requirements;
- review the complete SDK/runtime dependency tree separately;
- make model download explicit and user-initiated.

Do not use a floating main URL in released manifests. Collection membership or current repository page is a discovery mechanism, not an immutable model lock.

## 6. Language metadata needs reconciliation

The Hugging Face team blog says Small and Medium support 50 languages. The Tiny model card says 49 and explains that Tiny's dictionary omits Japanese kana. Some generic model-card overview text in the collection uses a 48-language figure, while tier-specific recognition descriptions state 50 or 49.

Treat this as a documentation inconsistency until resolved against:
1. the exact recognizer inference.yml dictionary and its mapping;
2. the official versioned text-recognition docs;
3. the browser SDK's language/model registry;
4. direct tests with representative text per claimed language.

Detection models localize text and do not themselves define character decoding coverage. Publish language support as a recognizer/runtime/corpus capability, not as a vague property of the whole detector-recognizer family.

## 7. Required follow-up experiments

- Validate all six ONNX model repositories and capture immutable revisions/hashes.
- Confirm ONNX graph input/output names, tensor dimensions, types, opsets and external-data files with ONNX tooling.
- Compare official Python ONNX Runtime pipeline to PaddleOCR.js and a direct native implementation on identical fixtures.
- Verify Small custom TAR loading in PaddleOCR.js before attempting Medium.
- Record detector/recognizer stage times and end-to-end latency separately.
- Measure cold model initialization, browser download/cache behavior, peak memory and bundle size.
- Verify model license and dependencies before redistribution.
- Test all language claims; do not derive support from repository tags alone.

## References

### User-provided Hugging Face resources
- [PaddlePaddle PP-OCRv6 team article](https://huggingface.co/blog/PaddlePaddle/pp-ocrv6)
- [PaddlePaddle PP-OCRv6 collection](https://huggingface.co/collections/PaddlePaddle/pp-ocrv6)
- [PaddlePaddle-hosted Hugging Face demo Space](https://huggingface.co/spaces/PaddlePaddle/PP-OCRv6_Online_Demo) (paused at review)

### Direct ONNX model repositories
- [Tiny detector](https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_det_onnx) · [Tiny recognizer](https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_rec_onnx)
- [Small detector](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx) · [Small recognizer](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx)
- [Medium detector](https://huggingface.co/PaddlePaddle/PP-OCRv6_medium_det_onnx) · [Medium recognizer](https://huggingface.co/PaddlePaddle/PP-OCRv6_medium_rec_onnx)

### ClearOCR research
- [PaddleOCR ecosystem overview](PADDLEOCR_ECOSYSTEM.md)
- [P10 integration feasibility tasks](../tasks/P10-paddleocr-integration-spike.md)
- [Agent handoff](../session/PADDLEOCR-IMPLEMENTATION-HANDOFF.md)

## Change log

- 2026-12-22: Initial artifact inventory based on the Hugging Face team article, collection, and inspected ONNX model repository trees.
