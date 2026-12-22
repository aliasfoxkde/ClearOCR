# Third-Party and Model Licensing

This is an engineering checklist, not legal advice. The ClearOCR-authored application code is licensed under MIT; see the repository [LICENSE](../LICENSE). That license does not automatically apply to third-party dependencies, models, datasets, fonts or sample images.

## Application and dependencies

- Preserve the MIT license and copyright notice in copies/distributions of ClearOCR-authored code.
- Review every Rust, JavaScript, WASM and native dependency for license compatibility and required notices.
- Generate a dependency license report and SBOM for releases.
- Keep source and binary notices aligned with the actual dependency versions shipped.

## Model artifacts

OCRia-nano is a multi-component model pipeline, not a single undifferentiated file. The exact license for each published component and quantized artifact must be checked. Modified OpenRAIL terms have been reported; do not assume the model is MIT/Apache or that a free standalone utility automatically satisfies all terms.

Before model acquisition/distribution, record publisher, source URL, exact revision, SHA-256, file size, format/opset, quantization, model card, license text and restrictions. Review use, redistribution, modification, commercial use, attribution and acceptable-use provisions. Keep weights outside the application license and do not bundle/mirror until rights are confirmed.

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
