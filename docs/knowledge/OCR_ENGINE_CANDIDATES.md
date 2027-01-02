# OCR Engine Candidate Review

**Reviewed:** 2026-12-28
**Status:** Research record plus the APP-025 feasibility-spike decision. PP-OCRv6 Small is integrated behind the optional `inference` feature, but production quality remains gated on representative held-out evidence. No third engine is approved.

## Decision summary

Keep a deterministic, model-free path for the narrow cases it can solve cheaply. PP-OCRv6 Small is the selected optional model fallback and is integrated behind the `inference` feature. The pure-Rust feasibility spike recorded no-go for immediate third-engine integration; do not add another engine without evidence that it clears the existing quality/runtime gates.

The terms matter:

- **Deterministic/model-free OCR** means image algorithms, segmentation, templates and explicit rules; no trained weights.
- **Pure-Rust engine** describes implementation/runtime dependencies. It may still use learned model weights. Tesseract LSTM and ocrs are not model-free.
- **No C/C++ dependency** is a separate build/runtime criterion. Verify the exact crate feature set and target.

## Candidates

| Candidate | Implementation | Useful properties | Constraints / open questions | Disposition |
|---|---|---|---|---|
| ClearOCR classical | Existing Rust Otsu, connected components, line grouping and fixed 5×7 templates | No model files; CPU-light; interpretable diagnostics; can remain a very fast specialist | Restricted to clean Latin (upper/lower)/digits; isolated-component assumptions fail on touching/detached glyphs and arbitrary fonts | Keep and improve as a narrow fast path; never claim general OCR |
| `tesseract-core` 5.5.3-0 | Pure-Rust port of Tesseract 5 LSTM | Stable public API; documented no C compilation or `*-sys` dependencies; wasm-safe core; page segmentation, thresholding and dictionaries | Current docs state the `eng` LSTM model is supported; legacy OEM 0 is not implemented; pre-release version and limited docs coverage; verify registry availability/features in a clean build | High-priority feasibility candidate, especially for English CPU/WASM |
| `tesseroxide` 0.1.0 | Pure-Rust Tesseract 5.5.4 / Leptonica 1.87 port | Reads external `.traineddata`; line/page recognition, layout analysis, PSM and result hierarchy; documents a multilang module | Very early API; confirm actual language combinations, wasm32 build/runtime, dependencies, licence and memory; no models bundled | Evaluate alongside tesseract-core; do not assume multilang/WASM parity |
| `ocrs` 0.14.0 | Rust OCR pipeline using learned ONNX models through RTen | Rust library with wasm-bindgen path; detection + recognition pipeline; MIT OR Apache-2.0 crate metadata | Upstream labels it early preview; current language support is Latin alphabet; requires separate model artifacts and explicit model lifecycle; learned model, not deterministic OCR | Secondary benchmark candidate if useful against Tesseract/PP-OCRv6 |
| PP-OCRv6 Small | Existing ClearOCR native ONNX detector/recognizer prototype; browser PaddleOCR.js proof-of-concept | Existing pipeline and preprocessing/decoding work; multilingual comparison; strongest current model-based candidate in project research | Integrated into `clearocr-app` behind `inference`; explicit checksum-verified acquisition is implemented. Real-world held-out quality and native runtime/package gates remain open | Keep as the optional model fallback; no production-quality claim |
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

## Feasibility spike results and decision (2026-12-25)

The APP-025 source/license/build investigation is complete (read-only; no crates were built or benchmarked). Updated facts for the three pure-Rust candidates, then the recorded selection/rejection.

### Updated candidate facts

| Dimension | tesseract-core 5.5.3-0 | tesseroxide 0.1.0 | ocrs 0.14.0 |
|---|---|---|---|
| Published | 2026-12-07 (1 version, ~21 downloads) | 2026-12-12 (1 version, ~50 downloads) | 2026-11-08 (22 versions, ~988k downloads) |
| Last activity | repo commit 2 d ago (tangled.org) | push 2026-12-13 | push 2026-12-13 |
| License (SPDX) | Apache-2.0 | Apache-2.0 | MIT OR Apache-2.0 |
| Copyleft? | No | No | No |
| Pure Rust / FFI | Pure-Rust **port** of Tesseract 5.5.3 (not FFI) | Pure-Rust **port** of Tesseract 5.5.4 (not FFI) | Pure Rust (neural net via RTen; not a Tesseract port) |
| C/C++ deps | None (`image`, `flate2` rust_backend) | None (own pure-Rust codecs) | None (RTen end-to-end Rust) |
| wasm32 / browser | **Yes** — wasm-safe core, wasm-bindgen demo, CI wasm gate | **No documented support**; native-only releases; heavily threaded | **Yes** — `export-wasm` default feature, wasm API, RTen wasm builds |
| Languages | Via `.traineddata` (Tesseract ecosystem; `eng` verified) | Via `.traineddata`; 321 models, multilingual, RTL, CJK | **Latin only** (stock models) |
| Runtime model download | None (caller supplies traineddata bytes) | None (models not bundled; external tessdata required) | **CLI auto-downloads to `~/.cache/ocrs` on first run**; library requires caller-supplied ONNX |
| Geometry output | Yes — layout API + 10 renderers (TSV/hOCR/ALTO/PAGE XML/box…) | Yes — TSV/hOCR/ALTO/PAGE XML/box + Rust result hierarchy | Yes — oriented word bboxes, lines, chars, JSON layout |
| Maturity risk | Highest: first publish 18 d ago, pre-release, off-GitHub host, single maintainer | High: v0.1.0, 13 d old, single maintainer, no wasm | Moderate: "early preview", Latin-only, but 3 yrs of releases and large user base |

