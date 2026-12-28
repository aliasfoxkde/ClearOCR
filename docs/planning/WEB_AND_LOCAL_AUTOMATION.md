# ClearOCR Web and Local Automation Architecture

**Status:** Proposed architecture.  
**Date:** 2026-12-28
**Constraint:** Default web deployment is static, free-to-use, client-side Web/WASM. No SSR or ClearOCR-hosted document processing.

## 1. Product deployment model

ClearOCR should ship one product with two deployment surfaces, not two independent implementations.

### Surface A — ClearOCR Web

- Static assets hosted by GitHub Pages or another static host.
- TypeScript UI and Rust/WASM application services.
- All file processing and document state remain in the browser.
- No database, server function, SSR, CDN OCR service, account, telemetry or hosted endpoint.
- Optional model downloads are explicit and checksum-verified; no silent first-run downloads.
- PWA shell/offline enhancement may cache application assets and user-approved models, but never silently cache source documents.
- User exports through browser download or explicitly granted file handles where supported.

This provides a free, low-friction entry path and avoids operating a document-processing service.

### Surface B — ClearOCR Local

Installed only by users who need native filesystem access, repeatable automation, persistent indexes or tool integration.

Components:
- Shared Rust domain/core/application services.
- Optional Tauri desktop shell reusing the Web UI.
- CLI for headless operation and scripting.
- Optional loopback-only HTTP server.
- Optional MCP stdio adapter.
- Optional local SQLite index/history.
- Optional native parser/model providers.

The local tier is not a cloud service. No account, hosted database or external processing requirement is introduced.

## 2. Capability boundaries

| User workflow | Web | Local |
|---|---|---|
| Manual drag/drop/file picker | Supported | Supported |
| User-selected batch | Supported, bounded by browser resources | Supported, bounded by configured resources |
| User-selected folder | Best-effort where browser supports directory selection; foreground, permission-bound | Full recursive path selection |
| Automatic folder watch | Unsupported | Optional |
| Scheduled batch | Unsupported | OS scheduler or explicit local runner |
| Persistent processing after browser closes | Unsupported | Optional |
| Save output to arbitrary path | Browser download / explicit file handle | Supported |
| Large unbounded batch | Not appropriate | Supported with quotas and backpressure |
| Local persistent searchable index | Opt-in and quota-bound | Opt-in SQLite/FTS candidate |
| CLI/API/MCP | No hosted service; optional local bridge only if later justified | Optional |
| Third-party service integration | None by default | Explicit provider/API configuration only |
| Multi-user cloud processing | Not a goal | Not a goal |

The browser's File System Access API is an enhancement, not a baseline dependency. Browser support, permission persistence and file-handle behavior vary. A regular file-picker/download path must always work.

## 2.1 Existing ClearOCR baseline versus proposed extension

At the reviewed branch state:
- Rust core/application services are shared by CLI, loopback HTTP, MCP and WASM adapters. PP-OCRv6 Small is optional behind the `inference` feature, with explicit checksum-verified acquisition; it is never fetched automatically.
- CLI/HTTP/MCP expose engine selection. Portable profile execution, job/history APIs and structured extraction remain unimplemented.
- The static TypeScript/Vite app runs bounded experimental raster OCR in a WASM worker and supports local PDF inspection, embedded-text extraction, selected-page OCR, per-page policy, and searchable-PDF export. Source geometry is retained for browser PDF export.
- Web PWA assets are self-hosted and cached without caching document content. Cross-browser/mobile install and update validation remain open.
- Native PDFium has an adapter prototype, but the version-matched runtime is not packaged. The Tauri host prototype and native packaging still need clean Windows/Linux acceptance under P11 APP-016/017.

Therefore "ClearOCR Local" is a product/deployment label for extending the existing native tooling and planned desktop package—not a claim that a separate installer/service currently exists. P13 should add use cases to the existing adapters rather than introduce parallel CLI/server/MCP implementations.

For endpoint and package changes, inspect current code and API contracts before editing. Preserve /v1/ocr, loopback defaults and existing wire fixtures. New job/profile operations should be additive and only implemented when there is a concrete consumer.

## 2.2 Browser deployment is static hosting, not serverless document processing

The web host serves versioned HTML, CSS, JS, WASM, worker and optional model assets. It does not execute user documents, persist jobs or proxy OCR requests. Hosting a static app still involves ordinary asset requests; the privacy promise concerns user document contents and processing behavior.

The public web app must not:
- send source files, extracted text or thumbnails to analytics, error reporting or a ClearOCR backend;
- probe localhost automatically or scan the local network;
- treat service workers as a background OCR runtime;
- claim browser history is durable or encrypted;
- silently fetch a model or route to a remote provider.

