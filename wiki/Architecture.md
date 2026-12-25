# Architecture

## Crate boundaries
- `clearocr-classical`: experimental segmentation and deterministic template recognition.
- `clearocr-core`: domain contracts, decoding, and input validation.
- `clearocr-app`: shared OCR service and pure job lifecycle reducer.
- `clearocr-model`: PP-OCRv6 Small native ONNX inference prototype, model manifest and checksum verification; not integrated into `clearocr-app` and not production-validated.
- `clearocr-cli`, `clearocr-server`, `clearocr-mcp`, `clearocr-wasm`: thin adapters over the shared application service.

## Data flow
```text
Raster bytes -> Adapter -> clearocr-app -> clearocr-core
                       -> selected OCR engine -> OcrDocument
Browser: queue -> self-hosted WASM worker (clearocr-wasm) -> same shared service -> review overlay -> export
PDF source -> PDF.js (browser) or PDFium (native) -> normalized page -> same OCR service
```

## Reducer
The reducer stores only small job metadata: queued, decoding, recognizing, completed, failed, and cancelled. Transitions are pure and invalid transitions are explicit errors. Image buffers, tensors, model sessions, and I/O handles do not belong in reducer state. A general async effect runner is deferred until real asynchronous stages require it.

## PDF direction
An experimental browser inspection slice uses self-hosted PDF.js to open bounded local PDFs, render a selected page and extract embedded text separately from OCR. PDF pages are not connected to the shared OCR service. Native Windows/Linux PDFium, exact source-box metadata, page-to-service mapping and full acceptance tests remain open. Keep PDF parser objects outside core domain types, preserve reversible raster-pixel-to-PDF-point geometry, process pages incrementally, and keep the original PDF immutable. See [PDF support architecture](https://github.com/aliasfoxkde/ClearOCR/blob/main/docs/planning/PDF_SUPPORT_ARCHITECTURE.md).

## Planned pipeline
Decode and validate; assess image quality; preprocess; segment lines/words/glyphs; run deterministic recognition; abstain on uncertain regions; optionally route difficult regions to a separately licensed ONNX model; assemble output with geometry and provenance. This full pipeline is not implemented yet.


## OCR routing direction

The planned shared pipeline is embedded PDF text (separately attributed) → bounded diagnostics → deterministic fast path → confidence gate → selected pure-Rust LSTM fallback → optional PP-OCRv6 provider → review/abstention. No general engine is yet approved for production. The current classical templates remain an experimental narrow recognizer. See the [OCR pipeline and routing plan](https://github.com/aliasfoxkde/ClearOCR/blob/main/docs/planning/OCR_PIPELINE_AND_ROUTING.md) and [engine research](https://github.com/aliasfoxkde/ClearOCR/blob/main/docs/knowledge/OCR_ENGINE_CANDIDATES.md).

Confidence values preserve raw score semantics; calibrated probabilities require held-out data. Routing should happen per region when geometry is reliable, and the shared Rust application service owns the policy.
