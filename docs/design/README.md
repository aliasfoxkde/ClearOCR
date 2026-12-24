# ClearOCR product design references

- [Product UI reference](clearocr-product-reference.svg) — desktop workspace and mobile layout concept.
- [PDF workflow architecture reference](clearocr-pdf-workflow.svg) — browser/native PDF adapters, shared page orchestration, OCR engines and exports.
- [Application product specification](../planning/APP_PRODUCT_SPEC.md) — workflows, features, result contract and product boundaries.
- [UX and interaction specification](../planning/APP_UX_AND_INTERACTION.md) — screen map, states, editing, keyboard and accessibility.
- [PWA and platform architecture](../planning/PWA_AND_PLATFORM_ARCHITECTURE.md) — offline behavior, local storage, PDF adapters, WASM, desktop packaging and release targets.
- [Release preparation plan](../planning/RELEASE_PREPARATION_PLAN.md) — phased implementation and acceptance gates.

## Design direction

Retain the ClearOCR identity: charcoal surfaces, restrained borders, clear typography and a focused lime accent. The product should feel like a professional document utility, not a marketing dashboard. The reference is directional; semantic responsive components and the interaction spec are authoritative.

Use explicit capability labels: **Available**, **Experimental**, **Planned**, and **Unavailable**. The current `/app/` route is the responsive TypeScript/Vite shell; it does not execute OCR or import PDFs.
