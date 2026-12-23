# ClearOCR application — UX and interaction specification

**Visual reference:** [ClearOCR product reference](../design/clearocr-product-reference.svg)

## Visual direction

Use near-black charcoal (#0c1118), layered charcoal/navy (#151e29/#1b2633), restrained borders (#344454), soft-white text (#edf3f8), muted secondary text (#93a2b3) and lime (#a9f35a). Lime is for primary actions, active states and meaningful success, not decoration. Avoid excessive glowing cards, glass effects and decorative metrics. Use readable system/Inter-like sans serif, tabular numbers, visible focus and semantic labels.

## Information architecture

1. **Workspace** — import, recognize, inspect and edit current job.
2. **History** — locally saved jobs, only when enabled.
3. **Models** — engine/model metadata and storage controls.
4. **Settings** — privacy, appearance, shortcuts, limits, exports and diagnostics.
5. **Help** — supported inputs, capabilities, shortcuts, privacy and limits.

Primary action changes by state: Add documents when empty; Recognize only when files/engine are valid; Review/Export only after results exist.

## Workspace anatomy

**Desktop:** compact top bar; optional document rail; main image canvas with zoom/fit/rotate/crop and overlays; right inspector with selected region/editable text/score semantics/provenance/warnings; collapsible result panel. Center an import state when empty. Use progressive disclosure for advanced settings.

**Mobile:** single column, compact top bar, bottom navigation; import/camera as primary action; source/result as tabs or vertical stack; focused region editor sheet; sticky bottom action only when valid; touch targets >=44px; safe areas and keyboard occlusion respected. Tablet uses collapsible queue plus split view when width allows.

## Primary journeys

- **First use:** show formats, privacy, engine capability. No account or model download requirement. Sample only if genuinely bundled and identified as sample data.
- **Import:** file picker, drop, paste, camera/gallery; queue, remove/reorder; validate actual content/limits; keep originals; bad file does not discard good ones.
- **Prepare:** quick auto-orient/rotate/crop/deskew/reset; advanced grayscale/threshold/brightness/contrast/denoise/scale; reversible transform and original/processed switch.
- **Recognize:** list only available engines; show version/model/languages/size/runtime/licence; statuses Available/Experimental/Requires download/Planned/Unsupported; explicit cancellable acquisition; per-page progress and partial recovery.
- **Review:** overlay/text selection sync; distinct accepted/uncertain/rejected/edited/user-created states; raw text preserved; edit/split/merge/reorder/delete/accept/reject; reruns must not overwrite edits silently.
- **Export:** whole document/pages/regions; MVP copy all/selection, TXT, Markdown, JSON; searchable PDF/CSV/DOCX separately gated; JSON contains schema, geometry, provenance, warnings and raw/edited text.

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
| Storage unavailable | Keep current job in memory; disable history |
| Fatal error | Preserve input if possible and give recovery action |

No state relies on color alone. Pair icon/badge with text and accessible announcement.

## Component set

AppShell, TopBar, SideRail, MobileNav, StatusPill, Dropzone, FileQueue/FileRow, PageStrip, SourceCanvas, RegionOverlay/List, TextEditor, ConfidenceDetails, WarningList, EnginePicker, ModelCard/Manager, ProgressPanel, PreprocessToolbar/Drawer, ExportMenu, ConfirmDialog, Toast/Announcement, EmptyState/ErrorState, SettingsSection, StorageMeter and ShortcutHelp.

Keep OCR domain state separate from view-only state. Components consume typed versioned contracts, not tensors.

## Responsive/accessibility

Test 320–360px phones, common tablets and desktop. No horizontal overflow. Contrast >=4.5:1 for normal text. Full keyboard access; drag is never the only option. Respect prefers-reduced-motion and 200% zoom. Use polite live progress and assertive blocking errors. Trap modal focus and restore it. Keyboard must not cover editor/export actions.

## Performance

Previews must not block the main thread. OCR/PDF/heavy transforms run in a worker where supported. Bound batch concurrency to memory. Use indeterminate progress when exact progress is unavailable. Release URLs, workers, WASM memory and sessions on teardown.

## Entry route

The public /app/ route opens directly into the workspace shell, not a marketing wall. Its empty state supports browse/drop/paste/camera where available, shows privacy/input help, navigates Workspace/History/Models/Settings and reports real engine status. A guided sample is allowed only with bundled data and a working recognizer. Keep the marketing homepage separate.
