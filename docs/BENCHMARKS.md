# Benchmark Protocol

## Purpose

Measure OCR quality and system cost together. A fast incorrect recognizer is not an optimization.

## Corpus controls

Use redistributable or synthetic images with a manifest containing hashes, source/provenance, license, ground truth, split and image/domain labels. Keep training/template, validation and test sets separate. Never tune thresholds on the test set.

## Required measurements

- CER, WER and exact-line accuracy.
- Segmentation quality, reported separately from recognition.
- False fast-path acceptance, deterministic coverage and abstention rate.
- Model fallback rate and fallback completion/error rate.
- Median and tail latency, throughput, peak resident memory, model load time and artifact size.

## Comparisons

Run deterministic-only, model-only baseline, and hybrid mode on the same corpus. Include model disabled and missing/corrupt model cases. Report component timings and end-to-end timings. Measure preprocessing and decoding separately.

## Reproducibility

Record exact commit, OS, CPU/GPU, compiler/toolchain, runtime and version, build profile, thread count, model revision/hash, corpus manifest hash, command, warm-up policy, repetitions and raw output. Do not publish unqualified performance claims.

See [OCR evaluation methodology](knowledge/OCR_EVALUATION.md) for metric definitions and error analysis.

## CLI invocation latency — 2026-12-31

**Commit:** `f3a31a4cd2f96ee93859fd738d9f1bec5b2e9650`
**Environment:** Linux 6.12.107+deb13-amd64, 16 cores, rustc 1.100.1, release profile
**Command:** `target/release/clearocr <fixture> [--json]` and `cat <fixture> | target/release/clearocr -`, 5–10 samples per mode, wall-clock ms via `date +%s%N`
**Fixtures:** `fixtures/parity/input.png` (118 B, 24×16) and a synthetic 800×600 glyph-grid image (3 KB)

| Mode | Fixture | Median (ms) | Range (ms) |
|------|---------|-------------|------------|
| plain text | parity 24×16 | 151 | 143–169 |
| `--json` | parity 24×16 | 147 | 138–220 |
| stdin (`-`) | parity 24×16 | 163 | 145–218 |
| `--help` | — | 144 | 128–170 |
| `model status` | — | 149 | 134–245 |
| plain text | 800×600 glyph grid | 180 | 156–261 |
| `--json` | 800×600 glyph grid | 170 | 155–203 |

Interpretation: per-invocation overhead is dominated by process start and
image decode; recognition adds tens of milliseconds at this scale. The
classical template baseline is fast enough that CLI batching over many small
images is not I/O-bound. These numbers are process-level wall clock, not
in-process service latency.
