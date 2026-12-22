# ADR-0003: Optional and Separately Licensed Model Artifacts

- Status: Accepted
- Date: 2026-12-21

## Decision
Neural weights are optional, explicitly acquired, checksum-verified, and tracked separately from MIT application code. A model manifest records provenance, version, hash, format, quantization and license.

## Consequences
Model-free deterministic mode remains usable. Model terms do not become MIT merely because the loader is MIT-licensed. Redistribution is blocked until exact terms are reviewed.
