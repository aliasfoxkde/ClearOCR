# Browser integration

The production application shell is in `web/app/` and builds with Vite to `site/app/`:

    npm ci
    npm run dev
    npm run verify

The Vite base path is `/ClearOCR/app/`, matching the GitHub Pages project route. The current shell provides responsive navigation and local-only preview queue UI; OCR, PDF input, PWA installation and history persistence are not connected.

## WebAssembly OCR boundary

The separate WASM binding can be built from the repository root:

    rustup target add wasm32-unknown-unknown
    cargo install wasm-pack
    wasm-pack build crates/clearocr-wasm --target web --out-dir ../../web/pkg

Serve the repository root with a static HTTP server and open web/. Do not open the page from file://; ES modules and WASM require an HTTP origin. Image bytes are read locally and passed to WASM. No upload or model download is performed.

The initial engine is experimental and limited to isolated, high-contrast uppercase Latin letters and digits. It is not a general OCR solution.
