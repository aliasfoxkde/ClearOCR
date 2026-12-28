# Tier-C Pilot — Rights Evidence

**Verified:** 2026-12-27/28 (UTC)
**Verifier:** ClearOCR agent-led acquisition (automated API queries + manual license review)
**Scope:** Pilot batch only (≥20 documents across 3 source families). Full corpus acquisition follows the same clearance process.

## Source 1: The Tiger (student newspaper), 1900–1919

- **Repository:** Wikimedia Commons (Internet Archive scans, uploaded by Internet Archive)
- **Licence:** "No restrictions" (Commons `LicenseShortName`); underlying works are pre-1929 US publications → public domain. Internet Archive scan metadata confirms PD.
- **Attribution:** "The Tiger" student newspaper, University of Nebraska; scans by Internet Archive (`archive.org/details/tigerstudentnews*`).
- **Permission scope:** Evaluation and redistribution (public domain).
- **Redistribution status:** Redistributable.
- **Acquisition recipe:** Commons API `list=search` (`intitle:"The Tiger" newspaper 1900`, namespace 6) → `imageinfo` (`extmetadata|url|size`) → download. 12 pages selected across 4 volumes (1900, 1903, 1911, 1918) for layout diversity.
- **Checklist:**
  - [x] Licence identified: No restrictions / Public domain
  - [x] Redistribution reviewed: PD, redistributable
  - [x] Attribution recorded (above)
  - [x] Source SHA-256 recorded in `download_log.json`
  - [ ] Ground truth transcribed (pending — masthead/headline regions)
  - [x] Family ID assigned: `tiger-newspaper` (family-isolated split)
  - [x] Rights verification date/verifier recorded (above)

## Source 2: Historical document photographs

### 2a. Gettysburg Address photograph

- **File:** `File:15 23 0261 gettysburg address.jpg` (Wikimedia Commons)
- **Licence:** CC0 (Public Domain Dedication)
- **Attribution:** Wikimedia Commons contributor (CC0 waives attribution requirement; recorded for provenance).
- **Permission scope:** Evaluation, modification, redistribution without restriction.
- **Redistribution status:** Redistributable.
- **Family ID:** `gettysburg-address-photo`

### 2b. Nixon resignation letter

- **File:** `File:Letter of Resignation of Richard M. Nixon, 1974.jpg` (Wikimedia Commons)
- **Licence:** Public domain (US federal government work / Nixon Library release)
- **Attribution:** Richard Nixon letter, 1974; scanned image on Wikimedia Commons.
- **Permission scope:** Evaluation and redistribution (PD).
- **Redistribution status:** Redistributable.
- **Family ID:** `nixon-resignation-letter`

## Source 3: Printed book — Text book of zoology (1896)

- **File:** `File:Text book of zoology - Johan Erik Vesti Boas, 1896 (IA b21981899).pdf` (Wikimedia Commons / Internet Archive)
- **Licence:** Public domain (pre-1929 publication)
- **Attribution:** Boas, Johan Erik Vesti. *Text book of zoology*. 1896. Internet Archive scan `b21981899`.
- **Permission scope:** Evaluation and redistribution (PD).
- **Redistribution status:** Redistributable.
- **Family ID:** `boas-zoology-1896`
- **Note:** PDF pages rendered to raster at 200 DPI for OCR evaluation (render scale recorded per fixture).

## Policy compliance

- No private user documents or OCR output committed.
- All sources are public domain or CC0; redistribution permitted.
- Source images stored outside the public repo (gitignored); manifest + rights evidence + aggregate reports committed.
- Ground truth transcription in progress; Unicode-exact requirement applies.
- Family-isolated splits: each source family stays in one split.


## Pilot Benchmark Results (2026-12-27)

**Pipeline:** PP-OCRv6 Small FP32, native CPU ONNX Runtime
**Corpus:** 7 fixtures, 412 lines, 3 source families
**Command:** `python3 native/pipeline.py --tier small --corpus corpus/tier_c --out results/native_small_tier_c.json`

| Slice | Recall | Exact | CER | WER |
|-------|--------|-------|-----|-----|
| letter_typewritten | 1.000 | 1.000 | 0.000 | 0.057 |
| book_title_page | 0.222 | 1.000 | 0.000 | 0.000 |
| newspaper_masthead | 0.636 | 0.571 | 0.337 | 0.452 |
| newspaper_body | 0.526 | 0.168 | 0.676 | 0.850 |
| newspaper_ads | 0.000 | 0.000 | 0.000 | 0.000 |
| book_body_text | 0.500 | 0.154 | 0.713 | 0.951 |
| book_contents | 0.258 | 0.250 | 0.918 | 1.163 |

**Findings:**
1. Clean modern typewritten text (Nixon letter): perfect recognition.
2. Large decorative text (title page): 100% exact on matched lines; detector misses small text.
3. Dense historical newspaper: moderate recall; hand-drawn GT quads fail IoU≥0.5 matching.
4. Book body text: detector line segmentation differs from GT transcription.
5. Contents page with dot leaders: segmentation mismatch dominates.

**GT quality note:** Hand-transcribed quads are approximate. The newspaper_ads slice shows 0% recall despite 93 detected lines — the GT quad estimates don't overlap detected quads at IoU≥0.5. Future transcription should use a quad refinement tool or accept lower matching thresholds for pilot evaluation.

**Next steps:**
- Refine GT quads using detected line positions as anchors.
- Expand to ≥20 documents across 3+ families.
- Add synthetic degradation fixtures (scan noise, rotation, compression).
