// P12-009 native-storage decision benchmark: in-memory inverted index (the
// web implementation, web/app/features/history-search.ts) vs SQLite FTS5
// (node:sqlite, the candidate native engine).
//
// Both engines receive the same deterministic synthetic corpus. Timings are
// wall-clock milliseconds on this machine; the corpus and query set are fixed
// so runs are comparable, not portable.
//
// Run: node benchmark.mjs [--docs 1500] [--queries 100] [--json out.json]

import { DatabaseSync } from "node:sqlite";
import { writeFileSync } from "node:fs";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import {
  buildHistoryIndex,
  searchHistory,
  tokenize,
} from "../../web/app/features/history-search.ts";

const here = dirname(fileURLToPath(import.meta.url));

// --- CLI -------------------------------------------------------------------
const args = process.argv.slice(2);
function argValue(name, fallback) {
  const i = args.indexOf(`--${name}`);
  return i >= 0 && args[i + 1] ? Number(args[i + 1]) : fallback;
}
const DOC_COUNT = argValue("docs", 1500);
const QUERY_ROUNDS = argValue("queries", 100);
const jsonOut = (() => {
  const i = args.indexOf("--json");
  return i >= 0 && args[i + 1] ? resolve(args[i + 1]) : null;
})();

// --- Deterministic corpus ---------------------------------------------------
// mulberry32: small, fast, fully deterministic PRNG.
function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const VOCAB = [
  "revenue", "quarterly", "report", "expenses", "budget", "invoice", "payment",
  "customer", "contract", "delivery", "schedule", "inventory", "warehouse",
  "shipping", "receipt", "ledger", "audit", "compliance", "forecast", "margin",
  "headcount", "onboarding", "retention", "churn", "pipeline", "proposal",
  "statement", "summary", "analysis", "review", "approval", "signature",
  "deadline", "milestone", "vendor", "procurement", "discount", "tax",
  "currency", "exchange", "transfer", "balance", "asset", "liability",
  "equity", "dividend", "payroll", "benefit", "insurance", "warranty",
];
const CATEGORIES = ["Report", "Invoice", "Contract", "Note", "Receipt"];
const TAG_POOL = ["finance", "q1", "q2", "q3", "q4", "urgent", "draft", "signed", "internal", "external"];

function makeCorpus(docCount) {
  const rand = mulberry32(0xc1a0e0);
  const entries = [];
  const baseDay = Date.UTC(2026, 0, 1);
  for (let d = 0; d < docCount; d += 1) {
    const documentId = `doc-${String(d).padStart(5, "0")}`;
    const category = CATEGORIES[d % CATEGORIES.length];
    const titleWords = 2 + Math.floor(rand() * 3);
    const title = Array.from({ length: titleWords }, () => VOCAB[Math.floor(rand() * VOCAB.length)])
      .map((w) => w[0].toUpperCase() + w.slice(1))
      .join(" ");
    const tagCount = Math.floor(rand() * 4);
    const tags = Array.from({ length: tagCount }, () => TAG_POOL[Math.floor(rand() * TAG_POOL.length)]);
    const revisionCount = 1 + Math.floor(rand() * 3);
    for (let r = 0; r < revisionCount; r += 1) {
      const lineCount = 20 + Math.floor(rand() * 40);
      const lines = [];
      for (let l = 0; l < lineCount; l += 1) {
        const wordCount = 6 + Math.floor(rand() * 9);
        lines.push(
          Array.from({ length: wordCount }, () => VOCAB[Math.floor(rand() * VOCAB.length)]).join(" "),
        );
      }
      const markdown = `# ${title}\n\n${lines.join("\n")}`;
      const savedAt = new Date(baseDay + Math.floor(rand() * 330) * 86_400_000).toISOString();
      entries.push({
        documentId,
        revisionId: r === 0 ? null : `rev-${d}-${r}`,
        isCurrent: r === 0,
        title: r === 0 ? title : `${title} (v${r})`,
        category,
        tags,
        sourceFilename: d % 3 === 0 ? `scan-${d}.pdf` : null,
        markdown,
        savedAt,
      });
    }
  }
  return entries;
}

// --- Timing helpers ----------------------------------------------------------
function timeIt(fn) {
  const start = performance.now();
  fn();
  return performance.now() - start;
}

function stats(samples) {
  const sorted = [...samples].sort((a, b) => a - b);
  const mean = sorted.reduce((s, v) => s + v, 0) / sorted.length;
  return {
    meanMs: Number(mean.toFixed(3)),
    medianMs: Number(sorted[Math.floor(sorted.length / 2)].toFixed(3)),
    p95Ms: Number(sorted[Math.floor(sorted.length * 0.95)].toFixed(3)),
    minMs: Number(sorted[0].toFixed(3)),
    maxMs: Number(sorted[sorted.length - 1].toFixed(3)),
  };
}

// --- Query set (identical token shapes for both engines) ----------------------
function querySet() {
  const common = VOCAB.slice(0, 12);
  return [
    { name: "single-common", query: common[0], filters: {} },
    { name: "single-rare", query: "warranty", filters: {} },
    { name: "two-token-and", query: `${common[0]} ${common[1]}`, filters: {} },
    { name: "three-token-and", query: `${common[2]} ${common[3]} ${common[4]}`, filters: {} },
    { name: "filtered-category", query: common[0], filters: { category: "Report" } },
    { name: "filtered-tag", query: common[1], filters: { tag: "finance" } },
    { name: "no-match", query: "zzznotaword", filters: {} },
  ];
}

