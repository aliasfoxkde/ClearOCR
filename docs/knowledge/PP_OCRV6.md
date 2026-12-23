# PP-OCRv6 Model Evaluation

**Status:** research candidate; not an approved runtime or model-selection change  
**Reviewed:** 2026-12-22  
**Scope:** text-recognition model family and implications for ClearOCR's optional neural fallback

## Summary

PaddleOCR 3.x documents three PP-OCRv6 recognition tiers: **Tiny, Small and Medium**. The Medium tier is the largest/server-oriented option; the documentation does not name a separate `PP-OCRv6_server_rec` artifact. Use the published artifact names exactly.

For a CPU-first, browser-capable application, PP-OCRv6 Small is a useful candidate to benchmark first. Tiny is the footprint-oriented candidate; Medium is the accuracy-oriented candidate where its larger download and runtime cost are justified. This is a shortlist for evaluation, not a decision to replace the current OCRia-nano path.

PP-OCRv6 recognition is only one stage of OCR. It consumes text-region crops produced by a detector. Replacing the recognizer alone does not provide a complete OCR pipeline, and comparing recognizer-only size or latency with a complete OCR stack is invalid.

## Published recognition models

The official Text Recognition Module page lists:

| Model | Published recognition average | Model storage | Languages | Intended trade-off |
|---|---:|---:|---:|---|
| `PP-OCRv6_tiny_rec` | 73.5%* | 4.4 MB | 49 | Smallest v6 recognizer |
| `PP-OCRv6_small_rec` | 81.3%* | 20.4 MB | 50 | Balanced footprint and accuracy |
| `PP-OCRv6_medium_rec` | 83.2%* | 73.3 MB | 50 | Highest v6 tier; server-oriented |

`*` PP-OCRv6 figures are evaluated on PaddleOCR's internal multi-scenario evaluation set. The same documentation explicitly warns that PP-OCRv5/v4 figures on that page use a general evaluation set and are **not directly comparable**. Do not rank v6 against the v5 rows on that page as if they shared a test set.

The v6 introduction provides a separate same-dataset comparison against PP-OCRv5 baselines. When using those figures, retain the benchmark provenance and distinguish recognition accuracy from detector H-mean. Do not mix component metrics with end-to-end pipeline results.

### Recognition architecture

The v6 recognition models are described as PPLCNetV4 + LightSVTR with a CTC/NRTR multi-head decoder. A single model supports 50 languages (Tiny supports 49). This is not evidence that every script or language performs equally well; ClearOCR must validate its actual target corpus and script mix.

## Model footprint: recognizer versus full OCR

The figures above are **recognizer-only** storage sizes. A usable OCR path also requires text detection, image preprocessing, crop/rectification logic, decoding/postprocessing and the runtime.

The PP-OCRv6 family also publishes detector tiers. For planning purposes, the paired detector + recognizer artifact totals are:

| Tier | Detector | Recognizer | Combined model files |
|---|---:|---:|---:|
| Tiny | 1.9 MB | 4.4 MB | 6.3 MB |
| Small | 9.6 MB | 20.4 MB | 30.0 MB |
| Medium (server tier) | 59.4 MB | 73.3 MB | 132.7 MB |

These totals exclude runtime binaries, dictionaries/configuration, temporary tensors, preprocessing and any additional orientation/layout models. Verify exact artifact sizes and hashes from the download artifacts before pinning a release.

## ClearOCR implications

ClearOCR's product constraints remain authoritative:

- Keep deterministic, non-neural OCR as the first path for the constrained printed-Latin scope.
- Neural OCR remains an optional, explicitly acquired fallback. Do not make PP-OCRv6 a mandatory dependency or silently download weights.
- Keep model assets separate from the Rust core. Pin artifact revisions and SHA-256 hashes; record model and runtime licenses.
- Treat detection and recognition as separate components with an explicit adapter contract.
- Do not assume Paddle inference artifacts can run in ONNX Runtime or ONNX Runtime Web without conversion and validation.
- The documented browser deployment path does not, by itself, establish PP-OCRv6 browser compatibility. Validate exported ONNX graphs, opsets/operators, dynamic shapes, tensor layouts, preprocessing, dictionaries, decoder/postprocessing and WASM memory use.
- Keep inference off the browser UI thread; benchmark native CPU and browser WASM independently.

