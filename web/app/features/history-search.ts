// Deterministic local history search: inverted index, filters, source locators
// and a versioned JSON export. Pure module — no DOM, no storage access.
//
// P12-009: search results locate the original document/revision/line so a hit
// can be jumped to or restored; deletion of a result removes only the
// ClearOCR-derived record, never an external source file.

export const HISTORY_SEARCH_SCHEMA_VERSION = 1;
export const MAX_HISTORY_RESULTS = 500;
const SNIPPET_RADIUS = 48;

export interface HistoryEntry {
  documentId: string;
  /** null for the document's current version. */
  revisionId: string | null;
  isCurrent: boolean;
  title: string;
  category: string;
  tags: string[];
  sourceFilename: string | null;
  markdown: string;
  savedAt: string;
}

export interface HistoryLocator {
  /** 1-based line within the entry markdown; 0 means a metadata match. */
  line: number;
  /** 1-based column of the first match on that line; 0 for metadata matches. */
  column: number;
  field: "content" | "title" | "tag" | "category";
  snippet: string;
}

export interface HistorySearchResult {
  entry: HistoryEntry;
  score: number;
  locators: HistoryLocator[];
}

export interface HistoryFilters {
  category?: string;
  tag?: string;
  /** Inclusive ISO date (yyyy-mm-dd) lower bound on savedAt. */
  from?: string;
  /** Inclusive ISO date (yyyy-mm-dd) upper bound on savedAt. */
  to?: string;
  documentId?: string;
}

interface ContentHit {
  line: number;
  column: number;
  snippet: string;
}

interface Postings {
  title: number;
  tags: number;
  category: number;
  content: ContentHit[];
}

export interface HistoryIndex {
  entries: Map<string, HistoryEntry>;
  /** token -> entryKey -> postings */
  postings: Map<string, Map<string, Postings>>;
}

export function entryKey(entry: HistoryEntry): string {
  return `${entry.documentId}\u0000${entry.revisionId ?? ""}`;
}

export function tokenize(text: string): string[] {
  return text
    .toLocaleLowerCase()
    .split(/[^\p{L}\p{N}_]+/u)
    .filter((token) => token.length > 0);
}

function unique(tokens: string[]): string[] {
  return [...new Set(tokens)];
}

function snippetFor(line: string, column: number, tokenLength: number): string {
  const start = Math.max(0, column - 1 - SNIPPET_RADIUS);
  const end = Math.min(line.length, column - 1 + tokenLength + SNIPPET_RADIUS);
  const prefix = start > 0 ? "…" : "";
  const suffix = end < line.length ? "…" : "";
  return `${prefix}${line.slice(start, end)}${suffix}`;
}

export function buildHistoryIndex(entries: readonly HistoryEntry[]): HistoryIndex {
  const index: HistoryIndex = { entries: new Map(), postings: new Map() };
  for (const entry of entries) {
    const key = entryKey(entry);
    index.entries.set(key, entry);
    const add = (token: string, apply: (postings: Postings) => void) => {
      let byToken = index.postings.get(token);
      if (!byToken) {
        byToken = new Map();
        index.postings.set(token, byToken);
      }
      let postings = byToken.get(key);
      if (!postings) {
        postings = { title: 0, tags: 0, category: 0, content: [] };
        byToken.set(key, postings);
      }
      apply(postings);
    };
    for (const token of unique(tokenize(entry.title))) add(token, (p) => { p.title += 1; });
    for (const tag of entry.tags) {
      for (const token of unique(tokenize(tag))) add(token, (p) => { p.tags += 1; });
    }
    for (const token of unique(tokenize(entry.category))) add(token, (p) => { p.category += 1; });
    const lines = entry.markdown.split("\n");
    lines.forEach((line, lineIndex) => {
      const lowered = line.toLocaleLowerCase();
      const seenOnLine = new Set<string>();
      for (const token of unique(tokenize(line))) {
        if (seenOnLine.has(token)) continue;
        seenOnLine.add(token);
        const column = lowered.indexOf(token) + 1;
        add(token, (p) => {
          p.content.push({
            line: lineIndex + 1,
            column: column > 0 ? column : 1,
            snippet: snippetFor(line, column > 0 ? column : 1, token.length),
          });
        });
      }
    });
  }
  return index;
}

