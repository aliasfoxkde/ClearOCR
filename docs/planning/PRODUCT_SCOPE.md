# Product Scope

## Product statement

ClearOCR is a free, open-source, standalone OCR utility. It processes user-provided images locally and exposes the same OCR capabilities through a browser application, CLI, optional local HTTP API, and MCP adapter.

## Primary goals

1. Return accurate text for a clearly defined initial input domain.
2. Prefer fast deterministic processing for cases it can recognize reliably.
3. Abstain on ambiguous regions rather than silently emitting likely-wrong text.
4. Invoke optional neural OCR only for regions requiring it.
5. Keep all interfaces backed by one shared Rust behavior contract.
6. Keep model weights optional, explicit-download, checksummed, and separately licensed.
7. Support offline browser use after application/runtime/model assets are available locally.

## Initial recognition domain

MVP target: clean, printed Latin text under controlled or enumerated font, size, contrast, and image-quality conditions. The exact font set and supported range must be selected from corpus evidence before claiming support.

## Non-goals for initial release

- General handwritten OCR.
- Universal recognition of arbitrary fonts, scripts, and languages.
- Full document understanding, semantic extraction, document workflow orchestration, or hosted OCR service.
- Training a new general-purpose neural OCR model.
- Reimplementing a neural inference framework.
- Silent cloud processing or telemetry.
- Guaranteed accuracy without abstention.
- Replacing Tesseract or other mature OCR engines as a universal solution.

## Product constraints

- CPU-first deterministic path; no GPU requirement for baseline OCR.
- Neural model/runtime is optional and swappable behind a narrow adapter.
- No implicit model downloads or unannounced network calls.
- Bound input dimensions, memory, processing time, and decompression to mitigate resource exhaustion.
- User can inspect/copy/export recognized text and see fallback/uncertainty information.
- All shipped third-party artifacts have verified license and provenance.
