# PaddleOCR Ecosystem: Deep Research and ClearOCR Integration Notes

**Reviewed:** 2026-12-22  
**Upstream version snapshot:** PaddleOCR 3.8.0, released 2026-12-03  
**Browser SDK snapshot:** @paddleocr/paddleocr-js 0.4.2  
**Status:** Research only. No dependency, model, license or architecture adoption is approved.

## Executive recommendation

PaddleOCR is worth a serious integration evaluation, but ClearOCR should reuse its proven inference artifacts and ideas rather than importing the entire Python stack or copying its architecture.

Prioritize:

1. PP-OCRv6 Small as the first complete detection + recognition candidate for both native CPU and browser evaluation.
2. PP-OCRv6 Tiny as a footprint/latency comparison, with an explicit language-support limitation.
3. PP-OCRv6 Medium as a native CPU quality ceiling, not a browser default.
4. PaddleOCR.js as a browser implementation reference and possible SDK dependency after a prototype validates bundling, worker, memory, licensing and offline model management.
5. PP-StructureV3 and PaddleOCR-VL as separate, later document-understanding tracks—not part of the base OCR runtime.

The current ClearOCR source does **not** yet contain ONNX inference: clearocr-model is a metadata/status boundary, clearocr-app exposes the experimental deterministic OCR service, and the WASM crate wraps that service. The task is therefore an integration feasibility spike and benchmark baseline, not a model swap.

## 1. Sources and confidence levels

| Source | Use in this review | Confidence / limitation |
|---|---|---|
| PP-OCRv6 arXiv v1 paper | Model architecture, training strategy and author-reported metrics | Primary technical source; metrics are on the authors' internal datasets |
| PaddlePaddle/PaddleOCR repository | Upstream implementation, release notes, model/deployment docs and license | Primary source for source tree and version history |
| Official PaddleOCR.js package source | SDK package, types and runtime implementation | Primary source; verify exact npm package/version before adoption |
| paddleocr.dev JavaScript guide | Consolidated SDK behavior, integration caveats and operational observations | Independent third-party guide; cross-check package and official source |
| paddleocr.dev online demo | Product interaction and browser experience | Independent demo built with the official SDK, not the upstream project's hosted product |
| paddleocr.dev CPU benchmark | Independent model comparison and error examples | Useful smoke test, not a broad accuracy study |
| paddleocr.dev license page | License/dependency inventory and audit caveats | Third-party research, not legal advice; re-check our exact dependency closure |

This review uses public pages and the upstream repository as available on 2026-12-22. Re-check versioned documentation, package metadata, model cards, artifact hashes and licenses before shipping.

## 2. PP-OCRv6 paper: architectural takeaways