Existing OCRia-nano research and model quantization notes remain relevant. Do not remove or replace OCRia-nano based on published aggregate accuracy alone: it is a multi-component stack, so compare equivalent complete pipelines and target datasets.

## Recommended evaluation order

1. **Audit current implementation and model contract.** Identify what is actually wired, what is placeholder, and whether the current OCRia-nano choice is executable in native and browser targets. Do not infer implementation from documentation alone.
2. **Establish a fixed baseline.** Pin current artifacts, revisions, hashes, preprocessing, thresholds and reference outputs. Record per-component and end-to-end measurements.
3. **Prototype PP-OCRv6 Small first.** It is the most useful initial quality/footprint trade-off candidate for CPU/WASM investigation. Keep it behind the existing model adapter and feature/config boundary.
4. **Test Tiny and Medium as bounds.** Tiny tests the minimum-footprint option; Medium tests whether higher recognition quality justifies the larger artifact and memory/latency cost.
5. **Validate detector + recognizer as a complete path.** Do not benchmark a recognizer on pre-cropped inputs and report it as end-to-end OCR.
6. **Validate conversion and execution.** Test official inference exports and any Paddle-to-ONNX conversion route. Record unsupported operators, opset, dynamic dimensions, external data, decoder requirements and exact runtime versions.
7. **Quantize only after an unquantized baseline.** Test publisher-provided variants first, then component-wise INT8/UINT8 where supported. Treat INT4 as experimental and accept it only with measured quality parity and runtime support.
8. **Decide with a Pareto report.** Compare CER/WER, exact-line accuracy, detection recall/IoU, fallback coverage, cold-start, warm latency, throughput, peak memory and total download size on the same corpus.

## Acceptance gates before changing the default model

- Same held-out corpus and preprocessing for all candidates; record corpus provenance and hashes.
- Results sliced by script, font, size, image quality and document type.
- Detector metrics and recognizer metrics reported separately, plus end-to-end CER/WER and exact-text accuracy.
- Native CPU and browser WASM compatibility proven on supported targets.
- Model artifacts pinned and checksum-verified; licenses and redistribution obligations reviewed.
- No regression to deterministic-first behavior, offline operation, explicit model acquisition or privacy guarantees.
- A written decision records why the selected tier beats the existing fallback for ClearOCR's real workload.

## Official references

- [PaddleOCR 3.x — Text Recognition Module](https://www.paddleocr.ai/main/en/version3.x/module_usage/text_recognition.html) — model names, published recognition averages, model storage sizes, language coverage, architecture and benchmark caveat.
- [PaddleOCR 3.x — PP-OCRv6 introduction](https://www.paddleocr.ai/latest/en/version3.x/algorithm/PP-OCRv6/PP-OCRv6.html) — detector/recognizer family, multi-scenario comparisons and pipeline performance.
- [PaddleOCR 3.x — Browser deployment](https://www.paddleocr.ai/main/en/version3.x/inference_deployment/cross_platform/browser.html) — browser deployment route; does not certify every custom v6 export.
- [ONNX Runtime Web](https://onnxruntime.ai/docs/tutorials/web/) — browser execution provider and WASM considerations.
- [ClearOCR OCR evaluation methodology](OCR_EVALUATION.md)
- [ClearOCR ONNX Runtime Web notes](ONNX_RUNTIME_WEB.md)
- [ClearOCR OCRia-nano notes](OCRIA_NANO.md)
- [ClearOCR model quantization plan](../MODEL_QUANTIZATION.md)

## Change log

- 2026-12-22: Initial source-backed PP-OCRv6 recognition model review for agent-led implementation evaluation.
