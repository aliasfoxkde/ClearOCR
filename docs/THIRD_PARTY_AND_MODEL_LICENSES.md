# Third-Party and Model Licensing

This is an engineering checklist, not legal advice. The ClearOCR-authored application code is licensed under MIT; see the repository [LICENSE](../LICENSE). That license does not automatically apply to third-party dependencies, models, datasets, fonts or sample images.

## Application and dependencies

- Preserve the MIT license and copyright notice in copies/distributions of ClearOCR-authored code.
- Review every Rust, JavaScript, WASM and native dependency for license compatibility and required notices.
- Generate a dependency license report and SBOM for releases.
- Keep source and binary notices aligned with the actual dependency versions shipped.

## PDF dependencies (planned)

### Mozilla PDF.js

- Browser PDF parser/display renderer and worker.
- Upstream repository license: Apache-2.0. Preserve the license and review notices for every shipped worker/support asset.
- Pin the exact npm package and lockfile revision; self-host assets and do not rely on CDN delivery.
- Source: https://github.com/mozilla/pdf.js and https://github.com/mozilla/pdf.js/blob/master/LICENSE.

### pdfium-render and PDFium

- pdfium-render Rust wrapper is MIT OR Apache-2.0; it does not bundle PDFium.
- PDFium has its own BSD-style license and bundled third-party dependencies. A prebuilt binary distributor's repository license does not replace PDFium or dependency notices.
- Pin the wrapper version and each PDFium archive revision/hash per OS/architecture. Bundle libraries only after notice closure, compatibility and security review; never fetch the native runtime from an application session.
- Sources: https://docs.rs/pdfium-render/latest/pdfium_render/, https://github.com/chromium/pdfium/blob/main/LICENSE and https://github.com/bblanchon/pdfium-binaries.

See [PDF support research](knowledge/PDF_SUPPORT_RESEARCH.md) and [ADR-0006](decisions/ADR-0006-pdf-support-architecture.md).

## Model artifacts

### OCRia-nano (existing baseline)

OCRia-nano is a multi-component model pipeline, not a single undifferentiated file. The exact license for each published component and quantized artifact must be checked. Modified OpenRAIL terms have been reported; do not assume the model is MIT/Apache or that a free standalone utility automatically satisfies all terms.

### PP-OCRv6 (research candidate — 2026-12-23)

PP-OCRv6 models from PaddlePaddle are published under **Apache 2.0** license on Hugging Face. Research phase evaluated three tiers:

- **PP-OCRv6 Tiny:** det 1.8 MB + rec 4.5 MB = 6.3 MB total
  - Source: https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_det_onnx, https://huggingface.co/PaddlePaddle/PP-OCRv6_tiny_rec_onnx
  - License: Apache 2.0
  - Status: Evaluated; rejected due to poor Japanese accuracy (29.1% CER)

- **PP-OCRv6 Small:** det 9.9 MB + rec 21.2 MB = 31.1 MB total
  - Source: https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx, https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx
  - License: Apache 2.0
  - Status: **Recommended** for production integration pending real-world validation
  - Revisions pinned in `experiments/paddleocr/manifest/hf-artifacts.json`

- **PP-OCRv6 Medium:** det 62.0 MB + rec 76.6 MB = 138.6 MB total
  - Source: https://huggingface.co/PaddlePaddle/PP-OCRv6_medium_det_onnx, https://huggingface.co/PaddlePaddle/PP-OCRv6_medium_rec_onnx
  - License: Apache 2.0
  - Status: Evaluated; rejected due to footprint and latency with no accuracy advantage over Small

**License compatibility:** Apache 2.0 is compatible with ClearOCR's MIT/Apache-2.0 dual license. Models may be redistributed with attribution and license notice.

**Before production integration:**
1. Verify exact model revisions and SHA-256 checksums
2. Review Apache 2.0 terms for use, redistribution, modification, and attribution
3. Record model provenance in manifest with publisher, source URL, revision, hash, file size, format, and license
4. Test on real-world corpora with licensed test images
5. Confirm no additional restrictions beyond Apache 2.0

**General requirement:** Before model acquisition/distribution, record publisher, source URL, exact revision, SHA-256, file size, format/opset, quantization, model card, license text and restrictions. Review use, redistribution, modification, commercial use, attribution and acceptable-use provisions. Keep weights outside the application license and do not bundle/mirror until rights are confirmed.

## Datasets and fonts

Every fixture/template font requires provenance and a license record. Separate synthetic fixtures generated from licensed fonts from third-party scans or public datasets. Do not commit user documents or scraped samples with unclear rights.

## Required release artifacts

- Dependency license inventory.
- Third-party notices.
- SBOM.
- Model manifest and checksums for any supported model pack.
- Dataset/font provenance records for shipped fixtures.
- Written review record for non-standard or restricted licenses.

See [THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md) for the register and release checklist.