Paper: [PP-OCRv6: From 1.5M to 34.5M Parameters, Surpassing Billion-Scale VLMs on OCR Tasks](https://arxiv.org/abs/2606.13108)  
Version-specific HTML: https://arxiv.org/html/2606.13108v1  
Upstream repository: https://github.com/PaddlePaddle/PaddleOCR

The paper presents PP-OCRv6 as a specialized detection + recognition system. It does not claim that a single recognition network replaces the detector, crop/rectification, decoding or post-processing stages.

### Main architecture ideas

- **LCNetV4:** a MetaFormer-style backbone that separates spatial token mixing from channel mixing. Structural reparameterization allows richer training-time branches to be fused for inference.
- **RepLKFPN:** a detection feature-pyramid neck using reparameterizable large-kernel depthwise operations to increase receptive field while keeping deployment efficient.
- **Detection supervision:** auxiliary deep supervision and a Dice + Focal objective improve pixel-level text-region learning.
- **Recognition neck:** Small/Medium use EncoderWithLightSVTR, mixing local horizontal character context with local-global attention and additive skip projection.
- **Decoder:** CTC is used for parallel inference decoding. The NRTR auxiliary head contributes during training and is not required in the inference path described by the paper.
- **Tiny:** removes the LightSVTR attention neck and uses a smaller recognition design; its reduced dictionary omits Japanese kana.

The paper's reusable lesson is the separation of concerns and joint optimization of a task-specific detector/recognizer family. ClearOCR should not port LCNetV4 or LightSVTR into Rust. It should first validate published ONNX inference artifacts and keep detection, recognition, image preprocessing, decoding and confidence independently observable.

### Paper-reported benchmark claims

On the authors' internal multi-scenario evaluation:
- PP-OCRv6 Medium reports 86.2% detection H-mean and 83.2% weighted recognition accuracy.
- PP-OCRv6 Small reports 84.1% detection H-mean and 81.3% weighted recognition accuracy.
- Medium's improvement over PP-OCRv5 Server is reported as +4.6 percentage points for detection and +5.1 points for recognition.
- The paper evaluates multiple scenarios including printed and handwritten text, Japanese, blur, distortion, rotation, tables, industrial text and general scenes.
- The paper reports crop-margin prediction consistency of 75.32% for Medium, 67.80% for Small and 54.82% for PP-OCRv5 Server.

These are author-reported task-specific results. Do not compare them numerically with the third-party benchmark's CER, exact item counts or browser timings. The test sets and metrics differ. Treat comparisons against general VLMs as limited to the paper's selected datasets, prompts and evaluation methodology.

### Parameter counts and artifact sizes are different

The model family spans approximately 1.5M–34.5M parameters. The upstream release notes describe Tiny / Small / Medium as approximately 1.5M / 7.7M / 34.5M parameters. These are parameter counts, not download sizes.

For planning, the published paired detector + recognizer files are approximately:
- Tiny: 1.9 MB detector + 4.4 MB recognizer = 6.3 MB.
- Small: 9.6 MB detector + 20.4 MB recognizer = 30.0 MB.
- Medium: 59.4 MB detector + 73.3 MB recognizer = 132.7 MB.

Exact size depends on format and source. The independent benchmark reports Paddle-format decimal MB totals of 6.6 / 31.6 / 139 MB and says ONNX files are within 1 MB of those sizes. Record the actual selected artifact hashes and byte counts instead of copying rounded marketing sizes.

## 3. Independent CPU benchmark: use as a starting point, not a verdict

Source: https://paddleocr.dev/benchmarks  
The page says it was re-run on PaddleOCR 3.8.0 on 2026-12-05.

### Reported results

| Model | Exact items | CER | ONNX Runtime seconds/page | Peak process RAM | Paired model files |
|---|---:|---:|---:|---:|---:|
| PP-OCRv6 Medium | 123/124 | 0.03% | 1.83 s | 2.6–2.8 GB | 139 MB |
| PP-OCRv6 Small | 121/124 | 0.17% | 0.45 s | 1.5–1.7 GB | 31.6 MB |
| PP-OCRv6 Tiny | 111/124 | 9.83% overall; 0.46% excluding Japanese | 0.22 s | 1.2–1.3 GB | 6.6 MB |
| PP-OCRv5 Server | 117/124 | 0.34% | 33.27 s | 3.4–5.0 GB | 173.6 MB |
| PP-OCRv5 Mobile | 117/124 | 0.67% | 0.69 s | 1.5–1.7 GB | 22.1 MB |

Benchmark setup and caveats:
- Five synthetic/fictitious OCR pages with 124 ground-truth text items; a sixth academic page was used for a separate PP-StructureV3 check.
- Corpus covers a monospaced receipt, angled/photographed receipt, invoice, bilingual Chinese/English notice and Japanese notice.
- Linux x86-64, 4-vCPU Intel Xeon around 2.10 GHz, 15 GB RAM, no GPU. The author describes AVX-512 and AMX-capable hardware.
- PaddleOCR 3.8.0, PaddleX 3.8.0, PaddlePaddle 3.2.0 or ONNX Runtime 1.32.0. These are the author's environment details, not ClearOCR's validated support matrix.
- One untimed warm-up, then median of three timed calls per document; sub-second configurations varied up to ±25%.
- Text-item matching allows ground-truth text contained within a predicted line; whitespace and full-width punctuation are normalized.
- The author explicitly notes the small synthetic corpus and that production error rates will be higher.

### What is useful for ClearOCR

- Small is a strong first browser/native candidate: nearly the best accuracy in this tiny test, much lower size than Medium.
- Medium is a useful native quality ceiling, but process RAM matters more than weight size alone.
- Tiny is not an all-language substitute: the benchmark reports severe Japanese failure because its dictionary omits kana.
- Preserve raw predictions and test domain-specific confusions such as capital O vs zero. Do not silently rewrite OCR output.
- Benchmark detector and recognizer separately, then the complete pipeline; include actual image decode, preprocessing, crop handling, inference and post-processing.

Do not quote these figures as expected ClearOCR performance. Re-run on a licensed, representative ClearOCR corpus and target hardware.

## 4. PaddleOCR.js: browser architecture and integration details

Official SDK source:
- Repository: https://github.com/PaddlePaddle/PaddleOCR/tree/main/paddleocr-js
- SDK package source: https://github.com/PaddlePaddle/PaddleOCR/tree/main/paddleocr-js/packages/core
- Package: https://www.npmjs.com/package/@paddleocr/paddleocr-js
- Browser guide: https://paddleocr.dev/javascript
- Official browser deployment documentation: https://www.paddleocr.ai/latest/en/version3.x/inference_deployment/cross_platform/browser.html

The upstream SDK package metadata at the review point identifies @paddleocr/paddleocr-js version 0.4.2, ESM-only, Apache-2.0. It depends on ONNX Runtime Web, OpenCV.js, js-yaml and clipper-lib. The official quick start uses PaddleOCR.create(), predict(), getInitializationSummary() and dispose().

### Supported shape and model selection

The SDK returns one result object per image:
- source image dimensions,
- recognized line items with text, score and polygon,
- detection / recognition / total timing metrics,
- detected box and recognized line counts,
- runtime/provider metadata.

Model presets listed by the current guide:
- PP-OCRv6 Small detector + recognizer: around 31.2 MB; select explicitly with ocrVersion PP-OCRv6 and a supported language.
- PP-OCRv6 Tiny: around 6.3 MB; select detector and recognizer model names explicitly.
- PP-OCRv5 Mobile: around 21.5 MB.
- PP-OCRv6 Medium is not a built-in browser preset. The SDK exposes custom model asset options, so a custom export may be testable, but compatibility and memory must be demonstrated.

Language coverage in the browser package is not the full Python/PaddleOCR list. The guide lists Chinese, Traditional Chinese, English, Japanese and a set of Latin-script languages for PP-OCRv6. It says Korean, Cyrillic, Arabic, Thai and Devanagari models are not available in the SDK presets. Tiny's dictionary omits Japanese kana. ClearOCR must publish an explicit tested language/model matrix.

### Runtime and threading

- Backend can be selected as auto, WebGPU or WASM. Auto attempts WebGPU and falls back to WASM; WASM is CPU inference.
- Dedicated SDK worker mode is available. Inference blocks the thread it runs on; use a worker to keep the UI responsive.
- Worker mode uses the SDK's own worker transport rather than ONNX Runtime's WASM proxy. The guide notes OffscreenCanvas is required and cv.Mat input is not supported in worker mode.
- Threaded WASM requires SharedArrayBuffer and cross-origin isolation. The guide's demo host can run without COOP/COEP but then uses single-threaded WASM when WebGPU is unavailable.
- Set WASM asset paths explicitly and pin them to the ONNX Runtime version actually shipped. Do not use an unversioned CDN path in a reproducible release.
- The official SDK bundles substantial browser dependencies; the third-party guide reports an 11.3 MB worker JavaScript asset for version 0.4.2. Measure the actual production bundle and runtime assets.

The ClearOCR GitHub Pages setup should not assume it can serve COOP/COEP headers. Prototype the single-threaded WASM fallback first, test WebGPU separately, and decide whether a host supporting cross-origin isolation is worth the operational trade-off.

### Model acquisition, caching and reliability

The guide describes several operational problems with default remote model loading:
- model CDN CORS headers can fail intermittently,
- detector and recognizer archives are tens of megabytes,
- the SDK does not expose model-download progress events,
- models need caching to avoid repeated downloads.

Its demo works around this by acquiring model archives itself, passing Blob URLs into the SDK, and storing models in Cache Storage. It also describes rebuilding a tar archive from Hugging Face ONNX files as a fallback.

The SDK's custom model contract documented at the time requires an **uncompressed ustar TAR** containing inference.onnx and inference.yml. The model_name in inference.yml must match the configured model name. A gzip-compressed tar.gz is not accepted by the documented parser.

ClearOCR should not blindly copy the demo loader. Build a provider-neutral model acquisition layer:
1. Model manifest pins model ID, component role, version/revision, source URL(s), format, size and SHA-256.
2. User explicitly chooses to acquire the model; no implicit network request.
3. Stream download with cancellation/progress, enforce size limits, verify hash, validate archive entries and metadata, then atomically persist.
4. Support a trusted user-configured mirror/local file path.
5. Cache and quota failures are surfaced; model clear/remove is available.
6. Runtime is initialized only after verified assets are present.
7. The app records exact runtime/model provenance in every result.
8. Object URLs and sessions are disposed on release/page lifecycle.

Never trust a URL, TAR, YAML, ONNX file or model output solely because it came from an upstream CDN.

### Visualization and workflow ideas

The online demo demonstrates useful UX:
- drag/drop, paste and sample images,
- image stays visible with text polygons overlaid,
- line result and polygon selection can be synchronized,
- confidence filtering is separate from detection thresholds,
- detection pixel threshold, box score, unclip ratio and image-side limits are adjustable,
- re-run uses the selected options,
- text and JSON output can be copied/exported,
- Python reproduction config and runtime/model settings improve reproducibility,
- downloaded model state and model-size information are visible.

For ClearOCR, adopt the underlying workflow principles rather than copying the visual design:
- raw result and filtered view must remain separate,
- confidence thresholds and detection settings must be named distinctly,
- selections should cross-highlight between text and image region,
- settings plus model/runtime identity should be exportable with result JSON,
- expose stage timings and warnings,
- include keyboard-accessible polygon/line selection and a text-only fallback.

## 4A. Hugging Face model artifacts: direct ONNX availability

The PaddlePaddle Hugging Face team article and [PP-OCRv6 collection](HUGGINGFACE_PP_OCRV6.md) expose all three tiers as separate detector/recognizer ONNX repository pairs, in addition to Paddle inference and safetensors variants. This removes the need to start by exporting Paddle-format model weights for the initial ONNX proof of concept.

Start with the Small ONNX pair:
- [Small detector ONNX](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx)
- [Small recognizer ONNX](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx)

The inspected Small repositories contain inference.onnx, inference.yml and inference.json. The YAML files define important parts of the pipeline: detector BGR preprocessing, resize/normalization and DB postprocessing; recognizer input shape, preprocessing, CTC decoding and character dictionary. The ONNX files alone are not an OCR pipeline.

Observed ONNX graph sizes are approximately 6.24 MB Tiny, 31.08 MB Small and 138.6 MB Medium (detector + recognizer, rounded). These are graph file sizes only; exclude config files, runtime, browser bundle, cache and peak tensors. See the linked inventory for all six model repositories, inspected file trees, the browser SDK custom TAR contract, license metadata and language-count discrepancies.

The Hugging Face article documents PaddleOCR Python backends for Paddle Inference, Transformers and ONNX Runtime. Its Python ONNX Runtime route still uses the PaddleOCR pipeline and preprocessing/postprocessing. It is a useful parity baseline, not proof that a raw ONNX graph can be called as a complete OCR pipeline from Rust.

The official PaddleOCR.js custom-model contract appears compatible in shape with the Hugging Face ONNX repository contents: an uncompressed ustar archive containing inference.onnx and inference.yml, with matching model_name. Treat this as a testable integration path, not an already-validated compatibility claim. Prototype it using Small before Medium.

## 5. Broader PaddleOCR ecosystem: keep capability boundaries clear

| Component | Primary job | ClearOCR disposition |
|---|---|---|
| PP-OCRv6 | Text detection + line recognition | Evaluate first |
| PaddleOCR.js | Browser wrapper for PP-OCR detection/recognition | Prototype as possible SDK option and UX reference |
| Image preprocessing modules | Orientation, rectification/unwarping and normalization | Evaluate individual small components only where they improve OCR |
| PP-StructureV3 | Layout/structure pipeline for text, tables, formulas, charts and structured Markdown/JSON | Separate optional document-analysis workstream |
| PP-DocLayout models | Document element detection and reading order/layout | Separate geometry/layout evaluator |
| PaddleOCR-VL-1.8 | 0.9B document VLM/parser, structured document output | Not a default CPU/browser dependency; evaluate only as optional higher-resource backend |

Do not assume PaddleOCR.js exposes PP-StructureV3, formulas, chart extraction, full PDF processing or PaddleOCR-VL. The browser SDK guide describes text detection and recognition over image inputs. Higher-level document parsing belongs to a distinct deployment/runtime and product contract.

A sensible ClearOCR progression is:
1. high-quality page-level OCR with polygons and per-line scores;
2. orientation/deskew and image-quality suggestions;
3. layout-region detection and reading-order modeling;
4. table/formula/chart reconstruction;
5. optional VLM semantic interpretation if a user explicitly enables a higher-resource backend.

## 6. Licensing and supply-chain review

### What is established by upstream metadata

- PaddleOCR repository top-level LICENSE is Apache License 2.0.
- The official PaddleOCR.js package metadata identifies the package as Apache-2.0.
- The independent license page reports Apache-2.0 for its checked model cards, but it explicitly says not every model/download mirror was reviewed.
- The third-party page identifies the browser SDK dependency licenses as ONNX Runtime Web MIT, js-yaml MIT, OpenCV.js Apache-2.0 and clipper-lib as BSL in its npm audit.
- The third-party Python dependency analysis found LGPL/MPL-related dependencies in the larger PaddleOCR Python installation. This matters if ClearOCR redistributes that runtime or a frozen Python application; do not import the entire Python environment casually.

### Required before adoption

- Review the exact pinned PaddleOCR source tag/commit and preserve Apache license/notices.
- Review exact model-card license and model revision for each detector/recognizer/layout model; do not infer from a sibling model.
- Generate an SBOM and license report from the exact JS/Rust/Python dependency graph actually shipped.
- Confirm the actual clipper-lib license/version and any transitive dependencies using package metadata and lockfiles.
- Review upstream file-level attribution headers if copying/vendoring source; do not copy training code blindly.
- Review fonts, language dictionaries, datasets and test fixtures independently.
- Retain upstream copyright/attribution and mark modifications if distributing modified Apache-licensed files.
- Do not imply PaddlePaddle/Baidu endorsement or use their trademarks as ClearOCR branding.

This is an engineering due-diligence checklist, not a legal opinion.

## 7. ClearOCR-specific architecture and implementation gap

Repository audit at the review point:
- clearocr-core decodes bounded raster bytes and calls the deterministic recognizer.
- clearocr-app exposes OcrService and reducer state for job lifecycle.
- clearocr-model reports that no ONNX runtime or model artifact is configured.
- clearocr-wasm exports recognize_image and calls the shared OcrService.
- The browser app has not yet been upgraded to a worker-backed inference pipeline.
- The current OCR recognizer is the documented experimental 5x7 template baseline (upper/lowercase Latin, digits).

Therefore:
- there is no existing neural model to switch from OCRia-nano to PP-OCRv6 yet;
- the model task is a feasibility spike and architecture/contract addition;
- browser SDK use must not bypass the shared application behavior contract or create a separate UI-only OCR path;
- do not turn ClearOCR into a JavaScript-first app solely because the PaddleOCR SDK is TypeScript.

Possible integration paths to prototype, then compare:
1. **Native Rust + ONNX Runtime:** use a narrow Rust model adapter and validated ONNX detection/recognition artifacts. This best preserves the shared Rust engine, but verify the exact opset/operators, preprocessing, decoder and runtime packaging.
2. **Browser JS SDK adapter:** integrate PaddleOCR.js behind the browser app's inference provider boundary. This may be the shortest browser route, but it introduces a TypeScript dependency, two runtime ecosystems and potential differences between native and browser results.
3. **Shared exported ONNX model contract:** use the same versioned detector/recognizer artifacts with ONNX Runtime native and Web where supported. Keep preprocessing, postprocessing, dictionaries and thresholds consistent; prove parity rather than assuming it.
4. **Self-hosted PaddleOCR API:** retain as an optional integration for higher-resource structured document parsing, not the default local-first OCR path.

Do not commit model binaries. Use explicit download manifests and integrity checks.

## 8. Recommended ClearOCR experiment matrix

| Dimension | Required variants |
|---|---|
| Models | PP-OCRv6 Tiny, Small, Medium; current deterministic baseline; current OCRia-nano candidate only if the pinned artifacts are actually available |
| Runtimes | Native CPU ONNX Runtime; browser WASM single-thread; browser WASM threaded if host permits; WebGPU where available |
| Inputs | Clean printed Latin; receipt; invoice/table; screenshot; photographed/rotated page; blur/low contrast; multilingual including Japanese; small text and mixed fonts |
| Metrics | CER, WER, exact-line accuracy, detection recall/IoU, false acceptance, abstention, per-stage latency, throughput, cold-start, peak memory, download/bundle size |
| Reproducibility | Corpus manifest/hashes, exact model hashes, runtime/browser/OS versions, hardware, thread/provider settings, preprocessing/threshold config, warmup/repetition protocol |
| UX | Worker responsiveness, cancellation, progress, cache state, result overlay correctness, keyboard navigation, export/replay of settings |

Keep results by input slice. An aggregate score can conceal script-specific failures, line grouping errors, or a latency outlier.

## 9. Decision gates

Do not choose PP-OCRv6 as ClearOCR's default merely because the independent benchmark looks strong. Adopt a model only if:
- it has a verified license/provenance record,
- exact model assets are checksum-pinned and explicitly acquired,
- native and/or browser support is proven for the intended target,
- complete-pipeline quality beats the current path on a licensed representative corpus,
- resource use meets the supported hardware envelope,
- adapter parity and typed failure behavior pass,
- the user can see which engine/model produced each line.

Initial default recommendation for the spike: **PP-OCRv6 Small**. Benchmark Tiny as the low-footprint option and Medium as the quality ceiling. Do not select Medium for browser without a separately measured custom-model proof. Do not select Tiny for a workflow that requires Japanese.

## 10. Primary references

### Paper and upstream
- PP-OCRv6 paper (arXiv): https://arxiv.org/abs/2606.13108
- PaddlePaddle team article: https://huggingface.co/blog/PaddlePaddle/pp-ocrv6
- PaddlePaddle model collection: https://huggingface.co/collections/PaddlePaddle/pp-ocrv6
- PP-OCRv6 paper v1 HTML: https://arxiv.org/html/2606.13108v1
- PaddleOCR upstream repository: https://github.com/PaddlePaddle/PaddleOCR
- PaddleOCR v3.8.0 release: https://github.com/PaddlePaddle/PaddleOCR/releases/tag/v3.8.0
- Upstream repository license: https://github.com/PaddlePaddle/PaddleOCR/blob/main/LICENSE
- PaddleOCR.js source: https://github.com/PaddlePaddle/PaddleOCR/tree/main/paddleocr-js
- Official SDK package manifest: https://github.com/PaddlePaddle/PaddleOCR/blob/main/paddleocr-js/packages/core/package.json
- Official SDK README: https://github.com/PaddlePaddle/PaddleOCR/blob/main/paddleocr-js/packages/core/README.md

### Model and browser deployment
- PaddleOCR model usage docs: https://www.paddleocr.ai/main/en/version3.x/module_usage/text_recognition.html
- PP-OCRv6 overview: https://www.paddleocr.ai/latest/en/version3.x/algorithm/PP-OCRv6/PP-OCRv6.html
- Official browser deployment: https://www.paddleocr.ai/latest/en/version3.x/inference_deployment/cross_platform/browser.html
- ONNX Runtime Web: https://onnxruntime.ai/docs/tutorials/web/

### Independent implementation, demo, benchmark and license notes
- Browser SDK guide: https://paddleocr.dev/javascript
- Online browser demo: https://paddleocr.dev/online
- CPU benchmark and methodology: https://paddleocr.dev/benchmarks
- License/dependency audit: https://paddleocr.dev/license

### ClearOCR internal references
- [Hugging Face PP-OCRv6 artifact inventory](HUGGINGFACE_PP_OCRV6.md)
- [ONNX Runtime Web notes](ONNX_RUNTIME_WEB.md)
- [OCR evaluation methodology](OCR_EVALUATION.md)
- [Image input contract](IMAGE_INPUTS.md)
- [Model quantization plan](../MODEL_QUANTIZATION.md)
- [Optional model runtime tasks](../tasks/P5-model-runtime.md)
- [Architecture](../ARCHITECTURE.md)
- [Third-party and model licensing](../THIRD_PARTY_AND_MODEL_LICENSES.md)

## Change log

- 2026-12-22: Initial integration-focused research snapshot covering paper, v3.8.0, browser SDK 0.4.2, demo behavior, independent benchmark and license audit.
- 2026-12-22: Added Hugging Face team article and collection review; inventoried all six ONNX detector/recognizer repositories and clarified custom SDK archive feasibility.
