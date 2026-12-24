# ClearOCR v1 capability matrix

**Status:** Frozen v1 scope and capability contract (APP-001).
**Authority:** [Product specification](APP_PRODUCT_SPEC.md), [Release criteria](RELEASE_CRITERIA.md), [P11 task specification](../tasks/P11-ocr-application.md).

Every capability below is labelled with its evidence status. A claim is only
made when it maps to implementation evidence or an explicit planned label.
Plans are not implementation evidence.

## Evidence labels

| Label | Meaning |
|---|---|
| **Available** | Implemented, tested, and safe to use within the stated scope. |
| **Experimental** | Implemented and runnable, but not validated against a representative corpus; scope is constrained and uncertainty is surfaced. |
| **Planned** | Designed and specified; not implemented. No user-facing claim until implemented and tested. |
| **Unsupported** | Explicitly out of scope for v1. Not advertised. |

Scores are template similarity, not calibrated probabilities, unless a
calibration step is implemented and measured. An acceptance flag is not a
guarantee of correctness.

## Inputs

| Input | v1 status | Evidence / scope |
|---|---|---|
| PNG | Available | Decoded and bounded by dimension/pixel limits; regression-tested. |
| JPEG | Available | Decoded and bounded; regression-tested. |
| BMP | Available | Decoded and bounded; regression-tested. |
| TIFF | Available | Decoded and bounded; multi-frame behavior not yet defined. |
| WebP | Available | Decoded and bounded; regression-tested. |
| PDF | Planned | Full-application milestone; multi-page rendering/text-layer policy undecided. |
| HEIC/HEIF | Unsupported | Platform decoder/licensing review required. |
| SVG | Unsupported | Excluded initially; sanitized rasterization only if revisited. |

Resource safeguards (byte, dimension, pixel, decompression-bomb) are
implemented and tested; they are a starting point, not a final resource
policy. Desktop and mobile-class memory measurement is pending.

## Recognition engines

| Engine | v1 status | Evidence / scope |
|---|---|---|
| Deterministic classical OCR (Otsu + connected components + 5×7 templates) | Experimental | Clean, high-contrast uppercase Latin letters and digits only. Abstains on uncertain glyphs. Not general OCR. No corpus-validated accuracy claim. |
| Neural OCR (PP-OCRv6 Small) | Planned | Evaluation candidate only. Not integrated or approved for release. Requires revision/dictionary/runtime/licence review and real-world corpus validation. |
| OCRia-nano and licensed derivatives | Unsupported | Excluded without separate written licensing; its model licence restricts competing OCR/document-parsing service use. |

## Scripts and languages

| Capability | v1 status | Evidence / scope |
|---|---|---|
| Uppercase Latin (A–Z) | Experimental | Fixed 5×7 template set. |
| Digits (0–9) | Experimental | Fixed 5×7 template set. |
| Lowercase Latin | Unsupported | No template distinction; not claimed. |
| Broad punctuation | Unsupported | Not handled reliably. |
| Handwriting / cursive | Unsupported | Out of scope. |
| Multilingual / non-Latin | Unsupported | Out of scope. |
| Tables / layout understanding | Unsupported | Out of scope. |

## Output and review

| Capability | v1 status | Evidence / scope |
|---|---|---|
| Text output with per-glyph diagnostics | Available | CLI/HTTP/MCP/WASM return text, threshold, acceptance flag, and per-glyph boxes/scores. |
| Explicit uncertainty / abstention | Available | Uncertain glyphs are rejected or flagged; replacement characters emitted. |
| Editable text / region overlay | Planned | P11 review workflow (APP-010). |
| Copy all / selection, TXT / Markdown / JSON export | Planned | P11 export workflow (APP-011). |
| Searchable PDF / CSV / DOCX export | Planned | Separately gated; not advertised until implemented. |

## Platforms and adapters

| Adapter / platform | v1 status | Evidence / scope |
|---|---|---|
| CLI | Available | JSON output and exit codes; integration-tested. |
| Local HTTP API (loopback) | Available | `/health`, `/v1/ocr`, OpenAPI/Swagger UI; contract-tested. |
| MCP stdio adapter | Available | Handshake, tool call, malformed-protocol and oversized-frame tests. |
| WASM binding | Available | Pure core exercised by native tests; browser worker integration planned. |
| Web/PWA application | Planned | `/app/` is a front-end shell preview only; OCR not connected. |
| Windows x64 | Available | CI-validated. |
| Linux x64 | Available | CI-validated. |
| macOS | Unsupported | Deferred by standing decision; removed from CI matrix. |
| Mobile (iOS/Android) | Planned | Touch-first review and PWA validation pending (APP-015). |
| Desktop host (Tauri) | Planned | Decision/prototype pending (APP-016). |

## Privacy and data location

| Capability | v1 status | Evidence / scope |
|---|---|---|
| Local processing by default | Available | No account, cloud OCR, telemetry, or hidden uploads in the core path. |
| No document network egress | Available | Network access is explicit and outside core OCR execution. |
| Session-memory-only default | Available | History is opt-in; deletion removes derived objects. |
| Opt-in local history | Planned | P11 local data controls (APP-012). |
| Model manager / cache | Planned | P11 model lifecycle (APP-014); no hidden download. |

## Non-goals for v1

- General-purpose or arbitrary-font OCR.
- Handwriting, cursive, lowercase distinctions, or multilingual text.
- Table structure, layout regions, or semantic document extraction.
- Cloud OCR, accounts, telemetry, or silent model downloads.
- Calibrated probability claims without a measured calibration step.
- macOS support.

## v1 vs post-v1

**v1 (MVP):** bounded image ingestion, experimental deterministic OCR with
explicit uncertainty, CLI/HTTP/MCP/WASM adapters on Windows/Linux, local
processing, and honest capability disclosure.

**Post-v1:** production neural engine (after corpus/licence/runtime gates),
full review/edit workflow, export formats, PWA offline/worker support, mobile
validation, desktop packaging, image understanding (P9), and broader
languages/scripts after data/runtime/licence evaluation.

## Audit note

Public copy (README, `site/`, `wiki/`) was audited against this matrix on
2026-12-23. All user-facing claims are labelled experimental or planned where
appropriate; no ungrounded accuracy, speed, language, or release-readiness
claim was found. The recognizer is consistently described as an experimental
5×7 template baseline for clean uppercase Latin/digits, not general OCR.