The Web app may explicitly fetch static model artifacts from a documented source after user selection/consent, with version, size, license, integrity and storage behavior shown. Browser runtime limits and model caching behavior must be visible.


## 3. Architecture layers

1. **clearocr-core:** canonical document/result contracts, geometry, provenance, validation and errors.
2. **clearocr-app:** application use cases, document/job lifecycle, review/edit operations, profile execution and export orchestration.
3. **clearocr-* providers:** OCR, PDF, layout, table and format-specific providers, capability-gated.
4. **adapters:** browser WASM, native CLI, HTTP, MCP and desktop host.
5. **UI:** TypeScript views/components; no duplicate OCR or workflow semantics.

Browser and native tiers call the same application-level operations wherever capabilities match. Target-specific filesystem, rendering, workers and model runtimes remain adapters.

## 4. Shared workflow/profile contract

Profiles are portable JSON documents. First version should describe sequential typed operations, not arbitrary code.

Candidate fields:
- schema identifier/version;
- profile ID, name, description and tags;
- required capabilities/provider constraints;
- processing steps with stable operation IDs and typed options;
- review policy (e.g. pause for manual review, allow reviewed-only export);
- export targets and safe naming template;
- resource hints/limits;
- defaults and migration metadata.

Candidate step types:
- inspect;
- validate;
- select pages;
- transform image/page;
- extract embedded text;
- recognize text;
- normalize reading order;
- cleanup text;
- detect blank pages;
- split/merge document;
- extract table/fields (only when provider capability exists);
- review checkpoint;
- export.

Every step has a typed input/output contract, capability check, cancellation boundary, progress reporting and typed error mapping. Unknown step types fail validation; never silently skip them.

Initial profile execution is sequential and resumable at document/page boundaries. Parallelize only independent pages/files under explicit concurrency and memory budgets. Conditional branching is a later extension.

## 5. Web application behavior

### Available in the static client

- Import selected images and PDFs.
- Bounded multi-file batch.
- Page selection, preparation and OCR for available browser providers.
- Review/edit/correction and export.
- User-selected local history, with clear storage/eviction warning.
- Import/export portable profile files.
- Run a profile against a user-selected batch in the active tab.
- Download outputs or save through an explicitly granted file handle when supported.

### Explicit limitations

- No background directory watcher.
- No scheduled work when the page is closed.
- No silent filesystem traversal.
- No persistent service-worker processing of source documents.
- No guaranteed durable document archive in browser storage.
- No default local-network request to a user machine.
- Browser resource budgets may be substantially lower than installed native execution.

When unsupported capability is requested, explain that it requires ClearOCR Local; do not make the action look enabled and fail later.

## 6. Installed local behavior

### CLI

Proposed commands (names illustrative; align with existing CLI conventions before implementation):
- clearocr capabilities --json
- clearocr inspect <input>
- clearocr run <input...> --profile <profile.json>
- clearocr profile validate <profile.json>
- clearocr profile list
- clearocr export <job> --format <format>
- clearocr history search <query> (when local index enabled)
- clearocr serve (explicit opt-in)
- clearocr watch <config> (explicit opt-in; later)

Requirements:
- exit codes documented and stable;
- machine-readable JSON output;
- output path and overwrite policy explicit;
- stable error codes and per-file/page failures;
- no shell execution inside workflow profiles;
- support dry-run before destructive or high-impact filesystem operations;
- progress to stderr or structured event output without polluting JSON stdout.

### Local HTTP API

- Loopback only by default; explicit opt-in to non-loopback bind requires separate security review and warning.
- Random local bearer token or equivalent protection; never assume CORS alone is authentication.
- Strict Origin/Host validation, CSRF considerations and request-size limits.
- Explicit allowed input roots/output roots for path-based routes.
- Multipart upload is an alternative; document persistence policy must be explicit.
- No document URLs fetched by default; remote URLs require explicit allowlist/opt-in.
- API contracts generated from shared Rust types and tested against CLI behavior.
- Existing /v1/ocr API remains compatible; new job/profile endpoints should be versioned and additive.

Candidate routes:
- GET /health
- GET /v1/capabilities
- POST /v1/jobs
- GET /v1/jobs/{id}
- POST /v1/jobs/{id}/cancel
- GET /v1/jobs/{id}/result
- POST /v1/profiles/validate
- POST /v1/profiles/run
- GET /v1/history/search (only when opted in)

Do not implement all routes until there is a concrete consumer. CLI and MCP may cover initial automation needs with less service surface.

### MCP

Expose a small tool set over stdio:
- inspect document;
- run OCR/extraction;
- review or retrieve job status/result;
- validate/run named profile;
- search local history only if explicitly enabled.

