# Third-Party Notices and License Register

The MIT license in [LICENSE](LICENSE) applies to ClearOCR-authored project code unless a file or component states otherwise. It does **not** relicense third-party dependencies, model weights, datasets, fonts, sample documents, or copied reference material.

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
| OCRia-nano model family | Optional OCR fallback | Modified OpenRAIL terms reported; exact component terms must be reviewed | Keep weights separate; obtain legal review for redistribution and use constraints |
| Tesseract | External baseline/comparison only initially | Apache-2.0 upstream project; traineddata has its own provenance/terms | Record exact version and language data separately |
| OCR datasets | Golden corpus and benchmark | Dataset-specific | Use only documented redistribution/use rights; prefer synthetic generated fixtures where suitable |
| Fonts | Synthetic glyph generation | Font-specific | Record font license and embedding/redistribution rights |
| Contributor Covenant | Conduct policy source | CC BY 4.0 / upstream terms | Retain attribution and source link |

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

The OCRia-nano license is not assumed to be equivalent to MIT or Apache-2.0. Do not bundle or mirror its weights until every component's terms are verified. See [model licensing notes](docs/THIRD_PARTY_AND_MODEL_LICENSES.md).

## Release checklist

- [ ] Dependency license report generated from the release lockfiles.
- [ ] All notices included in source and binary distributions as required.
- [ ] Model manifest and hashes verified.
- [ ] Dataset and font provenance recorded.
- [ ] No unknown-license or prohibited artifact is bundled.
- [ ] SBOM archived with release artifacts.