Naming caveat: the crates.io `tesseract-core` is a from-scratch pure-Rust **port** of Tesseract 5.5.3, not an FFI binding; `pasteurlabs/tesseract-core` on GitHub is an unrelated Python project (name collision). All three are pure Rust with permissive licenses and return word/line geometry; none links Tesseract/Leptonica C/C++.

### Decision: no-go for immediate integration

No pure-Rust general fallback is integrated at this time. Rationale:

1. **Accuracy cannot be validated.** The spike's quality gate (CER/WER/exact-line on the same licensed corpus) is blocked: ClearOCR has no Tier-C licensed real-world corpus yet (APP-027). Selecting an engine without accuracy evidence would be an ungrounded quality claim, which the repository rules forbid.
2. **The Tesseract ports are too immature.** `tesseract-core` and `tesseroxide` are single-maintainer projects weeks old with negligible adoption (~21 and ~50 downloads) and pre-release/0.1.0 versions. Integrating either as a production fallback carries unacceptable maturity risk.
3. **`ocrs` overlaps the selected neural path.** ClearOCR already wires PP-OCRv6 Small as its neural engine (APP-008). `ocrs` is a second neural (RTen/ONNX) engine; adding it increases model/bundle complexity without a demonstrated accuracy benefit over PP-OCRv6. Its Latin-only scope matches ClearOCR's initial scope, but that is not a reason to add a redundant engine.
4. **No license or C/C++ blockers exist** — the rejection is about maturity and evidence, not licensing.

### Strongest candidate and re-evaluation triggers

`ocrs` 0.14.0 is the strongest candidate for a future general fallback: most mature (22 releases, ~988k downloads, 1,938 stars, active), pure Rust, permissive license, explicit wasm support, CPU-only RTen, word/line geometry output. Re-evaluate it only when all of the following hold:

- A licensed real-world corpus (Tier-C) exists, enabling an accuracy benchmark against PP-OCRv6 Small on identical inputs.
- PP-OCRv6 Small is production-validated (APP-008 quality gate closed), establishing whether a fallback is needed at all.
- A clean offline build + wasm smoke test passes with bundled/pre-seeded models (no CLI auto-download).
- The "early preview" quality caveat is resolved or acceptable for the fallback's narrow role.

Until then, retain the deterministic fast path (narrow specialist) and PP-OCRv6 Small (model fallback) as the two-path architecture. Do not add a third engine.

### Gated work (not completed by this spike)

- Runtime measurements (model load, latency, peak RSS, wasm memory, binary size) — requires builds on target hardware.
- Quality benchmark (CER/WER/exact-line/recall/IoU) — requires the licensed corpus (APP-027 Tier-C).
- Windows build and browser parity — requires Windows VM and browser test infrastructure.
- This spike was a read-only source/license investigation; no crates were built or benchmarked.

## Current PP-OCRv6 evidence and quantization caution

- The `docs/medium-int8-followup` branch contains a re-run of the FP32 PP-OCRv6 Small synthetic benchmark and machine-readable raw/scored outputs. Carry these artifacts forward as reproducibility evidence.
- That re-run still uses the project's small synthetic corpus. It is not real-world validation and does not establish a general accuracy claim.
- Dynamic INT8 quantization reduced the Small artifact footprint (~8.2 MB) and measures ~96% exact-line with degradation on complex slices (the earlier "detector fails on variable Resize shapes" report was a benchmark-script preprocessing bug, resolved 2026-12-23). FP16 (15.6 MB, lossless) is the production target.
- Medium INT8 was measured 2027-01-02 and rejected: static is broken (exact-line 0.000–0.289, CER ~0.30), dynamic is degraded (0.667–0.867, worse than Small INT8 dynamic), latency 4–7x worse than FP32, peak RSS 4x baseline. It does not replace the Small FP32/FP16 reference or block the release. Full matrix: `experiments/paddleocr/docs/QUANTIZATION_MATRIX_RESULTS.md`.

## Sources

- `tesseract-core`: https://crates.io/api/v1/crates/tesseract-core · https://tangled.org/hammerklavier.tngl.sh/tesseract-rust · https://docs.rs/tesseract-core/latest/tesseract_core/
- `tesseroxide`: https://crates.io/api/v1/crates/tesseroxide · https://github.com/cafercangundogdu/tesseroxide · https://docs.rs/tesseroxide/latest/tesseroxide/
- `ocrs`: https://crates.io/api/v1/crates/ocrs · https://github.com/robertknight/ocrs · https://github.com/robertknight/rten · https://docs.rs/ocrs/latest/
- Native C++ wrapper: https://crates.io/crates/tesseract-rs
- Tesseract upstream: https://github.com/tesseract-ocr/tesseract
- Official fast model data: https://github.com/tesseract-ocr/tessdata_fast
- ClearOCR PP-OCRv6 research: [PaddleOCR ecosystem](PADDLEOCR_ECOSYSTEM.md), [ADR-0005](../decisions/ADR-0005-paddleocr-integration.md), [benchmark report](../../experiments/paddleocr/BENCHMARK_REPORT.md)

Re-check crate versions, build features, model artifacts and licences at implementation time. Registry documentation and upstream project status can move independently.
