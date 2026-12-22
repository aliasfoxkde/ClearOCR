# Model Quantization

## Model inventory

OCRia-nano 1.5 is a pipeline, not one monolithic model. Its components include a text detector, script router, Latin/world/RTL/CJK recognizers, LayoutNet, and table-grid head.

The published Latin recognizer is already INT8. LiteParse also documents UINT8 alternatives for x86 CPUs without VNNI, because the INT8 variant can have accuracy issues on some CPU paths. Treat these as separate measured baselines.

## Experiment order

1. Inventory component operators, tensor types, and existing quantization.
2. Pin original artifacts and SHA-256 hashes.
3. Capture reference outputs and per-component quality.
4. Test supplied INT8/UINT8 variants first.
5. Quantize remaining eligible components independently to INT8.
6. Test per-channel/per-tensor schemes and calibration sets.
7. Evaluate INT4 only where runtime/operator support is verified.
8. Allow mixed precision when a sensitive component needs it.

## Required measurements

- File size and total download bytes.
- Peak resident/browser memory.
- Cold-start and warm latency.
- Per-component and end-to-end throughput.
- CER/WER by script and image-quality bucket.
- Detector recall and bounding-box IoU.
- End-to-end exact-text accuracy.
- Runtime/operator compatibility by architecture.
- CPU instruction support, including VNNI where relevant.

## Acceptance

Never accept a quantized model on size or speed alone. It must stay within an agreed accuracy regression budget and improve a target deployment metric. Keep original weights and reference outputs immutable. INT4 is an experiment, not a release assumption.
