# Project Origin — 2026-12-21

Requirements were consolidated around a fast deterministic/non-neural OCR path, with optional OCRia-nano fallback for uncertain regions. The product is a free standalone utility with browser CSR/WASM, shared Rust core, CLI, optional HTTP API and MCP support.

Initial scope is clean printed Latin text under controlled conditions. Model quantization and platform support remain research and validation tasks, not guarantees.
