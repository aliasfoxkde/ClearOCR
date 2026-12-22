# P8 — Security, Packaging, and Release

## REL-001 — Platform support matrix
- Priority: P1 · Complexity: M · Dependencies: WS-003
- Define exact targets and CI runners for Linux, Windows and macOS; treat iOS/Android as separate validation targets.
- Acceptance: clean build/test evidence for each claimed target.

## REL-002 — Security and robustness
- Priority: P0 · Complexity: L · Dependencies: IMG-002, API-003
- Add fuzz targets for decoders/parsers; resource limits; dependency audit; secret scan; API local-origin threat model.
- Acceptance: no known critical/high unmitigated issue; fuzz smoke and regression corpus retained.

## REL-003 — Dependency and artifact licensing
- Priority: P0 · Complexity: M · Dependencies: FND-002, MOD-001
- Generate dependency license inventory and SBOM; validate model/data/font manifests and release notices.
- Acceptance: all distributed artifacts accounted for.

## REL-004 — Packaging and provenance
- Priority: P1 · Complexity: L · Dependencies: REL-001, REL-003
- Build CLI binaries and web assets; checksum/sign artifacts; record source commit, toolchain and build workflow.
- Acceptance: clean-machine installation tests and verifiable provenance.

## REL-005 — Release candidate QA
- Priority: P1 · Complexity: L · Dependencies: all prior phases
- Run golden corpus, security, compatibility, accessibility, offline, installation and documentation checks.
- Acceptance: exact release SHA passes gates; known limitations and rollback path documented.
