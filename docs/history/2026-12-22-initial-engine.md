# Initial Rust engine baseline

- Added a six-crate Cargo workspace.
- Implemented experimental Otsu thresholding, connected components, 5x7 template matching, and explicit per-glyph rejection.
- Added CLI, loopback HTTP API, and initial MCP stdio tool adapter.
- Added workspace CI and editable SVG identity assets.
- No model weights or third-party fonts are bundled.
- Browser WASM and ONNX inference remain unimplemented.
