# Agent Instructions

- Read README, ROADMAP, and relevant docs before implementation.
- Keep the first path deterministic and non-neural. Do not disguise Tesseract or a neural recognizer as the classical path.
- Initial recognition scope is constrained clean printed Latin; expose uncertainty and fallback rather than silently guessing.
- OCRia-nano is optional fallback. Do not download weights during ordinary tests.
- Never commit model binaries, private documents, or unlicensed datasets.
- Every performance/accuracy claim must include command, corpus version, hardware, runtime, and commit.
- Prefer a working narrow feature over speculative abstractions.
- Keep CLI, HTTP, MCP, and UI concerns out of core OCR logic.
- Update roadmap and tests with each completed task.
