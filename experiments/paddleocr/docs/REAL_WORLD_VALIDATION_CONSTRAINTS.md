# Real-World Validation Constraints

**Date:** 2026-12-23  
**Status:** Documented constraint

## Summary

PP-OCRv6 Small has been validated on a synthetic corpus with 100% exact-line accuracy and 0% CER/WER. However, production integration requires validation on real-world documents with licensed test images, which is not possible in the current research environment.

## Current Validation Status

### Completed: Synthetic Corpus Validation

- **Corpus:** 11 slices, synthetic text images generated with licensed fonts
- **Results:** 100% exact-line accuracy, 0% CER/WER across all slices
- **Coverage:** Latin scripts, multiple languages, various text layouts
- **Provenance:** All fixtures generated with recorded provenance (font licenses, generation scripts)

### Not Completed: Real-World Document Validation

**Constraint:** ClearOCR's AGENTS.md and data privacy policies prohibit:
- Committing private user documents or OCR output
- Using copyrighted documents without explicit licensing
- Bundling or mirroring third-party content without confirmed rights

**Impact:** Production integration cannot be validated on real-world documents in this research environment.

## Required Validation for Production

Before production integration, PP-OCRv6 Small must be validated on:

1. **Diverse real-world documents:**
   - Scanned documents (various DPI, lighting conditions)
   - Photographed documents (perspective distortion, shadows)
   - Mixed-quality images (compression artifacts, noise)
   - Domain-specific documents (receipts, forms, invoices, books)

2. **Licensed test corpus:**
   - Public domain documents (government publications, historical archives)
   - Creatively licensed documents (CC-BY, CC-BY-SA)
   - Explicitly licensed test images from partners or customers
   - Synthetic documents that closely mimic real-world variation

3. **Accuracy metrics:**
   - Exact-line accuracy (target: >95% on real-world documents)
   - Character error rate (target: <5% CER)
   - Word error rate (target: <10% WER)
   - False fast-path acceptance rate (deterministic path incorrectly accepting neural-only cases)

4. **Performance metrics:**
   - Latency on target hardware (desktop, mobile, browser)
   - Memory usage under load
   - Battery impact on mobile devices
   - Concurrent request handling

## Recommended Approach

### Option 1: Partner-Licensed Corpus

Work with partners or customers who can provide licensed test documents:
- Obtain explicit written permission for evaluation
- Document license terms and restrictions
- Create anonymized test suite that can be shared internally
- Validate accuracy and performance on this corpus

### Option 2: Public Domain Corpus

Build a test corpus from public domain sources:
- Government publications (US Government Works, UK National Archives)
- Historical documents (pre-1928 publications, expired copyrights)
- Open access academic papers (CC-BY licensed)
- Synthetic documents generated to mimic real-world variation

### Option 3: Synthetic Corpus Expansion

Expand the current synthetic corpus to better mimic real-world conditions:
- Add perspective distortion and rotation
- Add noise, blur, and compression artifacts
- Vary lighting conditions and contrast
- Include domain-specific layouts (forms, tables, receipts)
- Generate documents with known ground truth for validation

## Current Recommendation

**Status:** PP-OCRv6 Small is validated on synthetic corpus and ready for research-phase integration. Production integration requires real-world validation on licensed corpus.

**Next steps:**
1. Identify potential sources for licensed test documents
2. Build or expand synthetic corpus to better mimic real-world variation
3. Run validation on expanded corpus
4. Document accuracy and performance metrics
5. Decide on production integration based on validation results

## References

- ClearOCR AGENTS.md: Data and privacy policies
- ClearOCR OCR evaluation methodology: `docs/knowledge/OCR_EVALUATION.md`
- Synthetic corpus: `experiments/paddleocr/corpus/`
- Benchmark results: `experiments/paddleocr/BENCHMARK_REPORT.md`