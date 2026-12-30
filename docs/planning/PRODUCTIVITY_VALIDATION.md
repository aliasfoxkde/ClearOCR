# Productivity Workbench — Validation Plan

**Status:** Protocol executed 2026-12-30 (functional pass); results in [PRODUCTIVITY_VALIDATION_RESULTS.md](PRODUCTIVITY_VALIDATION_RESULTS.md). Participant-based study still open.  
**Date:** 2026-12-24  
**Purpose:** Validate productivity outcomes independently from raw OCR benchmark accuracy.

## 1. Product hypotheses to test

| Hypothesis | Test |
|---|---|
| A review queue is faster than manually scanning every page. | Give participants the same OCR result with seeded errors; compare correction time and residual errors with/without uncertainty navigation. |
| Source-linked editing reduces verification mistakes. | Ask participants to correct names, amounts and dates while checking source crops; measure wrong corrections and reversals. |
| Page manager operations solve mixed-scan workflows. | Provide a combined scan containing multiple documents, blank backs and repeated pages; observe split/merge and boundary decisions. |
| Portable profiles eliminate repeated configuration. | Have users run the same task twice and share/import the profile between Web and Local. |
| Local search is valuable without a full DMS. | Ask users to recover a specific phrase, invoice number or page from previously processed documents. |
| Structured extraction is more useful than plain text for forms/invoices. | Evaluate named fields, source traceability, validation and CSV/JSON output against human-labeled ground truth. |
| The Web/Local split is understandable. | Ask users to complete a browser job, then identify which needs require the installed tool and why. |

## 2. Representative task set

Recruit participants who actually handle:
- screenshots and photographs with short text;
- multi-page scanned PDFs, including mixed digital/scanned pages;
- invoices, receipts and forms with dates, IDs, totals and checkboxes;
- research/technical PDFs with headings, multi-column text, tables and equations;
- repeated folder batches with predictable outputs;
- private/sensitive documents where local processing matters.

Do not infer broad demand from one persona. Record task frequency, current workaround, failure cost and willingness to install local software.

## 3. Usability protocol

For each scenario:
1. Provide the same sample and task instructions.
2. Observe without coaching unless the participant is blocked.
3. Record completion, errors, corrections, time, backtracking and feature discovery.
4. Ask what was confusing, unnecessary or missing.
5. Compare with the participant's existing workflow where possible.
6. Keep de-identified notes; do not collect real sensitive documents without an explicit data-handling agreement.

Minimum prototype test set should include:
- first-time quick extraction;
- review of a multi-page result with deliberately seeded recognition errors;
- export of searchable PDF and text sidecar;
- split of a mixed scan into separate outputs;
- export/import of a custom processing profile;
- search a prior local job;
- install/run a Local CLI profile and inspect a partial-failure report;
- map a structured field candidate back to its source page/region.

## 4. Metrics and interpretation

### Review
- Time to first flagged item.
- Median time per accepted/corrected item.
- Residual sampled errors after review.
- Percentage of flagged items dismissed incorrectly.
- Edit reversals and conflicts after rerunning OCR.

Do not assume low OCR score always means incorrect text. The navigator must expose the reason and let users inspect the source.

### Structured extraction
- Exact match and normalized match per field type.
- Missing required field rate.
- Incorrect extra field rate.
- Validation warning precision.
- User correction rate.
- Source-locator completeness.
- Table cell/row/column structural accuracy.

Keep field extraction and OCR CER/WER separate. A field may be correctly parsed from poor OCR only if the value is right; a high OCR character score does not guarantee a correct total or date.

### Automation
- Per-file success/partial/failure counts.
- Retry success rate.
- Duplicate job suppression.
- Output collision and overwrite incidents.
- Resume correctness after process restart.
- User configuration errors and time required to create a profile.

### Browser and native performance
- Import, first page preview and first result latency.
- Peak memory and largest stable document size by browser/runtime.
- UI responsiveness and cancellation latency.
- Model download size, cold-start and warm latency.
- IndexedDB quota/eviction recovery.
- Native CPU/RAM/GPU footprint by provider.

### Trust and privacy
- Verify no document data egress in a browser network capture.
- Verify no implicit local service probing.
- Verify browser storage remains opt-in and deletions are complete.
- Verify local watch roots and output destinations are explicit.
- Verify logs do not contain raw document text, file content or secrets.

## 5. Test corpus and evidence

Maintain a licensed, versioned corpus with:
- source and usage license;
- document category and format;
- language/script and layout type;
- expected page count and ground-truth annotations;
- annotation instructions and adjudication status;
- train/dev/test partition where model tuning is involved;
- permitted derived assets/crops and redistribution terms.

Include hard cases: skew, low contrast, handwriting where supported, small fonts, multi-column layouts, blank pages, repeated pages, merged table cells, missing fields and misleading visual structure.

Never commit user-private source documents. Synthetic test documents must record fonts, generation method and fixture license.

A published metric must include corpus version, sample count, document mix, runtime/provider/model revision, hardware/browser, configuration and confidence/uncertainty where appropriate. Do not claim representative accuracy from synthetic fixtures alone.

## 6. Release gates

- No P12 claim until task-based usability confirms a real workflow gain without degrading correction quality.
- No structured field extraction claim until field-level ground-truth results and source traceability pass.
- No table export claim until representative tables preserve row/column structure and mapped cells.
- No folder automation claim until file-race, permission, duplicate, output collision and recovery tests pass.
- No privacy claim beyond the tested network/storage behavior.
- Every accepted feature appears in the capability matrix with platform scope and evidence.

## 7. Related plans

- [Productivity workbench](PRODUCTIVITY_WORKBENCH.md)
- [Productivity capability matrix](PRODUCTIVITY_CAPABILITY_MATRIX.md)
- [Document IR and extraction](DOCUMENT_IR_AND_EXTRACTION.md)
- [Web/Local architecture](WEB_AND_LOCAL_AUTOMATION.md)
- [Atomic tasks](../tasks/P12-P13-productivity.md)
- [Competitive research](../knowledge/PRODUCTIVITY_RESEARCH.md)
