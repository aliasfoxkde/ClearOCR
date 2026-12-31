# Architecture

## Crate boundaries
- `clearocr-classical`: experimental segmentation and deterministic template recognition.
- `clearocr-core`: domain contracts, decoding, input validation, and the ClearOCR document IR (Text/Heading/List/Table/Figure/Equation/Code/Header/Footer) with source-linked structured extraction.
- `clearocr-app`: shared OCR service, provider registry, selective region router, pure job lifecycle reducer, workflow profile execution, and folder watch/batch scan (SHA-256 dedupe, bounded queue, atomic output, quarantine).
- `clearocr-model`: optional PP-OCRv6 Small ONNX inference and explicit checksum-verified model acquisition; integrated behind the `inference` feature, with real-world quality gates still open.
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
The browser uses self-hosted PDF.js for bounded local page rendering, separately attributed embedded-text extraction, selected-page OCR and reviewed searchable-PDF export. Native PDFium runtime packaging and clean-platform acceptance remain open. Keep PDF parser objects outside core domain types, preserve reversible raster-pixel-to-PDF-point geometry, process pages incrementally, and keep the original PDF immutable. See [PDF support architecture](https://github.com/aliasfoxkde/ClearOCR/blob/main/docs/planning/PDF_SUPPORT_ARCHITECTURE.md).

## Current pipeline and limits
Bounded raster intake feeds the shared WASM or native Rust application service. The experimental deterministic path includes diagnostics, preprocessing, segmentation and explicit abstention. Optional PP-OCRv6 inference requires explicitly acquired local model files. The router records region-level attempts and reasons, but calibration and held-out quality evaluation remain open. The Web product is static and client-side; document contents are not uploaded.


## OCR routing direction

The planned shared pipeline is embedded PDF text (separately attributed) → bounded diagnostics → deterministic fast path → confidence gate → selected pure-Rust LSTM fallback → optional PP-OCRv6 provider → review/abstention. No general engine is yet approved for production. The current classical templates remain an experimental narrow recognizer. See the [OCR pipeline and routing plan](https://github.com/aliasfoxkde/ClearOCR/blob/main/docs/planning/OCR_PIPELINE_AND_ROUTING.md) and [engine research](https://github.com/aliasfoxkde/ClearOCR/blob/main/docs/knowledge/OCR_ENGINE_CANDIDATES.md).

Confidence values preserve raw score semantics; calibrated probabilities require held-out data. Routing should happen per region when geometry is reliable, and the shared Rust application service owns the policy.
