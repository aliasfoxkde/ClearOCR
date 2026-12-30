// Deterministic text-cleanup rules for review normalization (P12-005).
//
// Invariants:
// - Raw OCR text (`rawText`) is never mutated by any rule. Normalization only
//   produces a *projection* the user explicitly applies to `currentText`.
// - Every rule is language-safe and non-destructive: it never invents or
//   removes semantic content, only folds representation artifacts.
// - The ruleset is versioned so a stored normalization record can be
//   interpreted (or re-run) against the same rule definitions.

export type NormalizationRuleId = "unicode-nfkc" | "line-endings" | "whitespace" | "zero-width";

export type NormalizationRule = {
  id: NormalizationRuleId;
  label: string;
  description: string;
  apply: (text: string) => string;
};

// Bump when rule semantics change. Stored alongside applied normalizations.
export const NORMALIZATION_RULESET_VERSION = 1;

export const NORMALIZATION_RULES: readonly NormalizationRule[] = [
  {
    id: "unicode-nfkc",
    label: "Unicode compatibility (NFKC)",
    description: "Fold ligatures and compatibility characters (e.g. \u{FB01} \u2192 fi, full-width \u2192 half-width).",
    apply: (text) => text.normalize("NFKC"),
  },
  {
    id: "line-endings",
    label: "Line endings",
    description: "Normalize CRLF and lone CR to LF.",
    apply: (text) => text.replace(/\r\n?/g, "\n"),
  },
  {
    id: "whitespace",
    label: "Whitespace",
    description: "Collapse runs of spaces/tabs to one space and trim each line.",
    apply: (text) =>
      text
        .split("\n")
        .map((line) => line.replace(/[ \t]+/g, " ").trim())
        .join("\n")
        .trim(),
  },
  {
    id: "zero-width",
    label: "Zero-width characters",
    description: "Remove zero-width space and BOM artifacts. Keeps ZWNJ/ZWJ, which are meaningful in some scripts.",
    apply: (text) => text.replace(/[\u200B\uFEFF]/g, ""),
  },
];

export type DictionaryEntry = { from: string; to: string };

const DICTIONARY_TEXT_KEY = "clearocr.normalization.dictionary.v1";
const DICTIONARY_ENABLED_KEY = "clearocr.normalization.dictionary.enabled.v1";

// Parse a user dictionary: one `from -> to` (or tab-separated) pair per line.
// Blank lines and `#` comments are ignored. Malformed lines are skipped so a
// typo never blocks the rest of the dictionary.
export function parseDictionary(text: string): DictionaryEntry[] {
  const entries: DictionaryEntry[] = [];
  for (const rawLine of text.split("\n")) {
    const line = rawLine.trim();
    if (!line || line.startsWith("#")) continue;
    const parts = line.split(/\s*->\s*|\t+/);
    if (parts.length < 2) continue;
    const from = parts[0].trim();
    const to = parts.slice(1).join(" ").trim();
    if (from && to) entries.push({ from, to });
  }
  return entries;
}

export function loadDictionary(): { enabled: boolean; text: string } {
  try {
    return {
      enabled: localStorage.getItem(DICTIONARY_ENABLED_KEY) === "1",
      text: localStorage.getItem(DICTIONARY_TEXT_KEY) ?? "",
    };
  } catch {
    return { enabled: false, text: "" };
  }
}

export function saveDictionary(enabled: boolean, text: string): void {
  try {
    localStorage.setItem(DICTIONARY_ENABLED_KEY, enabled ? "1" : "0");
    localStorage.setItem(DICTIONARY_TEXT_KEY, text);
  } catch {
    // Storage may be unavailable (private mode); normalization still works.
  }
}

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

// Whole-word replacement bounded by non-letter/non-digit characters, so
// "recieve" matches inside "recieve." but not inside "recieves".
function applyDictionary(text: string, entries: DictionaryEntry[]): string {
  let result = text;
  for (const { from, to } of entries) {
    const pattern = new RegExp(`(?<![\\p{L}\\p{N}])${escapeRegExp(from)}(?![\\p{L}\\p{N}])`, "gu");
    // Escape `$` so replacement text is literal, not a $&/$1 pattern.
    result = result.replace(pattern, to.replace(/\$/g, "$$$$"));
  }
  return result;
}

// Stored on a review line once the user applies normalization, so the UI can
// show what was done and a future session can interpret it.
export type NormalizationRecord = {
  rulesetVersion: number;
  rules: NormalizationRuleId[];
  dictionaryApplied: boolean;
  appliedAt: string;
};

export type RulePreview = {
  id: NormalizationRuleId;
  label: string;
  before: string;
  after: string;
  changed: boolean;
};

export type NormalizationResult = {
  text: string;
  appliedRules: NormalizationRuleId[];
  dictionaryApplied: boolean;
  previews: RulePreview[];
};

// Apply the selected rules in order, then the dictionary if provided. Returns
// the normalized text plus a per-rule before/after preview so the UI can show
// exactly what will change before the user commits.
export function normalizeText(
  text: string,
  ruleIds: readonly NormalizationRuleId[],
  dictionary: DictionaryEntry[],
): NormalizationResult {
  let current = text;
  const previews: RulePreview[] = [];
  const appliedRules: NormalizationRuleId[] = [];
  for (const rule of NORMALIZATION_RULES) {
    if (!ruleIds.includes(rule.id)) continue;
    const before = current;
    const after = rule.apply(before);
    if (after !== before) appliedRules.push(rule.id);
    previews.push({ id: rule.id, label: rule.label, before, after, changed: after !== before });
    current = after;
  }
  let dictionaryApplied = false;
  if (dictionary.length > 0) {
    const after = applyDictionary(current, dictionary);
    dictionaryApplied = after !== current;
    current = after;
  }
  return { text: current, appliedRules, dictionaryApplied, previews };
}