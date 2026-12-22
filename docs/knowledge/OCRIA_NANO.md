# OCRia-nano Technical Notes

This is a working research note, not a license opinion or verified implementation contract. Re-check the publisher's current model card, source and license before integration.

OCRia-nano is understood as a multi-component ONNX OCR pipeline rather than a single monolithic model. Components may include text detection, script routing, language/script recognizers, layout and table heads. Component inventory, exact filenames, revisions, preprocessing and output schemas must be established from upstream artifacts.

## Integration constraints

- Use a narrow adapter; keep model inference out of the deterministic core.
- Model weights are optional and separately acquired.
- Verify SHA-256 and model revision before loading.
- Test each component's ONNX opset/operators on native and WASM runtimes.
- Test publisher-provided quantized variants before custom quantization.
- Measure each component independently and as a full pipeline.
- Preserve model license terms; modified OpenRAIL terms have been reported, so do not assume MIT/Apache compatibility or redistribute before review.

## Quantization order

1. Baseline publisher artifacts.
2. Publisher-provided INT8/UINT8 variants.
3. Component-wise INT8 where supported.
4. INT4 only after operator/runtime compatibility and accuracy evaluation.
5. Mixed precision only where measurements justify it.

Compare accuracy, CER/WER, detection recall, fallback completion, latency, peak memory, download size and load time. Smaller weights alone do not constitute a successful optimization.
