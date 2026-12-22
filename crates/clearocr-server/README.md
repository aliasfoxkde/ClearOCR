# clearocr-server

Run `cargo run -p clearocr-server`. Binds to loopback at `127.0.0.1:8787` by default. Set `CLEAROCR_LISTEN` to override. POST JSON to `/v1/ocr` with an `image_base64` field. Do not expose this unauthenticated development endpoint to an untrusted network.
