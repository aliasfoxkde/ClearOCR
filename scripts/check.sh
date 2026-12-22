#!/usr/bin/env sh
set -eu
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc --workspace --no-deps
rustup target add wasm32-unknown-unknown
cargo check -p clearocr-wasm --target wasm32-unknown-unknown
