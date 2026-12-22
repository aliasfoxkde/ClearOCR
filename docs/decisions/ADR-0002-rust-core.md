# ADR-0002: Shared Rust Core and Thin Adapters

- Status: Accepted
- Date: 2026-12-21

## Decision
Recognition behavior and result contracts belong in shared Rust libraries. CLI, local HTTP, MCP and browser adapters translate inputs to core requests and core results to transport outputs.

## Consequences
Keep runtime-specific code behind adapters. Compile to WASM only the practical core subset. Avoid premature crate proliferation; begin with minimal cohesive packages.
