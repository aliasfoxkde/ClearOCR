// P12-010: portable workflow profile execution (Web slice).
//
// A workflow profile is the same versioned JSON document the shared Rust
// service validates (`clearocr.workflow` v1): an ordered list of steps
// (recognize, normalize, export) plus execution limits. This module is the
// Web-side pure core: profile parsing/validation, batch checks, capability
// checks, bounded execution with cooperative cancellation, and resume
// merging. It performs no DOM or I/O work — recognition is injected as an
// executor function so the orchestration logic is deterministic and testable
// in isolation.
//
// Capability boundaries mirror the shared service: normalize and export
// steps require adapter text/filesystem capabilities and are reported as
// skipped with an honest reason rather than silently dropped. The Web
// adapter executes those steps itself when implemented.

export const WORKFLOW_PROFILE_SCHEMA = "clearocr.workflow";
export const WORKFLOW_PROFILE_VERSION = 1;

export const MAX_WORKFLOW_STEPS = 16;
export const MAX_WORKFLOW_NAME_LEN = 120;
export const MAX_WORKFLOW_FILES = 100;
export const MAX_WORKFLOW_PAGES_PER_FILE = 512;
export const MAX_FILENAME_TEMPLATE_LEN = 200;
export const MAX_WORKFLOW_RULES = 3;

export const NORMALIZATION_RULE_IDS: readonly string[] = [
  "all",
  "unicode-nfc",
  "line-endings",
  "whitespace",
  "zero-width",
];
export const EXPORT_TARGETS: readonly string[] = ["txt", "markdown", "json", "searchable-pdf"];
export const EXPORT_SCOPES: readonly string[] = ["all", "selected"];
export const COLLISION_BEHAVIORS: readonly string[] = ["rename", "overwrite", "skip"];

export type WorkflowStep =
  | { kind: "recognize"; engine?: string | null }
  | { kind: "normalize"; rules: string[] }
  | {
      kind: "export";
      target: string;
      scope: string;
      filename_template: string;
      collision: string;
    };

export type WorkflowLimits = {
  max_files: number;
  max_pages_per_file: number;
};

export type WorkflowProfile = {
  profile_schema: typeof WORKFLOW_PROFILE_SCHEMA;
  profile_version: number;
  name: string;
  steps: WorkflowStep[];
  limits: WorkflowLimits;
};

export type WorkflowInput = {
  document_id: string;
  bytes: ArrayBuffer;
};

export type FileStatus = "pending" | "recognized" | "failed" | "cancelled";

export type FileOutcome = {
  document_id: string;
  status: FileStatus;
  document: unknown | null;
  error: string | null;
};

export type StepOutcome = {
  index: number;
  kind: "recognize" | "normalize" | "export";
  reason: string | null;
};

export type WorkflowRunReport = {
  profile_name: string;
  steps: StepOutcome[];
  files: FileOutcome[];
  cancelled: boolean;
};

export type ProfileParseResult =
  | { ok: true; profile: WorkflowProfile }
  | { ok: false; error: string };

// Recognition executor injected by the adapter. Returns the recognized
// document (the shared OcrDocument shape) or throws with a message.
export type RecognitionExecutor = (
  engineId: string | null,
  input: WorkflowInput,
) => Promise<unknown>;

// Capability probe injected by the adapter: whether an engine id is
// registered and available.
export type EngineAvailabilityProbe = (engineId: string) => boolean;

export type WorkflowRunOptions = {
  recognize: RecognitionExecutor;
  isEngineAvailable: EngineAvailabilityProbe;
  // Cooperative cancellation: checked between files.
  isCancelled?: () => boolean;
};

export type WorkflowRunError =
  | { kind: "invalid-profile"; message: string }
  | { kind: "too-many-files"; count: number; max: number }
  | { kind: "duplicate-output"; documentId: string }
  | { kind: "unsupported-engine"; engineId: string };

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isIntegerInRange(value: unknown, min: number, max: number): value is number {
  return typeof value === "number" && Number.isInteger(value) && value >= min && value <= max;
}

