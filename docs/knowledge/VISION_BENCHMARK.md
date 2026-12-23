# Image-Understanding Benchmark Protocol and Baseline

**Status:** Harness implemented; semantic accuracy baseline pending a licensed corpus.
**Date measured:** 2026-12-22
**Scope:** VIS-004 (P9 image understanding).

This note defines the reproducible benchmark format for image understanding and
records the deterministic-only baseline that exists today. It is explicit about
what is measured and what is not.

## 1. What is measured now vs. later

| Measurement | Status | Source |
|---|---|---|
| Deterministic metadata + diagnostics latency/throughput | **Measured** (synthetic) | `benches/diagnostics.rs` |
| Multi-label precision/recall/F1, macro/micro-F1, confusion | **Harness implemented**, no corpus | `vision::metrics` |
| Threshold/abstention behavior | Harness implemented | `vision::metrics` |
| Cold/warm latency, memory, artifact size | Pending model + corpus | — |
| Semantic accuracy (receipt/invoice/form) | **Not measured** — no licensed corpus | gated on VIS-003/VIS-005 |

Synthetic images test the **contract and performance** of the deterministic path.
They never establish semantic accuracy. Do not report semantic accuracy from them.

## 2. Benchmark protocol

Follow [OCR_EVALUATION.md](OCR_EVALUATION.md) for corpus discipline. For image
understanding specifically:

- Freeze the corpus manifest and hashes (`corpus-manifest.schema.json`).
- Keep train/validation/test splits separate; tune thresholds only on validation.
- Report per-class precision/recall/F1, macro-F1, micro-F1, and the confusion
  matrix. Use `clearocr_core::vision::evaluate_metrics`.
- Report abstention rate (fraction of samples with an empty prediction set).
- Record: commit, compiler, runtime, OS, CPU, thread count, corpus revision,
  command, and repetition count.
- Separate cold (first-call) from warm (steady-state) latency.
- Report median and tail latency, throughput, peak memory, and artifact size.
- Run deterministic-only, model-only, and hybrid paths on the same samples.

## 3. Deterministic baseline (measured)

Environment (recorded for reproducibility):

- OS: Linux 6.12.107+deb13-amd64
- CPU: AMD Ryzen 7 5700U with Radeon Graphics (16 cores)
- rustc: 1.100.1 (20ddd0171 2026-11-25)
- Commit: `a70502a` (planning baseline; diagnostics path unchanged)
- Command: `cargo bench -p clearocr-core --bench diagnostics`
- Iterations per size: 200 (after 10 warm-up calls)

Synthetic pseudo-random luma rasters, `compute_diagnostics` + `extract_metadata`:

| Size | Total (200 calls) | Throughput |
|---|---|---|
| 64×64 | 96.1 ms | ~2081 calls/s |
| 256×256 | 522.3 ms | ~383 calls/s |
| 512×512 | 1.094 s | ~183 calls/s |

These are single-threaded, debug-machine numbers on synthetic input. They are a
baseline for regression tracking, **not** a product latency claim. Re-measure on
the target hardware and a licensed corpus before publishing any latency figure.

## 4. Reproducing

```sh
cargo bench -p clearocr-core --bench diagnostics
```

Record the environment block above alongside any new run. Do not publish speed
claims from synthetic unit tests (see `benches/README.md`).

## 5. Classifier benchmark harness

`clearocr_core::vision::metrics` provides the multi-label evaluation primitives:

- `Sample { true_labels, predicted_labels }`
- `evaluate_metrics(&[Sample]) -> Metrics`
- `Metrics { per_class, macro_f1, micro_f1, abstentions, total }`
- `ClassCounts { true_positive, false_positive, false_negative }` with
  `precision()`, `recall()`, `f1()`.

These are pure and deterministic. They are exercised by unit tests in
`vision/metrics.rs`. Wiring them to a real corpus is blocked on VIS-003 corpus
acquisition and VIS-005 candidate selection.