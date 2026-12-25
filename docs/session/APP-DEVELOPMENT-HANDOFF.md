# ClearOCR Application Handoff

**Current branch:** `main`  
**Status:** The prior APP design and release branches were merged and deleted. This file is retained as a compatibility pointer; the active instructions are [RELEASE-PREPARATION-HANDOFF.md](RELEASE-PREPARATION-HANDOFF.md).

## Current implementation facts

- APP-001/002 are complete on main: capability matrix and shared schema-v1 `OcrDocument` contract.
- CLI, HTTP, MCP and WASM adapters use the shared result contract.
- The browser `/app/` route is a responsive TypeScript/Vite app that runs experimental deterministic OCR end to end (queue, WASM worker, review overlay, export; PR #42) with experimental PDF inspection. See the current [release preparation handoff](RELEASE-PREPARATION-HANDOFF.md) for progress and next tasks.
- The classical 5×7 recognizer is experimental and narrowly scoped.
- PP-OCRv6 Small native inference code exists in `clearocr-model`, but is not wired into `clearocr-app`; the explicit model download transport is implemented (PR #32).
- PDF rendering/import is not implemented. PDF is now a first-class v1 target, with PDF.js for browser/PWA and PDFium via `pdfium-render` for native Windows/Linux.
- P9 image understanding remains post-v1; macOS remains deferred.

## Agent instruction

Use [RELEASE-PREPARATION-HANDOFF.md](RELEASE-PREPARATION-HANDOFF.md) as the sole copy/paste implementation handoff. Follow [RELEASE_PREPARATION_PLAN.md](../planning/RELEASE_PREPARATION_PLAN.md), [PDF_SUPPORT_ARCHITECTURE.md](../planning/PDF_SUPPORT_ARCHITECTURE.md), [PDF_SUPPORT_RESEARCH.md](../knowledge/PDF_SUPPORT_RESEARCH.md) and [ADR-0006](../decisions/ADR-0006-pdf-support-architecture.md). Do not treat this historical file or the old branch name as an active branch instruction.