function parseStep(raw: unknown, index: number): WorkflowStep | string {
  if (!isPlainObject(raw)) {
    return `Step ${index} must be a JSON object.`;
  }
  const kind = raw.kind;
  if (kind === "recognize") {
    const engine = raw.engine;
    if (engine !== undefined && engine !== null && typeof engine !== "string") {
      return `Step ${index}: engine must be a string or null.`;
    }
    if (typeof engine === "string" && (!engine.length || engine.length > MAX_WORKFLOW_NAME_LEN)) {
      return `Step ${index}: engine id must be 1..=${MAX_WORKFLOW_NAME_LEN} characters.`;
    }
    return { kind: "recognize", engine: typeof engine === "string" ? engine : null };
  }
  if (kind === "normalize") {
    const rules = raw.rules;
    if (!Array.isArray(rules) || !rules.length || rules.length > MAX_WORKFLOW_RULES) {
      return `Step ${index}: rules must be an array of 1..=${MAX_WORKFLOW_RULES} items.`;
    }
    for (const rule of rules) {
      if (typeof rule !== "string" || !NORMALIZATION_RULE_IDS.includes(rule)) {
        return `Step ${index}: unknown normalization rule ${JSON.stringify(rule)}.`;
      }
    }
    return { kind: "normalize", rules: [...rules] };
  }
  if (kind === "export") {
    const { target, scope, filename_template, collision } = raw;
    if (typeof target !== "string" || !EXPORT_TARGETS.includes(target)) {
      return `Step ${index}: unknown export target ${JSON.stringify(target)}.`;
    }
    if (typeof scope !== "string" || !EXPORT_SCOPES.includes(scope)) {
      return `Step ${index}: unknown export scope ${JSON.stringify(scope)}.`;
    }
    if (
      typeof filename_template !== "string" ||
      !filename_template.length ||
      filename_template.length > MAX_FILENAME_TEMPLATE_LEN
    ) {
      return `Step ${index}: filename template must be 1..=${MAX_FILENAME_TEMPLATE_LEN} characters.`;
    }
    if (typeof collision !== "string" || !COLLISION_BEHAVIORS.includes(collision)) {
      return `Step ${index}: unknown collision behavior ${JSON.stringify(collision)}.`;
    }
    return { kind: "export", target, scope, filename_template, collision };
  }
  return `Step ${index}: unknown step kind ${JSON.stringify(kind)}.`;
}

// Parses untrusted input (e.g. a user-imported profile file) into a validated
// workflow profile. Never throws; returns a typed error envelope instead.
// Mirrors the shared Rust validation in crates/clearocr-app/src/workflow.rs.
export function parseWorkflowProfile(input: unknown): ProfileParseResult {
  if (!isPlainObject(input)) {
    return { ok: false, error: "Workflow profile must be a JSON object." };
  }
  const { profile_schema, profile_version, name, steps, limits } = input;
  if (profile_schema !== WORKFLOW_PROFILE_SCHEMA) {
    return {
      ok: false,
      error: `Not a ClearOCR workflow profile (expected schema "${WORKFLOW_PROFILE_SCHEMA}").`,
    };
  }
  if (profile_version !== WORKFLOW_PROFILE_VERSION) {
    return {
      ok: false,
      error: `Unsupported workflow profile version ${JSON.stringify(profile_version)}; this build understands version ${WORKFLOW_PROFILE_VERSION}.`,
    };
  }
  if (typeof name !== "string" || !name.length || name.length > MAX_WORKFLOW_NAME_LEN) {
    return { ok: false, error: `Profile name must be 1..=${MAX_WORKFLOW_NAME_LEN} characters.` };
  }
  if (!Array.isArray(steps) || !steps.length || steps.length > MAX_WORKFLOW_STEPS) {
    return { ok: false, error: `Steps must be an array of 1..=${MAX_WORKFLOW_STEPS} items.` };
  }
  const parsedSteps: WorkflowStep[] = [];
  for (let index = 0; index < steps.length; index += 1) {
    const parsed = parseStep(steps[index], index);
    if (typeof parsed === "string") {
      return { ok: false, error: parsed };
    }
    parsedSteps.push(parsed);
  }
  if (!isPlainObject(limits)) {
    return { ok: false, error: 'Profile field "limits" must be an object.' };
  }
  const { max_files, max_pages_per_file } = limits;
  if (!isIntegerInRange(max_files, 1, MAX_WORKFLOW_FILES)) {
    return { ok: false, error: `max_files must be an integer 1..=${MAX_WORKFLOW_FILES}.` };
  }
  if (!isIntegerInRange(max_pages_per_file, 1, MAX_WORKFLOW_PAGES_PER_FILE)) {
    return {
      ok: false,
      error: `max_pages_per_file must be an integer 1..=${MAX_WORKFLOW_PAGES_PER_FILE}.`,
    };
  }
  return {
    ok: true,
    profile: {
      profile_schema: WORKFLOW_PROFILE_SCHEMA,
      profile_version: WORKFLOW_PROFILE_VERSION,
      name,
      steps: parsedSteps,
      limits: { max_files, max_pages_per_file },
    },
  };
}

export function serializeWorkflowProfile(profile: WorkflowProfile): string {
  return JSON.stringify(profile, null, 2);
}

// Batch-level checks shared by run and resume: file count bound and unique
// document ids. Deterministic; same inputs produce the same error.
function batchChecks(
  profile: WorkflowProfile,
  inputs: readonly WorkflowInput[],
): WorkflowRunError | null {
  if (inputs.length > profile.limits.max_files) {
    return {
      kind: "too-many-files",
      count: inputs.length,
      max: profile.limits.max_files,
    };
  }
  const seen = new Set<string>();
  for (const input of inputs) {
    if (seen.has(input.document_id)) {
      return { kind: "duplicate-output", documentId: input.document_id };
    }
    seen.add(input.document_id);
  }
  return null;
}

