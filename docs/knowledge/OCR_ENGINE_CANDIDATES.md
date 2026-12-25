# OCR Engine Candidate Review

**Reviewed:** 2026-12-23
**Status:** Evaluation shortlist only. No new engine is approved for production by this document.

## Decision summary

Keep a deterministic, model-free path for the narrow cases it can solve cheaply. Evaluate a pure-Rust LSTM engine as the general CPU fallback, and retain PP-OCRv6 Small as the stronger detector/recognizer comparison. Do not add all candidates to the product. The feasibility spike must select one useful general fallback or document why none meets the release gates.

The terms matter:

- **Deterministic/model-free OCR** means image algorithms, segmentation, templates and explicit rules; no trained weights.
- **Pure-Rust engine** describes implementation/runtime dependencies. It may still use learned model weights. Tesseract LSTM and ocrs are not model-free.
- **No C/C++ dependency** is a separate build/runtime criterion. Verify the exact crate feature set and target.

## Candidates

| Candidate | Implementation | Useful properties | Constraints / open questions | Disposition |
|---|---|---|---|---|
| ClearOCR classical | Existing Rust Otsu, connected components, line grouping and fixed 5×7 templates | No model files; CPU-light; interpretable diagnostics; can remain a very fast specialist | Restricted to clean uppercase Latin/digits; isolated-component assumptions fail on touching/detached glyphs and arbitrary fonts | Keep and improve as a narrow fast path; never claim general OCR |
| `tesseract-core` 5.5.3-0 | Pure-Rust port of Tesseract 5 LSTM | Stable public API; documented no C compilation or `*-sys` dependencies; wasm-safe core; page segmentation, thresholding and dictionaries | Current docs state the `eng` LSTM model is supported; legacy OEM 0 is not implemented; pre-release version and limited docs coverage; verify registry availability/features in a clean build | High-priority feasibility candidate, especially for English CPU/WASM |
| `tesseroxide` 0.1.0 | Pure-Rust Tesseract 5.5.4 / Leptonica 1.87 port | Reads external `.traineddata`; line/page recognition, layout analysis, PSM and result hierarchy; documents a multilang module | Very early API; confirm actual language combinations, wasm32 build/runtime, dependencies, licence and memory; no models bundled | Evaluate alongside tesseract-core; do not assume multilang/WASM parity |
| `ocrs` 0.14.0 | Rust OCR pipeline using learned ONNX models through RTen | Rust library with wasm-bindgen path; detection + recognition pipeline; MIT OR Apache-2.0 crate metadata | Upstream labels it early preview; current language support is Latin alphabet; requires separate model artifacts and explicit model lifecycle; learned model, not deterministic OCR | Secondary benchmark candidate if useful against Tesseract/PP-OCRv6 |
| PP-OCRv6 Small | Existing ClearOCR native ONNX detector/recognizer prototype; browser PaddleOCR.js proof-of-concept | Existing pipeline and preprocessing/decoding work; multilingual comparison; strongest current model-based candidate in project research | Not integrated into `clearocr-app`; explicit acquisition transport is implemented (PR #32); browser/native runtime and real-world quality gates remain open | Retain as the model fallback benchmark and likely integration candidate |
| `tesseract-rs` 0.6.x | Rust bindings around compiled/system C++ Tesseract and Leptonica | Useful native reference implementation and compatibility/oracle path | Not pure Rust; C/C++ toolchain and native packaging burden; not the shared WASM engine | Optional native-only comparison, not the default cross-platform architecture |

## Model artifacts are a separate decision

Tesseract-compatible engines require external `.traineddata` files. Evaluate the official `tessdata_fast` model family against the best/standard model where relevant. Model data must be separately versioned, hashed, licensed and acquired with explicit user consent. Do not bundle a language model merely because the engine crate is Apache-2.0.

The pure-Rust implementation's code licence does not automatically establish the licence or redistribution rights of its model files, dictionaries, fonts or test data. Record every artifact independently.

## Required feasibility spike

For each serious candidate, record:

1. **Build:** clean Linux and Windows builds; wasm32 build and browser smoke test; exact enabled Cargo features; confirm no native C/C++ toolchain or system library is pulled into the intended path.
2. **Runtime:** model load time, first-page latency, steady-state page/region latency, peak RSS, WASM memory, output binary/WASM size and concurrent-job behavior.
3. **Quality:** CER, WER, exact-line accuracy, detection recall/IoU, reading order, Unicode behavior and error slices on the same licensed corpus.
4. **Scope:** tested languages/scripts, printed vs photographed, small text, skew, blur, low contrast, noise, compression, tables/columns and page segmentation.
5. **Integration:** stable region geometry, cancellation/disposal, model provenance, configurable dictionaries/character restrictions and ability to process a cropped uncertain region.
6. **Licensing:** code, model, dictionary, fonts, corpus and dependency closure; record source revision and checksums.

Run all engines on the same corpus and target hardware. Include cold start and warm steady-state results; do not compare numbers from different corpora or execution environments.

## Current PP-OCRv6 evidence and quantization caution

- The `docs/medium-int8-followup` branch contains a re-run of the FP32 PP-OCRv6 Small synthetic benchmark and machine-readable raw/scored outputs. Carry these artifacts forward as reproducibility evidence.
- That re-run still uses the project's small synthetic corpus. It is not real-world validation and does not establish a general accuracy claim.
- Dynamic INT8 quantization reduced the Small artifact footprint in the experiment but the detector fails on variable Resize shapes. Its accuracy impact was therefore not measured.
- Medium INT8 is only a proposed static-quantization experiment. There is no working Medium INT8 pipeline or measured quality/latency result. It does not replace the Small FP32 reference or block the release.

## Sources

- `tesseract-core`: https://docs.rs/tesseract-core/latest/tesseract_core/ and https://crates.io/crates/tesseract-core
- `tesseroxide`: https://docs.rs/tesseroxide/latest/tesseroxide/
- `ocrs`: https://docs.rs/ocrs/latest/ and https://github.com/robertknight/ocrs
- Native C++ wrapper: https://crates.io/crates/tesseract-rs
- Tesseract upstream: https://github.com/tesseract-ocr/tesseract
- Official fast model data: https://github.com/tesseract-ocr/tessdata_fast
- ClearOCR PP-OCRv6 research: [PaddleOCR ecosystem](PADDLEOCR_ECOSYSTEM.md), [ADR-0005](../decisions/ADR-0005-paddleocr-integration.md), [benchmark report](../../experiments/paddleocr/BENCHMARK_REPORT.md)

Re-check crate versions, build features, model artifacts and licences at implementation time. Registry documentation and upstream project status can move independently.
