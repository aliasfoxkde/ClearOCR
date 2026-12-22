# Benchmark Protocol

## Corpus

Use a small redistributable corpus with clean digital text, screenshots, receipts/forms/simple tables, and controlled degradation buckets (blur, skew, low contrast, compression, small text). Record language, font, provenance, and license for every sample. Do not include private documents or unlicensed images.

## Comparisons

1. Deterministic classical path.
2. OCRia-nano 1.5.
3. Classical + selective fallback.
4. Tesseract as an external reference baseline, not as the proposed deterministic path.

## Metrics

- CER and WER.
- Exact line/document accuracy.
- Detector recall and box IoU.
- False fast-path acceptance rate.
- Fallback rate by corpus bucket.
- p50/p95 latency, cold and warm.
- Pages/second and per-region throughput.
- Peak RSS/browser memory.
- Model and cache size.

## Reproducibility

Record commit, OS, CPU, architecture, runtime, model hashes, thread count, compiler profile, and corpus version. Separate preprocessing, segmentation, classical recognition, neural inference, and total latency.

A fast result that silently returns incorrect text is not a successful result. Track false acceptance alongside throughput.
