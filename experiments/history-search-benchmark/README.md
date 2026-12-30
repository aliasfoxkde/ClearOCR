# History search benchmark — IndexedDB/in-memory index vs SQLite FTS5

P12-009 native-storage decision. The web history search uses an in-memory
inverted index (`web/app/features/history-search.ts`) over records persisted in
IndexedDB. The task requires benchmarking that approach against SQLite FTS5
before a native storage engine is committed.

## What was measured

`benchmark.mjs` builds one deterministic synthetic corpus (mulberry32 PRNG,
fixed seed) and times both engines on identical query shapes:

- **Corpus:** 1,500 documents → 2,962 history entries (current + revisions),
  20–60 markdown lines each, 50-word vocabulary, 5 categories, 10 tags.
- **Engine A (web):** `buildHistoryIndex` + `searchHistory` imported directly
  from the shipped module (Node 24 type-stripping, same pattern as
  `experiments/searchable-pdf-visual`).
- **Engine B (native candidate):** `node:sqlite` `DatabaseSync` with an FTS5
  virtual table (`unicode61` tokenizer), same rows, `MATCH` + `bm25()` +
  `snippet()` queries with equivalent category/tag filters.
- **Queries:** single common token, single rare token, two- and three-token
  AND, category filter, tag filter, no-match. 100 rounds each; mean/median/p95
  reported.

Run: `node benchmark.mjs [--docs N] [--queries N] [--json path]`
(writes `results.json` next to the script).

## Results (2026-12-30, this workstation, Node v24.16.0)

| Metric | In-memory index | SQLite FTS5 |
| --- | --- | --- |
| Index build (2,962 entries) | 977.8 ms | 96.8 ms |
| Stored size | ~154k token postings (heap) | 14,452 KiB db file |
| single-common query | 18.6 / 11.7 / 22.0 ms | 40.0 / 39.5 / 45.0 ms |
| single-rare query | 12.7 / 12.0 / 20.3 ms | 42.9 / 42.8 / 49.1 ms |
| two-token AND | 24.4 / 19.3 / 27.7 ms | 48.4 / 47.9 / 54.1 ms |
| three-token AND | 25.2 / 24.1 / 31.2 ms | 60.5 / 59.3 / 68.2 ms |
| category filter | 2.6 / 2.4 / 3.2 ms | 24.1 / 23.3 / 35.1 ms |
| tag filter | 7.4 / 2.9 / 4.8 ms | 18.8 / 17.2 / 24.6 ms |
| no-match | 0.08 ms | 0.007 ms |

(mean / median / p95, ms)

## Interpretation

- **Query latency:** the in-memory Map-based index is 2–10x faster at query
  time. FTS5 pays for index traversal, `bm25()` ranking and `snippet()`
  extraction per row; at this corpus size that overhead dominates.
- **Build cost:** the in-memory index rebuilds from scratch (978 ms) because
  it precomputes per-token snippets; FTS5 builds its index once at insert
  (97 ms) and persists it. The web app must therefore cache the built index
  across queries instead of rebuilding per keystroke (see
  `document-manager.ts` index cache).
- **Scale:** both engines are far inside interactive budgets for realistic
  local-history corpora (hundreds of documents). FTS5's advantages (persistence,
  crash safety, ranked retrieval at large scale) only matter beyond ~10k
  entries, which local document history does not reach in practice.

## Decision

**Do not commit to SQLite/FTS5 for native history storage yet.** Keep the
shared in-memory inverted-index algorithm (one implementation, web and native
adapters) over persisted records:

- It is 2–10x faster at query time for the corpus sizes that matter.
- It avoids a new native dependency (`rusqlite`/FTS5) and a second search
  implementation to keep in sync.
- The build-cost weakness is addressed by caching the index per refresh, not
  by changing engines.

Revisit FTS5 (or a persisted native index) only if a real corpus exceeds
~10k entries or native startup cost becomes measurable; record the trigger
threshold here so the decision is falsifiable.

## Reproducibility

- Commit: see `git rev-parse HEAD` at run time; script and corpus are
  deterministic (fixed PRNG seed, fixed vocabulary).
- Environment: Node v24.16.0, linux x64, this workstation.
- Command: `node benchmark.mjs` (defaults: 1500 docs, 100 query rounds).
- Raw output: `results.json`.