// Capability checks: every recognize step naming an engine must resolve to a
// registered, available engine before any file is processed.
function capabilityChecks(
  profile: WorkflowProfile,
  isEngineAvailable: EngineAvailabilityProbe,
): WorkflowRunError | null {
  for (const step of profile.steps) {
    if (step.kind === "recognize" && step.engine) {
      if (!isEngineAvailable(step.engine)) {
        return { kind: "unsupported-engine", engineId: step.engine };
      }
    }
  }
  return null;
}

// Executes a validated profile over inputs. Bounded: at most
// `limits.max_files` files, each recognized document checked against
// `limits.max_pages_per_file`. Cancellation is cooperative and checked
// between files; a cancelled run returns a report with `cancelled: true`
// rather than throwing.
export async function runWorkflow(
  profile: WorkflowProfile,
  inputs: readonly WorkflowInput[],
  options: WorkflowRunOptions,
): Promise<
  { ok: true; report: WorkflowRunReport } | { ok: false; error: WorkflowRunError }
> {
  const batch = batchChecks(profile, inputs);
  if (batch) return { ok: false, error: batch };
  const capability = capabilityChecks(profile, options.isEngineAvailable);
  if (capability) return { ok: false, error: capability };

  const isCancelled = options.isCancelled ?? (() => false);
  const files: FileOutcome[] = inputs.map((input) => ({
    document_id: input.document_id,
    status: "pending",
    document: null,
    error: null,
  }));
  const steps: StepOutcome[] = [];
  let cancelled = false;

  for (let index = 0; index < profile.steps.length; index += 1) {
    if (isCancelled()) {
      for (const file of files) {
        if (file.status === "pending") file.status = "cancelled";
      }
      cancelled = true;
      break;
    }
    const step = profile.steps[index];
    if (step.kind === "recognize") {
      let stepFailed = false;
      for (let i = 0; i < inputs.length; i += 1) {
        if (isCancelled()) {
          for (const file of files.slice(i)) {
            if (file.status === "pending") file.status = "cancelled";
          }
          cancelled = true;
          break;
        }
        try {
          const document = await options.recognize(step.engine ?? null, inputs[i]);
          const pageCount = Array.isArray((document as { pages?: unknown[] })?.pages)
            ? (document as { pages: unknown[] }).pages.length
            : 1;
          if (pageCount > profile.limits.max_pages_per_file) {
            files[i].status = "failed";
            files[i].error = `page limit exceeded: ${pageCount} > ${profile.limits.max_pages_per_file}`;
            stepFailed = true;
          } else {
            files[i].status = "recognized";
            files[i].document = document;
          }
        } catch (error) {
          files[i].status = "failed";
          files[i].error = error instanceof Error ? error.message : "OCR failed.";
          stepFailed = true;
        }
      }
      steps.push({
        index,
        kind: "recognize",
        reason: stepFailed ? "one or more files failed" : null,
      });
      if (cancelled) break;
    } else if (step.kind === "normalize") {
      steps.push({
        index,
        kind: "normalize",
        reason:
          "normalize requires adapter text capabilities; the shared service has no text pipeline",
      });
    } else {
      steps.push({
        index,
        kind: "export",
        reason:
          "export requires adapter filesystem capabilities; the shared service performs no filesystem I/O",
      });
    }
  }

  return {
    ok: true,
    report: { profile_name: profile.name, steps, files, cancelled },
  };
}

// Resumes a previously cancelled or partially failed run: re-runs only the
// inputs that failed or were cancelled in `previous`, carrying over
// successful results. The retry set preserves original input order.
export async function resumeWorkflow(
  profile: WorkflowProfile,
  previous: WorkflowRunReport,
  inputs: readonly WorkflowInput[],
  options: WorkflowRunOptions,
): Promise<
  { ok: true; report: WorkflowRunReport } | { ok: false; error: WorkflowRunError }
> {
  if (!previous.files.length) {
    return { ok: false, error: { kind: "invalid-profile", message: "previous report has no files" } };
  }
  const retryIds = new Set(
    previous.files
      .filter((file) => file.status === "failed" || file.status === "cancelled")
      .map((file) => file.document_id),
  );
  const retryInputs = inputs.filter((input) => retryIds.has(input.document_id));
  const retry = await runWorkflow(profile, retryInputs, options);
  if (!retry.ok) return retry;

  const mergedFiles: FileOutcome[] = [];
  for (const input of inputs) {
    if (retryIds.has(input.document_id)) {
      const outcome = retry.report.files.find((file) => file.document_id === input.document_id);
      if (outcome) mergedFiles.push(outcome);
    } else {
      const outcome = previous.files.find((file) => file.document_id === input.document_id);
      if (outcome) mergedFiles.push(outcome);
    }
  }
  return {
    ok: true,
    report: {
      profile_name: profile.name,
      steps: retry.report.steps,
      files: mergedFiles,
      cancelled: retry.report.cancelled,
    },
  };
}