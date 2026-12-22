# P10 — PaddleOCR Integration and Browser Pipeline Feasibility

**Status:** Research / prototype plan only. No runtime adoption approved.  
**Research brief:** [PaddleOCR ecosystem review](../knowledge/PADDLEOCR_ECOSYSTEM.md)  
**Hugging Face artifact inventory:** [PP-OCRv6 artifacts](../knowledge/HUGGINGFACE_PP_OCRV6.md)  
**Handoff:** [PaddleOCR implementation handoff](../session/PADDLEOCR-IMPLEMENTATION-HANDOFF.md)

P10 determines whether and how ClearOCR should integrate PP-OCRv6 and improve the browser experience. Do not treat this as a mandate to add the whole PaddleOCR stack. Keep deterministic-first OCR and explicit model acquisition intact.

## PAD-001 — Verify upstream artifacts, versions and license provenance
- Priority: P0 · Complexity: M · Dependencies: MOD-001
- Inspect the pinned PaddleOCR release, official PaddleOCR.js package, [Hugging Face PP-OCRv6 collection](https://huggingface.co/collections/PaddlePaddle/pp-ocrv6) and [team article](https://huggingface.co/blog/PaddlePaddle/pp-ocrv6). Inventory all six ONNX detector/recognizer repos plus corresponding Paddle/safetensors variants. Record immutable repo revisions, file URLs, SHA-256, bytes, formats and exact model-card license for each component.
- Verify language dictionaries, preprocessing configuration and export format per model tier.
- Audit exact licenses for each selected model and transitive runtime dependency.
- Acceptance: reproducible artifact manifest; no assumptions based on sibling model cards or repo-wide license.

## PAD-002 — Build a representative OCR evaluation corpus
- Priority: P0 · Complexity: L · Dependencies: IMG-001, IMG-002
- Define legally usable train/validation/test or evaluation-only corpus with document-level split and hashes.
- Cover printed Latin, mixed fonts, receipts, invoices/tables, screenshots, photographed/rotated pages, blur/low contrast, small text and explicitly supported additional scripts.
- Capture line/word boxes and normalized ground truth; record script/document-level class metadata.
- Acceptance: dataset provenance and scorer documented; synthetic data is clearly separated from real-world evidence.

## PAD-003 — Native CPU PP-OCRv6 proof of concept
- Priority: P1 · Complexity: L · Dependencies: PAD-001, PAD-002, MOD-002, MOD-003
- Start with the published [Small detector ONNX](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx) + [Small recognizer ONNX](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx) pair; then test Tiny and Medium. Use the pre-exported ONNX artifacts rather than making Paddle-to-ONNX conversion the first step. Run them using a Rust-compatible ONNX Runtime path.
- Verify operator/opset compatibility, dynamic shapes, preprocessing, resize/normalization, crop margins, decoding/dictionary, post-processing and polygon coordinate conversion.
- Benchmark Tiny, Small and Medium independently and end-to-end.
- Acceptance: repeatable parity fixtures and native CPU metrics; unsupported model/runtime combinations documented.

## PAD-004 — Browser PaddleOCR.js proof of concept
- Priority: P1 · Complexity: L · Dependencies: PAD-001, PAD-002, WEB-001
- Test official scoped package @paddleocr/paddleocr-js in an isolated prototype before adding it to the production web bundle. Build custom uncompressed ustar archives from the Hugging Face Small ONNX files (inference.onnx + inference.yml) and verify each YAML model_name against the SDK's configured model name; compare with the built-in Small preset.
- Compare PP-OCRv6 Small, Tiny and, only if custom assets are supported, Medium. Validate browsers, WebGPU auto/fallback, WASM, SIMD, worker/OffscreenCanvas and single-thread fallback.
- Measure bundle size, worker size, model download, cold/warm latency, memory and result parity with native path.
- Acceptance: working local/offline prototype or documented hard incompatibilities; no unverified browser claims.

## PAD-005 — Provider-neutral model acquisition and cache
- Priority: P1 · Complexity: L · Dependencies: PAD-001, PAD-004, MOD-005
- Design a manifest for detector and recognizer with immutable Hugging Face commit revisions, pinned files, source, byte size, SHA-256, format, model_name, dictionary/language support and per-repository license evidence. Keep detector and recognizer revisions independent and record the compatible pair.
- Explicitly request acquisition; add progress, cancellation, size limits, atomic persistence, cache/quota errors, mirror/local-file support and model removal.
- If SDK custom assets require ustar TAR with inference.onnx/inference.yml, validate archive shape and model_name before use.
- Acceptance: corrupt, interrupted, mismatched, oversized and unavailable downloads fail safely; no implicit model downloads or hidden network.

## PAD-006 — Result contract, polygon overlay and reproducible settings
- Priority: P1 · Complexity: M · Dependencies: PAD-003, PAD-004, PAD-002
- Extend the shared result model with detector polygons, line text, scores, model/runtime provenance, stage timings and warnings without breaking the existing OCR contract.
- Design result selection synchronized with polygon overlays, raw-versus-filtered views, separate detection/recognition thresholds and JSON replay/export.
- Preserve original image coordinates through preprocessing and transforms.
- Acceptance: adapter parity on common fixtures; overlay geometry is tested; changing view filters never mutates raw OCR output.

## PAD-007 — Browser worker and lifecycle integration
- Priority: P1 · Complexity: M · Dependencies: PAD-004, PAD-005, WEB-001
- Evaluate the SDK's worker path versus a ClearOCR-owned worker. Confirm OffscreenCanvas, worker bundling, wasm asset paths, COOP/COEP requirements and SharedArrayBuffer fallback.
- Keep inference off the UI thread; support cancellation, disposal, progress and cache state where feasible.
- Acceptance: UI responsiveness and memory lifecycle measured on supported browsers; no nested worker/proxy misconfiguration.

## PAD-008 — PP-StructureV3 and document understanding feasibility
- Priority: P2 · Complexity: L · Dependencies: PAD-001, PAD-002
- Inspect actual PP-StructureV3 stages (layout, tables, formulas, charts, OCR, reading order) and the models selected by default; verify model overrides and output schemas.
- Separately evaluate PaddleOCR-VL and PP-DocLayout only for higher-resource/document-analysis use cases.
- Record CPU/GPU requirements, memory, page-level behavior, structured output quality, licenses and whether any path can be local-first/offline.
- Acceptance: a separate ADR/proposal recommending defer, optional local backend or optional self-hosted backend; do not fold this into basic OCR.

## PAD-009 — Dependency, security and license audit
- Priority: P0 · Complexity: M · Dependencies: PAD-001, PAD-004, PAD-005
- Generate an SBOM and license inventory for the exact SDK/runtime and model artifacts tested.
- Validate Apache-2.0 obligations, package license fields, dependency licenses, source notices, model-card terms and data provenance.
- Review remote URLs, CORS, TAR/YAML parsing, ONNX loading, model hashes, browser cache quotas and error/log redaction.
- Acceptance: reviewed license/provenance report and reproducible dependency lock; no redistribution before review.

## PAD-010 — Comparative benchmark and architecture decision
- Priority: P1 · Complexity: M · Dependencies: PAD-002 through PAD-009
- Compare deterministic baseline, existing OCRia-nano only if its artifacts are truly available, PP-OCRv6 tiers and selected native/browser runtimes on the same corpus.
- Report CER/WER, exact-line, detection recall/IoU, false fast-path acceptance, abstention/fallback, cold/warm latency, throughput, peak memory, model bytes and bundle size.
- Record unsupported scripts and failure examples. Separate upstream paper metrics, independent third-party benchmark metrics and ClearOCR measurements.
- Acceptance: decision record states what to adopt, defer or reject, with evidence and explicit target platforms.

## Execution sequence

1. PAD-001 and PAD-009: source/artifact/license verification.
2. PAD-002: corpus and scorer.
3. PAD-003 and PAD-004: isolated native and browser proofs.
4. PAD-005, PAD-006 and PAD-007: only after the browser/native feasibility results justify integration.
5. PAD-008: separate document-understanding research.
6. PAD-010: ADR and roadmap decision.

The Hugging Face collection currently lists six ONNX repositories: tiny/small/medium detector and recognizer pairs. Small is the first test candidate. The collection's model cards contain inconsistent generic language-count text (48/50); resolve support from the exact recognizer dictionary and direct tests before publishing a language matrix.

## Non-negotiable constraints

- Preserve deterministic-first OCR and existing behavior.
- Keep neural inference optional, offline-capable and explicitly acquired.
- Do not commit model binaries or use floating CDN/runtime versions.
- Do not port PaddleOCR's neural architectures into Rust without a concrete, benchmarked need.
- Do not make the web app a second independent OCR implementation.
- Do not claim complete PP-StructureV3/VL support from the text-only PaddleOCR.js SDK.
- Do not call uncalibrated scores probabilities.
- Never silently rewrite uncertain text.
- No sensitive-attribute or identity recognition feature is part of this track.
