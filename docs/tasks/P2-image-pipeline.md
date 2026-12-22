# P2 — Image Ingestion and Preprocessing

## IMG-001 — Input contract and limits
- Priority: P1 · Complexity: S · Dependencies: WS-001
- Files: `docs/knowledge/IMAGE_INPUTS.md`, core config
- Define formats, color spaces, bit depths, max dimensions/pixels, max encoded bytes, orientation behavior, alpha handling and error semantics.
- Acceptance: documented limits are enforced before expensive allocation.

## IMG-002 — Safe decoding
- Priority: P0 · Complexity: M · Dependencies: IMG-001
- Files: `crates/clearocr-image/src/decode.rs`, tests
- Decode only selected formats; reject truncated/invalid input safely; guard decompression bombs; normalize orientation; preserve source metadata needed for diagnostics.
- Tests: corrupt headers, extreme dimensions, huge pixel counts, unusual color profiles, alpha, animated/multipage input.
- Acceptance: no panic, unbounded allocation or silent truncation.

## IMG-003 — Canonical raster representation
- Priority: P1 · Complexity: M · Dependencies: IMG-002
- Files: image crate types and conversion tests
- Define row stride, pixel layout, channel order, ownership and color conversion. Make copies explicit.
- Acceptance: deterministic pixel output for fixed fixtures.

## IMG-004 — Preprocessing baseline
- Priority: P1 · Complexity: L · Dependencies: IMG-003
- Files: grayscale, threshold, denoise, deskew modules and benchmarks
- Implement baseline grayscale and thresholding; evaluate adaptive thresholding, morphology and deskew as separate toggles; retain original and transformed coordinate mapping.
- Acceptance: per-transform ablation on corpus; transformations improve or preserve recognition without hidden destructive defaults.
