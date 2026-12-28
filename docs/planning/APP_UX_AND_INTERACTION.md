# ClearOCR application — UX and interaction specification

**Visual reference:** [ClearOCR product reference](../design/clearocr-product-reference.svg)

## Visual direction

Use near-black charcoal (#0c1118), layered charcoal/navy (#151e29/#1b2633), restrained borders (#344454), soft-white text (#edf3f8), muted secondary text (#93a2b3) and lime (#a9f35a). Lime is for primary actions, active states and meaningful success, not decoration. Avoid excessive glowing cards, glass effects and decorative metrics. Use readable system/Inter-like sans serif, tabular numbers, visible focus and semantic labels.

## Information architecture

1. **Workspace** — import, recognize, inspect and edit the current job.
2. **Studio** — opt-in local project space with editable Markdown, filename-derived classification suggestions, user-managed tags, source provenance, side-by-side text preview, export and revision history.
3. **History** — locally saved document/job revisions, only when storage is enabled.
4. **Models** — engine/model metadata and storage controls.
5. **Settings** — privacy, appearance, shortcuts, limits, exports and diagnostics.
6. **Help** — supported inputs, capabilities, shortcuts, privacy and limits.

The Studio library is separate from OCR job history. Its filename classification is a transparent rule-based suggestion that the user can override; it does not inspect document imagery or claim semantic understanding. Tags are user-authored, bounded, searchable metadata. Markdown and imported plain text may be saved after explicit opt-in. Image/PDF references retain only the filename until source persistence and OCR are implemented.

Scriptum Studio suggests useful review patterns: keep the source identity close to the editable transcript, make corrections and revisions easy to inspect, and preview exports before committing them. ClearOCR adopts the provenance, editable metadata and revision ideas within its local-first constraints. Source-image comparison, region selection and export-layout preview stay gated on actual source-page and OCR integration; do not simulate them with filename-only references.

Primary action changes by state: Add documents when empty; Recognize only when files/engine are valid; Review/Export only after results exist.

## Workspace anatomy

**Desktop:** compact top bar; optional document rail; main image canvas with zoom/fit/rotate/crop and overlays; right inspector with selected region/editable text/score semantics/provenance/warnings; collapsible result panel. Center an import state when empty. Use progressive disclosure for advanced settings.

**Mobile:** single column, compact top bar, bottom navigation; import/camera as primary action; source/result as tabs or vertical stack; focused region editor sheet; sticky bottom action only when valid; touch targets >=44px; safe areas and keyboard occlusion respected. Tablet uses collapsible queue plus split view when width allows.

## Primary journeys

- **First use:** show formats, privacy, engine capability. No account or model download requirement. Sample only if genuinely bundled and identified as sample data.
- **Import:** file picker, drop, paste, camera/gallery; queue, remove/reorder; validate actual content/limits; keep originals; bad file does not discard good ones.
- **PDF:** show document metadata and page count; lazy page thumbnails/page strip; select all/range/individual pages; reorder/rotate only the working copy; distinguish selectable text from scanned pages; handle encrypted PDFs with an explicit password prompt; show page-specific errors without losing successful pages.
- **Prepare:** quick auto-orient/rotate/crop/deskew/reset; advanced grayscale/threshold/brightness/contrast/denoise/scale; reversible transform and original/processed switch.
- **Recognize:** list only available engines; show version/model/languages/size/runtime/licence; statuses Available/Experimental/Requires download/Planned/Unsupported; explicit cancellable acquisition; per-page progress and partial recovery. On PDFs, provide separate Extract embedded text and Run OCR actions; mixed PDFs can choose per page.
- **Review:** overlay/text selection sync; distinct accepted/uncertain/rejected/edited/user-created states; raw text preserved; edit/split/merge/reorder/delete/accept/reject; reruns must not overwrite edits silently.
- **Export:** whole document/pages/regions; copy all/selection, TXT, Markdown and versioned JSON; searchable PDF is a gated follow-up after coordinate mapping and review. CSV/DOCX remain separately gated; JSON contains schema, geometry, provenance, warnings and raw/edited text.

## Required states

| State | Required response |
|---|---|
| Empty | Import zone, formats, privacy and engine capability |
| Drag over | Accent outline and drop prompt; keyboard also works |
| Validating | Per-file progress announced via aria-live |
| Invalid | Exact format/size/dimension reason and recovery |
| Ready | Queue, preview and valid options |
| Engine unavailable | Explain why; Run disabled |
| Model loading | Source, size, progress, cancel and cache state |
| Processing | Per-page stage, progress, elapsed time and cancel |
| Partial success | Preserve completed pages; isolate errors |
| Complete | Text, regions, warnings, provenance and export |
| Uncertain | Explicit label/reason; never silently accept |
| Empty result | Say no text detected; offer retry/preprocess |
| Offline | List exactly which cached capabilities remain |
| PDF password | Prompt only when needed; keep password in memory and clear it at document close/cancel |
| PDF page failure | Preserve completed pages, isolate the failed page and offer retry/remove |
| Existing text layer | Label as embedded text, expose provenance and offer re-OCR without duplication |
| Storage unavailable | Keep current job in memory; disable history |
| Fatal error | Preserve input if possible and give recovery action |

No state relies on color alone. Pair icon/badge with text and accessible announcement.

## Component set

AppShell, TopBar, SideRail, MobileNav, StatusPill, Dropzone, FileQueue/FileRow, PDFPageStrip/PDFPageThumbnail, SourceCanvas, RegionOverlay/List, TextEditor, ConfidenceDetails, WarningList, EnginePicker, ModelCard/Manager, ProgressPanel, PreprocessToolbar/Drawer, ExportMenu, ConfirmDialog, Toast/Announcement, EmptyState/ErrorState, SettingsSection, StorageMeter and ShortcutHelp.

Keep OCR domain state separate from view-only state. Components consume typed versioned contracts, not tensors.

## Responsive/accessibility

Test 320–360px phones, common tablets and desktop. No horizontal overflow. Contrast >=4.5:1 for normal text. Full keyboard access; drag is never the only option. Respect prefers-reduced-motion and 200% zoom. Use polite live progress and assertive blocking errors. Trap modal focus and restore it. Keyboard must not cover editor/export actions.

## Performance

Previews must not block the main thread. PDF parsing/rendering, OCR and heavy transforms run in a worker where supported. Virtualize long page lists and retain at most one full-resolution page raster in flight initially. Bound batch concurrency to memory. Use indeterminate progress when exact progress is unavailable. Release URLs, workers, WASM memory and sessions on teardown.

## PDF interaction rules

- The page strip displays page number, dimensions/orientation and processing state; thumbnails are generated lazily.
- Page-range and per-page selection are first-class. Reordering/rotation affects the working document view, not the uploaded source bytes.
- Show the selected content route explicitly: embedded text extraction or raster OCR. Do not label embedded text as OCR or assign it an OCR confidence score.
- PDF text and OCR results share the review editor, but provenance and score semantics remain visible.
- For searchable-PDF export, show a warning that the generated copy is modified and will not retain validity of source digital signatures.
- Reject over-budget documents before allocating all pages. Explain the limit and allow the user to select a smaller range where supported.

## Entry route

The public /app/ route opens directly into the workspace shell, not a marketing wall. Its empty state supports browse/drop/paste/camera where available, shows privacy/input help, navigates Workspace/History/Models/Settings and reports real engine status. A guided sample is allowed only with bundled data and a working recognizer. Keep the marketing homepage separate.
