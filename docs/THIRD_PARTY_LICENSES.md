# Third-Party Notices and License Register

The MIT license in [LICENSE](../LICENSE) applies to ClearOCR-authored project code unless a file or component states otherwise. It does **not** relicense third-party dependencies, model weights, datasets, fonts, sample documents, or copied reference material.

## Rules

1. Record each third-party component before integration or distribution.
2. Capture canonical source URL, exact version/revision, copyright holder, license identifier and license text URL.
3. Review attribution, notice, source-disclosure, redistribution, patent, acceptable-use, and model-output clauses.
4. Keep model weights and large datasets separate from application source unless redistribution rights are explicit.
5. Preserve upstream notices in binary distributions and generate a dependency inventory/SBOM for releases.
6. A package's code license does not automatically cover its pretrained weights or training data.
7. Do not describe a license as MIT/Apache/permissive unless the exact artifact's license supports that claim.

## Initial register

| Component | Intended role | License/status | Required action |
|---|---|---|---|
| ClearOCR source | Application code | MIT | Include LICENSE and preserve notices |
| Rust crates | Build/runtime dependencies | Per-crate licenses | Generate and review cargo-deny inventory |
| ONNX Runtime / ONNX Runtime Web | Optional neural inference runtime | Upstream component-specific license | Verify selected package/version and notices |
| Mozilla PDF.js 6.5.438 | Browser PDF parsing/rendering and embedded-text extraction | Apache-2.0 | Exact package pinned and self-hosted with display/worker/support assets; generated output includes package and asset notices |
| pdfium-render 0.9.8 | Rust PDFium bindings for native adapters | MIT OR Apache-2.0 | Exact crate version and API binding `pdfium_8179` pinned; include applicable license and dependency notices |
| PDFium shared library | Native PDF page rendering and text extraction | PDFium BSD-3-Clause plus 17 bundled permissive component licenses | Pinned build 8179 (`bblanchon/pdfium-binaries`, tag `chromium/8179`); Linux x64, Windows x64 and Linux arm64 archives SHA-256-verified; full 18-component notice inventory closed 2027-01-02 in `THIRD_PARTY_AND_MODEL_LICENSES.md`; no copyleft components; security review complete 2027-01-02 (all disclosed PDFium CVEs fixed); not bundled in release assets until runtime packaging and a native-PDF claim |
| PDFium binary distributor | Source of prebuilt native library archives | Distributor repository terms are separate from PDFium and bundled dependencies | Source URL and archive hashes recorded; bundled-component notices audited and inventoried 2027-01-02 (18 files, all permissive) |
| OCRia-nano model family | Optional OCR fallback | Modified OpenRAIL terms reported; exact component terms must be reviewed | Keep weights separate; obtain legal review for redistribution and use constraints |
| Tesseract | External baseline/comparison only initially | Apache-2.0 upstream project; traineddata has its own provenance/terms | Record exact version and language data separately |
| OCR datasets | Golden corpus and benchmark | Dataset-specific | Use only documented redistribution/use rights; prefer synthetic generated fixtures where suitable |
| Fonts | Synthetic glyph generation | Font-specific | Record font license and embedding/redistribution rights |
| Contributor Covenant | Conduct policy source | CC BY 4.0 / upstream terms | Retain attribution and source link |

## PDF component gate

Before shipping PDF support, record the exact PDF.js package version and PDFium binary build for each target, source revisions, package/archive hashes, licenses, third-party notices, runtime requirements and update/security owner. A Rust wrapper license does not cover the PDFium shared library or every dependency in a prebuilt binary. PDF.js worker, character maps, fonts and other support assets must be inventoried as shipped assets.

## Model-specific gate

Before shipping any model weights, create a model manifest containing:

- Model name and component (detector, recognizer, layout, script router, etc.).
- Publisher and canonical source/revision.
- SHA-256 checksum and file size.
- Model format and opset.
- Quantization type and calibration provenance.
- Exact license file and a short plain-language summary reviewed against the full text.
- Whether weights may be downloaded, cached, redistributed, modified, or used commercially.
- Known restrictions and any separate model card / acceptable-use requirements.

The OCRia-nano license is not assumed to be equivalent to MIT or Apache-2.0. Do not bundle or mirror its weights until every component's terms are verified. See [model licensing notes](THIRD_PARTY_AND_MODEL_LICENSES.md).

## Release checklist

Release-time verification list; re-verify every item for each release. Status verified against the v0.7.0 release (2026-12-31) and the supply-chain CI gate (2027-01-02).

- [x] Dependency license report generated from the release lockfiles. — `cargo deny check licenses` validates the resolved lockfile graph against the allow-list in `deny.toml` (enforced by the supply-chain CI job); CycloneDX SBOMs are generated from the lockfiles at release time.
- [x] All notices included in source and binary distributions as required. — LICENSE ships in every package (tarball, `.deb`, WASM, Windows ZIP, web preview ZIP) and as a top-level release asset; the source tree carries this register and `THIRD_PARTY_AND_MODEL_LICENSES.md`.
- [x] Model manifest and hashes verified. — `clearocr-model` records a SHA-256 checksum per artifact and verifies bytes on acquisition (`Manifest::verify_checksum`); PP-OCRv6 artifacts are pinned by repository revision and checksum.
- [x] Dataset and font provenance recorded. — The corpus manifest records fixture provenance and the open-licensed font families used for synthetic renders; the model artifact manifest records repository revision and license tag.
- [x] No unknown-license or prohibited artifact is bundled. — `cargo deny check licenses bans sources advisories` runs on every push and pull request; copyleft and unknown licenses are excluded by the allow-list and known vulnerabilities are denied with no standing exceptions.
- [x] SBOM archived with release artifacts. — The v0.7.0 release assets include per-target CLI/MCP CycloneDX SBOMs, the WASM SBOM and the web SBOM.
