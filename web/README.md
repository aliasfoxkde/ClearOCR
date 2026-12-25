# Browser integration

The production application is in `web/app/` and builds with Vite to `site/app/`. The verification command builds the WASM package, lints and typechecks the app, checks static asset paths, then runs Chromium scenarios:

    npm ci
    npm run dev
    npm run verify

The Vite base path is `/ClearOCR/app/`, matching the GitHub Pages project route. The app provides a bounded local raster queue and an experimental deterministic OCR path in a WASM worker. PDF inspection is separate from OCR. A versioned service worker precaches only the static app shell and local assets for offline reload after the first online visit. Mobile installation/update acceptance and OCR job/result history are not complete.

## WebAssembly OCR boundary

The separate WASM binding can be built from the repository root:

    rustup target add wasm32-unknown-unknown
    cargo install wasm-pack --version 0.14.0 --locked
    wasm-pack build crates/clearocr-wasm --target web --out-dir ../../web/pkg

Serve the repository root with a static HTTP server and open web/. Do not open the page from file://; ES modules and WASM require an HTTP origin. Image bytes are read locally and passed to WASM. No upload or model download is performed.

The initial engine is experimental and limited to clean, high-contrast uppercase Latin letters and digits. It is not a general OCR solution. OCR stays in the active browser tab, uses transferable buffers and can be cancelled. The app does not persist OCR output or send document data over the network.
