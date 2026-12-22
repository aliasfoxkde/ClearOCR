# Architecture

## Crate boundaries
- `clearocr-classical`: experimental segmentation and deterministic template recognition.
- `clearocr-core`: domain contracts, decoding, and input validation.
- `clearocr-app`: shared OCR service and pure job lifecycle reducer.
- `clearocr-model`: optional model capability boundary; ONNX execution is not implemented.
- `clearocr-cli`, `clearocr-server`, `clearocr-mcp`, `clearocr-wasm`: thin adapters over the shared application service.

## Data flow
```text
Image bytes -> Adapter -> clearocr-app -> clearocr-core
           -> clearocr-classical -> structured result
```

## Reducer
The reducer stores only small job metadata: queued, decoding, recognizing, completed, failed, and cancelled. Transitions are pure and invalid transitions are explicit errors. Image buffers, tensors, model sessions, and I/O handles do not belong in reducer state. A general async effect runner is deferred until real asynchronous stages require it.

## Planned pipeline
Decode and validate; assess image quality; preprocess; segment lines/words/glyphs; run deterministic recognition; abstain on uncertain regions; optionally route difficult regions to a separately licensed ONNX model; assemble output with geometry and provenance. This full pipeline is not implemented yet.
