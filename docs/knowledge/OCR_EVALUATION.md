# OCR Evaluation Methodology

## Recognition metrics

- **CER:** edit distance at character level divided by reference character count.
- **WER:** edit distance at token/word level divided by reference word count.
- **Exact-line accuracy:** percentage of lines matching exactly.
- **Coverage:** fraction of regions accepted by deterministic path.
- **False fast-path acceptance:** fraction of deterministic-accepted regions that are wrong beyond the declared tolerance.
- **Fallback rate:** fraction of regions routed to model fallback.
- **Abstention rate:** fraction of regions explicitly rejected.

Do not report only aggregate CER/WER. Slice by font, size, script, contrast, skew, blur, noise, compression, background, and layout.

## Segmentation metrics

Evaluate line/word/glyph segmentation separately from text recognition. A recognition model can mask segmentation defects; region-level metrics localize failure.

## Benchmark protocol

- Freeze corpus manifest and hashes.
- Keep train/template, validation and test splits separate.
- Tune thresholds only on validation.
- Record commit, compiler, runtime, model revision, OS, CPU/GPU, thread count and command.
- Warm-up and steady-state runs are separate.
- Report median and tail latency, throughput, peak memory and artifact size.
- Run deterministic-only, model-only baseline, and hybrid path on the same samples.
- Include failure cases, not just best-case samples.

Reference: OCR-D evaluation specification describes ground-truth-based evaluation and the need to factorize layout and recognition errors: https://github.com/OCR-D/spec/blob/master/ocrd_eval.md
