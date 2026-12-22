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
