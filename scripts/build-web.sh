#!/usr/bin/env sh
set -eu
rustup target add wasm32-unknown-unknown
if ! command -v wasm-pack >/dev/null 2>&1; then
  echo "wasm-pack is required; install it from https://rustwasm.github.io/wasm-pack/" >&2
  exit 1
fi
wasm-pack build crates/clearocr-wasm --target web --out-dir ../../web/pkg
echo "Serve the repository root over HTTP, then open web/."
