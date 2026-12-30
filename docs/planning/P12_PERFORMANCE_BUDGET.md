# P12 Performance and Accessibility Budget

**Status:** Binding budget for adopted P12 Web surfaces; measured values are cited, targets are contracts.
**Date:** 2026-12-30
**Authority:** [P12 tasks](../tasks/P12-P13-productivity.md) (P12-011), [Productivity workbench plan](PRODUCTIVITY_WORKBENCH.md), [Web/Local architecture](WEB_AND_LOCAL_AUTOMATION.md).

This document satisfies the P12-011 acceptance criterion "P12 performance budgets documented." It records the
resource envelopes the P12 Web surfaces (Review Mode, magnifier, keyboard review, text normalization) must stay
inside. Budgets are contracts; only values actually measured in this repository are presented as measurements.
No latency or memory figure is invented.

## Threading model

Recognition never runs on the main thread. OCR executes in a dedicated module worker
(`web/app/features/local-queue.ts` spawns `ocr-worker.ts` via `new Worker(...)`), so detection/recognition
latency cannot block input, scrolling or review interaction. The worker bundle is a thin entry
(`site/app/assets/ocr-worker-*.js`, ~2.9 KB measured); the heavy recognizer is loaded on demand by the model
manager, not eagerly.

Main-thread work is limited to:

- DOM rendering of the review list, overlays and magnifier.
- Synchronous review mutations (accept/reject/flag/split/merge/reorder/restore/normalize).
- Undo/redo snapshot management.

These are per-interaction, not per-frame loops. No P12 feature introduces a `requestAnimationFrame` loop,
a polling timer, or a synchronous XHR/fetch on the main thread.

## Input and resource limits (measured, enforced in code)

The P12 surfaces inherit and rely on the P11 intake bounds. These are the hard ceilings that keep worst-case
main-thread and memory work bounded:

| Limit | Value | Enforced at |
|---|---|---|
| Per-file preview size | 12 MiB | `local-queue.ts` `maxBytes` |
| Total preview queue | 48 MiB | `local-queue.ts` `maxQueueBytes` |
| Queue file count | 20 files | `local-queue.ts` `maxFiles` |
| Image dimensions | 20 megapixel browser limit | `local-queue.ts` dimension guard |
| PDF file size | 64 MiB | `pdf-document.ts` `maxFileBytes` |
| PDF page dimensions | browser processing limit | `pdf-document.ts` |
| Undo/redo history | 50 snapshots per document | `local-queue.ts` `MAX_UNDO_STEPS` |
| Studio Markdown document | 1 MB | storage layer |

Because intake is bounded, the review list, source overlays and magnifier operate on a bounded number of
pages and lines. This is the current mitigation for "large document" work; see Virtualization below.

## Per-feature budgets

### Review Mode (P12-002)

- Issue list, filters and navigation are O(lines) per render; renders happen on discrete user actions, not
  continuously.
- Selection-to-canvas synchronization updates one SVG overlay per page; it does not re-rasterize images.
- Budget: a review action (navigate, filter, act) completes without yielding to a long task; no feature
  blocks the main thread beyond the synchronous DOM update for the affected document.

### Magnifier (P12-003)

- Fixed 320×160 canvas, nearest-neighbor scaling. Cost is independent of source resolution because the crop
  is clamped and scaled to the fixed canvas.
- Budget: magnifier redraw on navigation is a single bounded canvas draw; no per-pixel JS loop over the full
  source image.

### Keyboard review and bulk actions (P12-004)

- Global keydown listener is focus-safe: it returns early inside text-editing targets and never intercepts
  browser-reserved or text-input shortcuts.
- Bulk accept/reject pushes one undo snapshot per batch and re-renders the toolbar once.
- Budget: shortcut handling is O(1) per keypress plus one bounded re-render; no destructive action occurs
  without an explicit scope and an undo entry.

### Text normalization (P12-005)

- Rule application is O(lines × rules) with a small, fixed, versioned rule set (NFKC, line endings,
  whitespace, zero-width) plus an optional whole-word dictionary.
- Preview is computed per rule on demand; nothing is written until the user applies.
- Budget: normalization preview/apply for a bounded document completes synchronously without a long task;
  raw OCR text is never mutated.

## Accessibility budget (P12-011)

- **Keyboard-only:** every P12 control (review navigation, accept/reject/flag, split/merge/reorder,
  normalization panel, bulk selection) is reachable and operable by keyboard. The normalization panel moves
  focus to its first control on open, closes on `Escape` from anywhere inside it, and returns focus to the
  trigger — it is never a keyboard trap.
- **Focus visibility:** all interactive elements use `:focus-visible` outlines (`app.css`); focus is never
  suppressed without a replacement indicator.
- **Active-state semantics:** every navigation container (desktop nav, side rail, mobile nav) carries
  `aria-current="page"` on the active item in both the initial markup and after `setView`, so assistive
  technology tracks the active view without a click.
- **Reduced motion:** transitions collapse under `prefers-reduced-motion: reduce`.
- **Responsive:** no horizontal overflow at 320 px width or at 200 % zoom (640 px effective width); covered by
  Playwright tests in `web/app/tests/accessibility.spec.ts`.

## Virtualization and low-memory posture

The review list is **not** virtualized. Large-document work is bounded instead by the intake limits above
(20 files, 48 MiB queue, 20 MP images, 64 MiB PDFs), which cap the number of pages and lines the DOM ever
holds. This is a deliberate tradeoff: virtualization adds complexity and its own measurement burden, and the
current bounded intake keeps worst-case DOM size predictable.

If intake limits are raised in a future phase, the review list and source overlays must be virtualized (or
paginated) before the limit increase ships, and the new worst-case DOM size must be measured and recorded
here. Until then, no P12 feature may raise an intake limit without revisiting this section.

## Verification

- Full Playwright web suite green (79 tests) at the time of writing, including the accessibility spec
  (`web/app/tests/accessibility.spec.ts`) and review-mode spec (`web/app/tests/review-mode.spec.ts`).
- `npm run typecheck`, `npm run lint` and `npm run build:web` clean.
- Measured bundle sizes recorded above are from the current `site/app/assets/` build output.

Any change that adds a main-thread loop, raises an intake limit, or removes a keyboard/focus affordance must
update this budget and re-run the accessibility and review-mode tests.