// --- Engine 1: in-memory inverted index (web implementation) ------------------
function runInMemory(entries, queries) {
  const buildMs = timeIt(() => buildHistoryIndex(entries));
  const index = buildHistoryIndex(entries);
  const perQuery = {};
  for (const q of queries) {
    const samples = [];
    for (let i = 0; i < QUERY_ROUNDS; i += 1) {
      samples.push(timeIt(() => searchHistory(index, q.query, q.filters)));
    }
    perQuery[q.name] = stats(samples);
  }
  // Rough footprint: serialized entries + postings token count.
  let postingsTokens = 0;
  for (const byToken of index.postings.values()) postingsTokens += byToken.size;
  return { buildMs: Number(buildMs.toFixed(3)), perQuery, postingsTokens, entryCount: index.entries.size };
}

// --- Engine 2: SQLite FTS5 (node:sqlite) ---------------------------------------
function runFts5(entries, queries) {
  const db = new DatabaseSync(":memory:");
  db.exec(`
    CREATE VIRTUAL TABLE history_fts USING fts5(
      document_id UNINDEXED,
      revision_id UNINDEXED,
      is_current UNINDEXED,
      title,
      category,
      tags,
      source_filename UNINDEXED,
      markdown,
      saved_at UNINDEXED,
      tokenize = 'unicode61'
    );
  `);
  const insert = db.prepare(`
    INSERT INTO history_fts (
      document_id, revision_id, is_current, title, category, tags,
      source_filename, markdown, saved_at
    ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
  `);
  const buildMs = timeIt(() => {
    db.exec("BEGIN");
    for (const e of entries) {
      insert.run(
        e.documentId,
        e.revisionId ?? "",
        e.isCurrent ? 1 : 0,
        e.title,
        e.category,
        e.tags.join(" "),
        e.sourceFilename ?? "",
        e.markdown,
        e.savedAt,
      );
    }
    db.exec("COMMIT");
  });
  const perQuery = {};
  for (const q of queries) {
    // FTS5 MATCH with AND semantics; filters applied as column predicates.
    const tokens = [...new Set(tokenize(q.query))];
    const match = tokens.map((t) => `"${t}"`).join(" AND ");
    const where = [];
    const params = [];
    if (match) { where.push("history_fts MATCH ?"); params.push(match); }
    if (q.filters.category) { where.push("category = ?"); params.push(q.filters.category); }
    if (q.filters.tag) { where.push("tags LIKE ?"); params.push(`%${q.filters.tag}%`); }
    // Column 7 is markdown; snippet() gives the FTS5-side equivalent of the
    // web index's locator excerpts.
    const sql = `SELECT document_id, revision_id, title, category, tags, saved_at,
       snippet(history_fts, 7, '<b>', '</b>', '…', 12) AS excerpt,
       bm25(history_fts) AS score
     FROM history_fts ${where.length ? `WHERE ${where.join(" AND ")}` : ""}
     ORDER BY score LIMIT 500`;
    const stmt = db.prepare(sql);
    const samples = [];
    for (let i = 0; i < QUERY_ROUNDS; i += 1) {
      samples.push(timeIt(() => stmt.all(...params)));
    }
    perQuery[q.name] = stats(samples);
  }
  const pageCount = db.prepare("PRAGMA page_count").get();
  const pageSize = db.prepare("PRAGMA page_size").get();
  db.close();
  return {
    buildMs: Number(buildMs.toFixed(3)),
    perQuery,
    dbBytes: Number(pageCount.page_count) * Number(pageSize.page_size),
    entryCount: entries.length,
  };
}

// --- Main ----------------------------------------------------------------------
const entries = makeCorpus(DOC_COUNT);
const queries = querySet();
console.log(`corpus: ${DOC_COUNT} documents -> ${entries.length} history entries`);
console.log(`query rounds per shape: ${QUERY_ROUNDS}`);

const inMemory = runInMemory(entries, queries);
const fts5 = runFts5(entries, queries);

const report = {
  generatedAt: new Date().toISOString(),
  node: process.version,
  platform: process.platform,
  corpus: { documents: DOC_COUNT, entries: entries.length },
  queryRounds: QUERY_ROUNDS,
  inMemoryIndex: inMemory,
  sqliteFts5: fts5,
};

console.log("\n== index build ==");
console.log(`in-memory inverted index: ${inMemory.buildMs} ms (${inMemory.postingsTokens} token postings)`);
console.log(`sqlite FTS5 insert+index: ${fts5.buildMs} ms (${(fts5.dbBytes / 1024).toFixed(0)} KiB db)`);

console.log("\n== query latency (mean / median / p95, ms) ==");
for (const q of queries) {
  const a = inMemory.perQuery[q.name];
  const b = fts5.perQuery[q.name];
  console.log(
    `${q.name.padEnd(18)} in-memory ${String(a.meanMs).padStart(8)} / ${String(a.medianMs).padStart(8)} / ${String(a.p95Ms).padStart(8)}` +
    `   fts5 ${String(b.meanMs).padStart(8)} / ${String(b.medianMs).padStart(8)} / ${String(b.p95Ms).padStart(8)}`,
  );
}

if (jsonOut) {
  writeFileSync(jsonOut, `${JSON.stringify(report, null, 2)}\n`);
  console.log(`\nwrote ${jsonOut}`);
} else {
  writeFileSync(resolve(here, "results.json"), `${JSON.stringify(report, null, 2)}\n`);
  console.log(`\nwrote ${resolve(here, "results.json")}`);
}