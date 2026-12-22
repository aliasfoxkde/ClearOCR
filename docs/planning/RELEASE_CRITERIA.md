# MVP and Release Criteria

## MVP acceptance

- Clean printed Latin test domain is explicit and represented in a licensed golden corpus.
- Deterministic OCR returns text plus structured diagnostics and can abstain.
- CER/WER, false fast-path acceptance, fallback rate, latency, memory and throughput are measured.
- Optional model path can be disabled completely.
- CLI works from a clean install.
- Browser flow executes locally and documents browser/runtime requirements.
- No hidden network requests, telemetry, or model downloads.
- Malformed/oversized images fail within documented resource limits.
- MIT application license and complete third-party/model notices ship with artifacts.
- README, install instructions, support matrix and known limitations match tested behavior.

## Release blockers

P0 security issue; unreviewed model/dataset license; data exfiltration; silent fallback to cloud; reproducible data corruption; false claims in user-facing accuracy/performance; crash or unbounded memory on malformed input; release artifacts not traceable to source.

## Post-MVP

Additional scripts/languages, arbitrary font generalization, handwriting, PDF multipage support, table/layout extraction, native mobile wrappers, GPU execution providers, advanced model quantization. These require separate evidence and scope decisions.