MCP must use the same application services as CLI/API. Do not create separate extraction semantics or return enormous document payloads by default. Support page/region locators and bounded result sizes.

### Folder watch and scheduling

P2 only, and installed-only:
- User configures exact watched roots, include/exclude patterns, recursion, output root, profile and file-completion policy.
- Deduplicate via file identity/hash and stable job key; handle partially copied files.
- Use bounded queue, backpressure, debounce and max in-flight bytes/pages.
- Preserve source; outputs are new files.
- Use atomic temp-file writes + final rename; define collision policy.
- Retry transient failures with bounded attempts; quarantine/report permanent failures.
- Persist minimal job receipts; no hidden content logs.
- Scheduling preferably uses documented OS scheduler integration; ClearOCR should not force a permanently running service.

## 7. Optional web-to-local bridge

Do not make the public static app probe localhost by default.

A later optional Connect to Local ClearOCR mode may call a user-started local API if:
- the user explicitly enables it and enters/selects the endpoint;
- local API requires authentication and validates request origin;
- app clearly labels the local connection and data destination;
- local service exposes only bounded documented routes;
- browser mixed-content/CORS/private-network policies are tested;
- no endpoint is auto-discovered or contacted silently.

The installed desktop app can instead invoke the Rust application directly through Tauri commands and does not need a network listener.

## 8. Storage strategy

### Web

- Memory/session is the default.
- History is opt-in IndexedDB, with quota checks and graceful fallback.
- Cache application assets separately from document content.
- No source-document persistence unless user explicitly enables it.
- Provide per-job delete, clear history and export/backup.
- State plainly that browser storage can be cleared or evicted and is not an encrypted vault.

### Local

- Original source files remain in user-selected locations by default.
- SQLite is a candidate for job metadata, user annotations and optional full-text index; benchmark before committing.
- Store derived artifacts in a configurable application-data directory only when persistent history is enabled.
- Separate index records from source-file ownership.
- Delete ClearOCR-managed derived data without deleting originals unless user explicitly requests source deletion.
- Avoid indexing image base64, binary assets or full page rasters.

## 9. Security and reliability

- No path traversal, symlink escape, arbitrary process execution or unrestricted network fetch from profile files.
- Canonicalize and validate allowed filesystem roots in native mode.
- Bound document bytes, page count, page dimensions, decoded pixels, memory, processing time and queue concurrency.
- Protect local API from browser-origin abuse; localhost is not a blanket trust boundary.
- Do not log document contents, filenames, credentials or extracted field values by default.
- Keep passwords in memory only and clear on close/cancel.
- Treat document text, OCR output and embedded links as untrusted.
- Use atomic output writes and explicit overwrite confirmation.
- Cancellation must release worker/model/PDF resources and keep already completed pages.

## 10. Rollout

1. Finish P11 static browser OCR workflow.
2. Add profiles as portable declarative JSON and browser-run sequential workflows.
3. Reuse profiles in CLI and native job runner.
4. Add structured automation results and retry/resume.
5. Add desktop host / prebuilt local CLI onboarding.
6. Add local API and MCP parity as needed.
7. Add optional folder watch/scheduler only after local job runner and output policy are stable.
8. Consider optional web-to-local connection only when a real workflow requires it.

## 11. Acceptance tests

- Static site builds and serves without SSR, database or server functions.
- Default browser run makes no request containing document bytes or OCR text.
- No implicit localhost probing.
- Web batch/profile remains foreground, bounded and cancellable.
- CLI/API/MCP profile execution invokes the same Rust application service.
- Local API defaults to loopback and requires authenticated, origin-checked requests.
- Folder watch is disabled until explicitly configured; tests cover debounce, duplicate, partial-file, failure/retry and bounded-queue cases.
- Output collisions and overwrite behavior are deterministic and explicit.
- Storage denial/quota/eviction leaves in-memory work usable.
- User can use ClearOCR Web without installing ClearOCR Local.

## 12. References

- Productivity capability matrix: [PRODUCTIVITY_CAPABILITY_MATRIX.md](PRODUCTIVITY_CAPABILITY_MATRIX.md)
- Productivity validation: [PRODUCTIVITY_VALIDATION.md](PRODUCTIVITY_VALIDATION.md)
- Current P11 architecture: [PWA_AND_PLATFORM_ARCHITECTURE.md](PWA_AND_PLATFORM_ARCHITECTURE.md)
- Current product spec: [APP_PRODUCT_SPEC.md](APP_PRODUCT_SPEC.md)
- Product expansion: [PRODUCTIVITY_WORKBENCH.md](PRODUCTIVITY_WORKBENCH.md)
- Profiles/tasks: [P12-P13-productivity.md](../tasks/P12-P13-productivity.md)
