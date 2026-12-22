# Browser app

The browser UI runs the shared Rust OCR core through WebAssembly. From the repository root:

    rustup target add wasm32-unknown-unknown
    cargo install wasm-pack
    wasm-pack build crates/clearocr-wasm --target web --out-dir ../../web/pkg

Serve the repository root with a static HTTP server and open web/. Do not open the page from file://; ES modules and WASM require an HTTP origin. Image bytes are read locally and passed to WASM. No upload or model download is performed.

The initial engine is experimental and limited to isolated, high-contrast uppercase Latin letters and digits. It is not a general OCR solution.