function passesFilters(entry: HistoryEntry, filters: HistoryFilters): boolean {
  if (filters.category && entry.category !== filters.category) return false;
  if (filters.tag) {
    const wanted = filters.tag.trim().toLocaleLowerCase();
    if (wanted && !entry.tags.some((tag) => tag.toLocaleLowerCase() === wanted)) return false;
  }
  if (filters.documentId && entry.documentId !== filters.documentId) return false;
  const day = entry.savedAt.slice(0, 10);
  if (filters.from && day < filters.from) return false;
  if (filters.to && day > filters.to) return false;
  return true;
}

export function searchHistory(
  index: HistoryIndex,
  query: string,
  filters: HistoryFilters = {},
): HistorySearchResult[] {
  const candidates = [...index.entries.values()].filter((entry) => passesFilters(entry, filters));
  const tokens = unique(tokenize(query));
  if (!tokens.length) {
    return candidates
      .sort((left, right) => right.savedAt.localeCompare(left.savedAt) || entryKey(left).localeCompare(entryKey(right)))
      .slice(0, MAX_HISTORY_RESULTS)
      .map((entry) => ({ entry, score: 0, locators: [] }));
  }

  // AND semantics: every query token must match somewhere in the entry.
  let matching: Set<string> | null = null;
  for (const token of tokens) {
    const byToken = index.postings.get(token);
    const hits = new Set<string>(byToken ? [...byToken.keys()] : []);
    matching = matching === null ? hits : new Set([...matching].filter((key: string) => hits.has(key)));
    if (!matching.size) break;
  }
  if (!matching?.size) return [];

  const results: HistorySearchResult[] = [];
  for (const key of matching) {
    const entry = index.entries.get(key);
    if (!entry || !passesFilters(entry, filters)) continue;
    let score = 0;
    const locators: HistoryLocator[] = [];
    const seenLocators = new Set<string>();
    for (const token of tokens) {
      const postings = index.postings.get(token)?.get(key);
      if (!postings) continue;
      score += postings.title * 8 + postings.tags * 5 + postings.category * 3;
      if (postings.title) locators.push({ line: 0, column: 0, field: "title", snippet: entry.title });
      if (postings.tags) locators.push({ line: 0, column: 0, field: "tag", snippet: entry.tags.join(", ") });
      if (postings.category) locators.push({ line: 0, column: 0, field: "category", snippet: entry.category });
      score += Math.min(postings.content.length, 5) * 2;
      for (const hit of postings.content) {
        const locatorKey = `${hit.line}:${hit.column}`;
        if (seenLocators.has(locatorKey)) continue;
        seenLocators.add(locatorKey);
        locators.push({ line: hit.line, column: hit.column, field: "content", snippet: hit.snippet });
      }
    }
    results.push({ entry, score, locators });
  }
  results.sort((left, right) =>
    right.score - left.score
    || right.entry.savedAt.localeCompare(left.entry.savedAt)
    || entryKey(left.entry).localeCompare(entryKey(right.entry)),
  );
  return results.slice(0, MAX_HISTORY_RESULTS);
}

export interface HistoryExport {
  schemaVersion: number;
  exportedAt: string;
  query: string;
  filters: HistoryFilters;
  resultCount: number;
  results: Array<{
    documentId: string;
    revisionId: string | null;
    isCurrent: boolean;
    title: string;
    category: string;
    tags: string[];
    sourceFilename: string | null;
    savedAt: string;
    score: number;
    locators: HistoryLocator[];
  }>;
}

export function exportHistoryResults(
  results: readonly HistorySearchResult[],
  query: string,
  filters: HistoryFilters,
  exportedAt: string = new Date().toISOString(),
): string {
  const payload: HistoryExport = {
    schemaVersion: HISTORY_SEARCH_SCHEMA_VERSION,
    exportedAt,
    query,
    filters,
    resultCount: results.length,
    results: results.map(({ entry, score, locators }) => ({
      documentId: entry.documentId,
      revisionId: entry.revisionId,
      isCurrent: entry.isCurrent,
      title: entry.title,
      category: entry.category,
      tags: entry.tags,
      sourceFilename: entry.sourceFilename,
      savedAt: entry.savedAt,
      score,
      locators,
    })),
  };
  return JSON.stringify(payload, null, 2);
}
