# Reference Projects and Engineering Practices

Reviewed repository patterns from the owner's public projects:

- **FireCraft:** documentation navigation map, separate planning/tasks/history/audits/research directories, atomic task catalogs, dated evidence audits, and root task quick-reference.
- **Amortyx:** comprehensive community health files, security/contribution guidance, structured issue forms, PR template, CODEOWNERS, Dependabot and CI discipline.
- **Profile repository:** README as a progressive overview with curated navigation, concise top-level identity and deeper linked material.

Adopt the structural patterns, not unnecessary complexity. ClearOCR should not copy Amortyx's large workflow inventory, release automation, or multi-crate architecture before the actual codebase requires it. Begin with a minimal workspace and add automation when it protects a real invariant.

External practices:
- GitHub recommends issue/PR templates to standardize contributor context and review: https://docs.github.com/en/pull-requests/reference/managing-and-standardizing-pull-requests
- ONNX Runtime Web documents WASM and GPU execution providers and their browser-specific support: https://onnxruntime.ai/docs/tutorials/web/
- OCR-D recommends representative ground truth and separate analysis of layout and recognition errors: https://github.com/OCR-D/spec/blob/master/ocrd_eval.md
