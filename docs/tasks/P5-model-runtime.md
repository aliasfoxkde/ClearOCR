# P5 — Optional ONNX Model Runtime

## MOD-001 — Model and license inventory
- Priority: P0 · Complexity: M · Dependencies: FND-002
- Inventory detector, script router, recognizers, layout/table heads; record exact artifact URLs, revisions, checksums, formats, opsets, license and model card.
- Acceptance: each weight artifact has an independently reviewed license/provenance record.

## MOD-002 — Runtime compatibility matrix
- Priority: P1 · Complexity: L · Dependencies: MOD-001
- Run ONNX checker and target runtimes; inventory unsupported operators, dynamic shapes, external data and preprocessing/postprocessing requirements.
- Acceptance: per-component native/WASM compatibility matrix with tested versions.

## MOD-003 — Narrow runtime adapter
- Priority: P1 · Complexity: L · Dependencies: MOD-002
- Keep runtime behind a trait/interface; explicit model path; checksum verification; no network in core; component lifecycle and error mapping.
- Acceptance: fake runtime tests and missing/corrupt model tests pass.

## MOD-004 — Quantization evaluation
- Priority: P1 · Complexity: M · Dependencies: MOD-003
- Benchmark publisher INT8/UINT8 first; then eligible component-wise INT8; INT4 only where operators and runtime support are confirmed. Evaluate accuracy, latency, peak RAM, model size and browser load.
- Acceptance: quality/latency Pareto report; no quantized artifact accepted on size alone.

## MOD-005 — Model acquisition and cache
- Priority: P1 · Complexity: M · Dependencies: MOD-001, MOD-003
- Explicit user-initiated download; pinned revision; checksum; atomic write; disk quota; clear/remove model; license display.
- Acceptance: no auto-download; interrupted/corrupt download safely recoverable.
