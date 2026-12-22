# Architecture

## Status

This document describes the intended architecture. It is a design specification, not evidence that the components or crates exist. The repository remains a Greenfield planning project; consult [the current handoff](session/CURRENT-HANDOFF.md) and [task ledger](../TASKS.md) for verified status.

## Principles

- The primary OCR path is deterministic and non-neural.
- The first recognition domain is clean printed Latin under an explicitly measured font/image envelope.
- Ambiguous output is rejected or routed to an optional model; confidence is not a probability unless calibrated.
- OCR algorithms are pure or explicitly effectful library operations, not hidden inside transport adapters.
- One application workflow is shared by CLI, HTTP, MCP, and browser interfaces.
- Model artifacts remain optional, explicitly acquired, checksummed, and separately licensed.

## Intended layers

```text
CLI / HTTP / MCP / Browser
          |
     Interface adapters
          |
     Application layer
     - actions and events
     - reducer and state
     - effect orchestration
     - job lifecycle
          |
     OCR domain and pipeline
     - input contracts
     - preprocessing
     - segmentation
     - classical recognition
     - confidence / abstention
     - optional model adapter
          |
     Image and model runtimes
```

The domain and image-processing layers must not depend on HTTP, MCP, CLI, UI frameworks, or a particular neural runtime. Adapters translate requests and responses; they do not implement OCR or independently own pipeline policy.

## OCR pipeline

1. **Decode and validate:** supported raster formats, EXIF orientation, bounded dimensions, memory and decompression budgets.
2. **Image diagnostics:** blur, contrast, skew, foreground density, and estimated text scale.
3. **Preprocess:** grayscale, local/adaptive threshold, morphology, deskew, and scale normalization.
4. **Segment:** connected components; geometric filtering; line/word grouping; glyph split/merge.
5. **Classical recognition:** deterministic template and hand-designed feature scoring.
6. **Confidence gate:** score margin, geometry, segmentation quality, line consistency, optional lexicon checks, and image quality.
7. **Fallback:** optional OCRia-nano for uncertain regions where supported; otherwise report abstention.
8. **Assemble:** reading order, text, boxes, confidence signals, warnings, and engine provenance.

## Application state and reducers

Use a small reducer/effect architecture for workflow orchestration, not for pixel-level computation.

### State ownership

The application layer owns the lifecycle of an OCR job: its identifier, current stage, progress estimate, selected policy, warnings, terminal outcome, and error information. Large images, tensors, ONNX sessions, and intermediate raster buffers must not be copied into reducer state. Keep them in effect-owned job contexts or behind opaque handles/IDs with explicit lifetime management.

### Actions, events, transitions

- **Actions** express requested work, such as starting a job, cancelling it, or changing a job policy.
- **Events** describe completed facts, such as input validation succeeding, preprocessing finishing, a region requiring fallback, or a job failing.
- **Reducer** is a pure function from current state plus event/action to a validated next state and zero or more effect commands.
- **Effects** perform I/O, decoding, CPU work, model inference, persistence, and asynchronous waits. Effects report results by dispatching events; they do not mutate state directly.
- **State** is an explicit, inspectable snapshot. Invalid transitions return typed errors or explicit rejected-transition outcomes; they must not silently skip stages.

A transition should be deterministic and unit-testable. Time, filesystem access, networking, randomness, thread scheduling, and model execution belong outside the reducer.

### Job lifecycle

Plan for explicit states such as `Queued`, `Validating`, `Preprocessing`, `Segmenting`, `Recognizing`, `Fallback`, `Assembling`, and terminal `Completed`, `Failed`, or `Cancelled`. The exact state machine should be driven by the actual pipeline and must not expose fake percentage precision. Progress can be stage-based until measured work units exist.

Cancellation is cooperative: effects check a cancellation token at safe boundaries. A reducer transition records the request; it does not forcibly interrupt unsafe native or model operations.

### Failure and retry policy

Use typed error categories and stable reason codes. Distinguish invalid input, unsupported format, resource limit, preprocessing failure, recognizer failure, model unavailable, model execution failure, cancellation, and internal fault. Retry is an explicit policy/effect, never an automatic reducer loop. Preserve partial diagnostics where useful without misrepresenting partial output as complete.

### Scope limits

- No global mutable store.
- No event-sourcing database or mandatory persistent event log.
- No actor framework unless measured concurrency requirements justify it.
- No reducer in inner image/glyph loops.
- No cloning large image buffers on state transitions.
- No generic framework built before two or more real workflows need it.

Start with a focused application module (for example `clearocr-app::state`) rather than a standalone `clearocr-state` crate. Extract a crate only when independent reuse, dependency isolation, or test boundaries justify it.

## Deterministic recognizer

Candidate glyph features include normalized bitmap, projection profiles, contours, aspect ratio, connected-component count, and holes. Combine template similarity and feature scores with a fixed, testable scoring function. Templates may be generated from documented open fonts at build/test time or supplied as optional template packs; record font licenses. Avoid a large set of brittle, manually hard-coded per-character rules.

The recognizer must expose ambiguity. A small best-versus-second-best score margin or poor segmentation should trigger fallback rather than forced classification.

## Confidence and routing

Confidence is a routing signal, not a calibrated probability by default. Evaluate false fast-path acceptance separately from false fallback. Route at region level so a difficult word does not force the entire page through the model. Keep provenance per region: `classical`, `ocria-nano`, or `merged`.

## Runtime strategy

OCRia-nano is a multi-component ONNX pipeline. First reuse and benchmark existing ONNX/reference assets and the documented LiteParse browser/WASM route. Do not convert to LiteRT until a conversion spike demonstrates operator coverage, parity, and a real deployment benefit. Keep a narrow neural backend interface so core routing does not depend on ONNX Runtime, tract, LiteRT, or a particular model.

## Initial workspace direction

Do not create empty crates merely to match a diagram. Begin with the smallest useful workspace and split only at stable boundaries. Candidate boundaries include core/domain, image processing, classical OCR, optional model runtime, application orchestration, and interface adapters. The application state/reducer belongs with application orchestration, not the pixel-processing library.

## Core API boundary

The eventual request/result contract should describe image/page input, language/script hints, output detail, fallback policy, ordered regions, text, bounding boxes, optional line/word details, confidence signals, warnings, and engine provenance. Keep transport-specific types outside the core.
