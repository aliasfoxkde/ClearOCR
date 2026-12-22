# Third-Party and Model Licensing

This is an engineering checklist, not legal advice.

## Application

Choose the project license before accepting contributions. Review dependency compatibility and contributor expectations before selecting MIT, Apache-2.0, or another license.

## OCRia-nano

OCRia-nano weights are distributed under a modified OpenRAIL license, not a standard permissive software license. Pin the exact version and license text. Before redistributing weights or derivatives, review use restrictions, derivative obligations, attribution, and redistribution terms.

Keep model weights separate from application source and release binaries. Prefer opt-in model download with pinned hashes and visible license notices. A free, open-source utility is not automatically a competing hosted OCR service, but classification depends on actual functionality, use, and offering. Seek written clarification from the publisher if the intended distribution is ambiguous.

## Other components

Track licenses for image codecs, image-processing crates, inference runtimes, fonts, dictionaries, language data, and evaluation corpora. Maintain `THIRD_PARTY_NOTICES.md` and an SBOM for releases. Do not commit weights or corpus samples until redistribution rights are confirmed.
