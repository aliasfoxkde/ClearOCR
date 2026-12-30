# Productivity Workbench — Validation Results (P12-012)

**Status:** Executed 2026-12-30 against the built Web app and native CLI.
**Protocol:** [PRODUCTIVITY_VALIDATION.md](PRODUCTIVITY_VALIDATION.md)
**Scope:** Scenario protocol §3 (minimum prototype test set) plus the privacy
checks in §4. This is an agent-driven functional validation, not a
participant-based usability study; no quantitative user-performance claims are
made (see §Limitations).

## Environment

| Item | Value |
|---|---|
| App build | `npm run build:web` (vite, 2026-12-30) |
| Server | `vite preview` on `127.0.0.1:4173`, `/ClearOCR/app/` |
| Browser | Headless WebKit (omp managed), Desktop Chrome device profile |
| CLI | `target/debug/clearocr` (debug build, commit `1560e15`) |
| Fixtures | `experiments/paddleocr/corpus/images/` (synthetic, 14 images, recorded provenance) and `web/app/tests/fixtures/synthetic-two-page.pdf` |
| Profile | `/tmp/p12-validation/profile.json` — `clearocr.workflow` v1, recognize step, `engine: null` |

## Scenario results

### A. First-time quick extraction — PASS

- Dropzone intake accepted `latin_0.png`; queue updated in ~75 ms.
- `Run OCR` produced a 7-line review result; status line reported
  "Finished 1 of 1 file(s)".
- Uncertainty navigation worked: "Page 1: 4 of 7 need review", per-line
  similarity badges (63%, 66%), Issue 1-of-7 stepper.
- Recognized text is the deterministic baseline's known-limited output
  (e.g. "Tbe QUmCL bFOvN TOx iUmPS OveF tbe mAZY dOO"); the review navigator
  correctly surfaces the low-similarity lines instead of hiding them. This is
  the documented baseline limitation, not a regression.

### B. Review of a multi-page result with seeded errors — PASS

- Flag/unflag toggled the line state ("Flagged for review" ↔ "Accepted").
- Editing a line's textarea moved state to "Edited"; "Restore original OCR
  text" reverted the value and state.
- Split/merge/delete/move/normalize controls present and enabled per line.
- Multi-document results (image + 2 PDF pages) coexisted in the review panel
  with per-document headers.

### C. Export of searchable PDF and text sidecar — PASS

- `.txt`, `.md`, `.json` downloads fired (blob downloads; silent success).
- Searchable-PDF guard works: with an image-only review it notifies
  "Searchable PDF export needs a recognized PDF." instead of emitting a
  broken file.
- After OCR'ing both PDF pages, export produced a valid `%PDF-1.7` file
  (pdf-lib) containing the original page artwork plus an invisible text layer
  (`Tm`/`Tj` operators with source coordinates, e.g. "Left column line one"
  at 35,260). Text layer verified by decoding the ASCII85+Flate streams.
- JSON export shape: `clearocr.review-export` v1 with per-document
  `raw_text`/`current_text`/`review_state` — raw recognition preserved
  separately from edits.

### D. Split of a mixed scan (page manager) — PASS

- Page manager listed all 3 working-set pages with thumbnails.
- Blank/duplicate suggestion surfaced ("1 page looks blank, low-contrast or
  duplicated").
- Select → Duplicate grew the set 3→4; select duplicate → Delete returned it
  to 3. Source bytes untouched (delete/duplicate operate on the working set).

### E. Export/import of a custom processing profile — PASS

- Loading `profile.json` enabled `Run workflow` and toasted
  "Workflow profile \"Validation Latin Batch\" loaded (v1)."
- Guard works: with an empty queue the run notifies "Workflow cannot run:
  profile not loaded, queue empty, or worker active."
- With 2 queued images the workflow finished "2 of 2 file(s) recognized".
- Invalid profiles are rejected by the loader (covered by the 7 Playwright
  workflow tests: bad schema, unknown step kind, out-of-range limits).

### F. Search a prior local job — PASS

- Enabling the local library (opt-in, IndexedDB) and importing a markdown
  document created 1 saved version.
- History search for "invoice" → "1 match"; for "zzz-nothing" → "0 matches".
- Category/tag/date filters and "Export results" present; storage usage
  reported ("4.3 MB of about …").

### G. Install/run a Local CLI profile and inspect a partial-failure report — PASS

- `clearocr workflow --profile profile.json latin_0.png receipt.png`
  → "Files: 2 succeeded, 0 failed, 0 cancelled", exit 0.
- `--json` emits the full `WorkflowRunReport` (profile name, step outcomes,
  per-file `OcrDocument` with schema v2 pages/lines/geometry).
- Partial failure: a corrupt input yielded "1 succeeded, 1 failed" with the
  typed error "image decoding failed: invalid or unsupported image…", exit 0
  (partial success is not a hard failure).
- Missing input file → exit 2 with a stat error. Invalid profile → exit 2
  (CLI suite, 5 integration tests).

### H. Map a structured field candidate back to its source page/region — GAP (expected)

- No structured-extraction UI exists yet: no field/template/extraction
  controls in the Web app. This is P13-006/P13-007 scope, not yet built.
- Source-linked editing primitives that P13 will build on are present:
  magnifier canvas, source-image frame, per-line geometry in the review
  export, and PDF source-coordinate mapping for searchable-PDF export.
- Recorded as an unresolved gap for the P12 release notes; no claim made.

## Privacy checks (§4 Trust and privacy)

- **No document egress:** network capture during upload + OCR + review +
  export recorded 19 requests, all to `127.0.0.1:4173` or `blob:`/`data:`
  URLs. Zero external hosts. No telemetry, no implicit service probing.
- **Local-only default:** status bar shows "Local only"; history/library are
  opt-in with explicit consent and erase-on-disable.
- **Logs:** no document text observed in console/network metadata during the
  run.

## Limitations

- Agent-driven functional validation, not participant-based usability
  testing. Completion times, error rates, correction reversals and
  feature-discovery metrics from §4 are NOT measured and no quantitative
  claims are made.
- Synthetic fixtures only; per §5, no representative accuracy claim is made
  from these fixtures.
- Searchable-PDF text layer verified structurally (operators + coordinates),
  not by a PDF-reader text-extraction round trip.
- WebKit download capture for programmatic blob downloads is limited;
  download success was confirmed via toast/state and the Playwright/Chromium
  suite covers the same paths.

## Release-gate mapping (§6)

- P12 claim: task-based usability gain is NOT yet confirmed by participants;
  the functional protocol passes, the usability-study gate remains open.
- Structured field extraction: no claim (P13-006/007 not built).
- Table export: no claim (P13-005 not built).
- Folder automation: no claim (P13 only).
- Privacy claim: supported for the tested network/storage behavior above.

## Unresolved gaps carried to release notes

1. Structured field extraction and source-region mapping (P13-006/007).
2. Participant-based usability study (protocol ready in
   PRODUCTIVITY_VALIDATION.md §3; needs recruits and fixtures).
3. Searchable-PDF reader round-trip verification.