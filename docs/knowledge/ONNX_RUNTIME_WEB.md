# ONNX Runtime Web Notes

Status: research snapshot; verify versions and browser support before implementation/release.

ONNX Runtime Web supports browser inference using WebAssembly on CPU and optional execution providers including WebGPU, WebNN and WebGL. Provider support is not uniform across browsers; WASM is the broadest baseline. WebGPU is not universal, and WebGL is in maintenance mode per upstream docs.

## ClearOCR implications

- Start with WASM CPU as the compatibility baseline.
- Keep GPU providers optional and feature-detected.
- Test exact model operators, dynamic shapes, external data and memory use in each target browser.
- Run inference in a worker; never block the UI thread.
- Pin package/runtime versions and serve matching WASM assets.
- Avoid assuming native ONNX and ONNX Runtime Web have identical operator coverage/performance.
- Do not migrate to LiteRT or a custom runtime without a benchmarked benefit and output parity.

References:
- https://onnxruntime.ai/docs/tutorials/web/
- https://onnxruntime.ai/docs/get-started/with-javascript/web.html
- https://onnxruntime.ai/docs/tutorials/web/env-flags-and-session-options.html
- https://onnxruntime.ai/docs/tutorials/web/performance-diagnosis.html
