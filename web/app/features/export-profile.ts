// P12-008: portable, versioned export profiles.
//
// An export profile is a small JSON document that captures a reusable export
// configuration: which format to produce, which review scope to draw from, a
// filename template, and how to behave when two exports would collide. The
// schema is deliberately conservative so the same profile can be consumed by
// the Web app today and by the native CLI when profile execution lands (P12-010
// / P13-008) without a format change.
//
// This module is pure: it performs no DOM or I/O work. Validation, version
// handling, filename templating and sanitization are all deterministic and
// side-effect free so they can be reasoned about (and tested) in isolation.

export const EXPORT_PROFILE_SCHEMA = "clearocr.export-profile";
export const EXPORT_PROFILE_VERSION = 1;

export type ExportTarget = "txt" | "markdown" | "json" | "searchable-pdf";
export type ExportScopeKind = "all" | "selected" | "page";
export type CollisionBehavior = "rename" | "overwrite" | "skip";

export const EXPORT_TARGETS: readonly ExportTarget[] = ["txt", "markdown", "json", "searchable-pdf"];
export const EXPORT_SCOPE_KINDS: readonly ExportScopeKind[] = ["all", "selected", "page"];
export const COLLISION_BEHAVIORS: readonly CollisionBehavior[] = ["rename", "overwrite", "skip"];

export type ExportProfile = {
  profile_schema: typeof EXPORT_PROFILE_SCHEMA;
  profile_version: number;
  name: string;
  target: ExportTarget;
  scope: ExportScopeKind;
  filename: { template: string };
  collision: CollisionBehavior;
};

// The default profile mirrors the historical hard-coded export behaviour so
// loading no profile at all keeps producing the same filenames as before.
export const DEFAULT_PROFILE: ExportProfile = {
  profile_schema: EXPORT_PROFILE_SCHEMA,
  profile_version: EXPORT_PROFILE_VERSION,
  name: "Default",
  target: "txt",
  scope: "all",
  filename: { template: "clearocr-results" },
  collision: "rename",
};

export type ProfileParseResult =
  | { ok: true; profile: ExportProfile }
  | { ok: false; error: string };

// Canonical boundary guard for this module: a plain, non-null, non-array
// object. Fields stay `unknown` and are validated individually below.
function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function oneOf<T extends string>(value: unknown, allowed: readonly T[]): value is T {
  return typeof value === "string" && (allowed as readonly string[]).includes(value);
}

// Version handling. Only the current version is understood; any other version
// is rejected with an explicit error rather than silently coerced. When a
// second version ships, a migrate function is added here and the rejection
// branch narrows to genuinely-unknown versions.
function migrateProfile(raw: Record<string, unknown>): ExportProfile | string {
  const version = raw.profile_version;
  if (version !== EXPORT_PROFILE_VERSION) {
    return `Unsupported export profile version ${JSON.stringify(version)}; this build understands version ${EXPORT_PROFILE_VERSION}.`;
  }

  if (raw.profile_schema !== EXPORT_PROFILE_SCHEMA) {
    return `Not a ClearOCR export profile (expected schema "${EXPORT_PROFILE_SCHEMA}").`;
  }

  const { name, target, scope, filename, collision } = raw;

  if (name !== undefined && typeof name !== "string") {
    return "Export profile field \"name\" must be a string.";
  }
  if (!oneOf(target, EXPORT_TARGETS)) {
    return `Export profile field "target" must be one of: ${EXPORT_TARGETS.join(", ")}.`;
  }
  if (!oneOf(scope, EXPORT_SCOPE_KINDS)) {
    return `Export profile field "scope" must be one of: ${EXPORT_SCOPE_KINDS.join(", ")}.`;
  }
  if (!isPlainObject(filename) || typeof filename.template !== "string") {
    return "Export profile field \"filename\" must be an object with a string \"template\".";
  }
  if (!oneOf(collision, COLLISION_BEHAVIORS)) {
    return `Export profile field "collision" must be one of: ${COLLISION_BEHAVIORS.join(", ")}.`;
  }

  return {
    profile_schema: EXPORT_PROFILE_SCHEMA,
    profile_version: EXPORT_PROFILE_VERSION,
    name: typeof name === "string" && name.trim() ? name.trim() : DEFAULT_PROFILE.name,
    target,
    scope,
    filename: { template: filename.template },
    collision,
  };
}

// Parses untrusted input (e.g. a user-imported file) into a validated profile.
// Never throws; returns a typed error envelope instead.
export function parseExportProfile(input: unknown): ProfileParseResult {
  if (!isPlainObject(input)) {
    return { ok: false, error: "Export profile must be a JSON object." };
  }
  const migrated = migrateProfile(input);
  if (typeof migrated === "string") {
    return { ok: false, error: migrated };
  }
  return { ok: true, profile: migrated };
}

export function serializeExportProfile(profile: ExportProfile): string {
  return JSON.stringify(profile, null, 2);
}

// Filename templating. Supported placeholders:
//   {name}   source document name without extension, or "multiple"
//   {date}   ISO date (YYYY-MM-DD)
//   {time}   ISO time with "-" separators (HH-MM-SS)
//   {engine} recognition engine id
//   {scope}  export scope kind
//   {count}  number of documents or lines in scope
// Unknown placeholders are left in place and then sanitized away.
export type FilenameContext = {
  name: string;
  date: string;
  time: string;
  engine: string;
  scope: string;
  count: number;
};

export function renderFilenameTemplate(template: string, context: FilenameContext): string {
  const values: Record<string, string> = {
    name: context.name,
    date: context.date,
    time: context.time,
    engine: context.engine,
    scope: context.scope,
    count: String(context.count),
  };
  const rendered = template.replace(/\{(\w+)\}/g, (match, key: string) =>
    Object.prototype.hasOwnProperty.call(values, key) ? values[key] : match,
  );
  return sanitizeFilename(rendered);
}

// Sanitizes a rendered filename so it can never escape the download directory
// or carry control characters. Path separators and other unsafe runs collapse
// to "_", leading dots are stripped (so ".." can never survive as a segment),
// and the result is length-capped with a safe fallback.
export function sanitizeFilename(name: string): string {
  const collapsed = name
    .normalize("NFKC")
    .replace(/[^\p{L}\p{N}._ -]+/gu, "_")
    .replace(/^\.+/, "")
    .trim()
    .slice(0, 200);
  return collapsed || "clearocr-results";
}