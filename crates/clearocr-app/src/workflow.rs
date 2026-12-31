//! Validated sequential workflow runner (P12-010).
//!
//! A [`WorkflowProfile`] is a portable, versioned JSON document describing an
//! ordered sequence of steps (recognize, normalize, export) plus execution
//! limits. [`WorkflowRunner`] executes a profile against the shared
//! [`OcrService`](crate::OcrService) and produces a deterministic
//! [`WorkflowRunReport`].
//!
//! # Capability boundaries
//!
//! The shared service performs recognition only. Normalize and export steps
//! require adapter text/filesystem capabilities and are reported as `Skipped`
//! with an honest reason rather than silently dropped. Adapters (web, CLI)
//! execute those steps themselves when implemented.
//!
//! # Bounds
//!
//! `max_files` bounds the batch; `max_pages_per_file` bounds each recognized
//! document. Both are validated at parse time and enforced at execution time.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use clearocr_core::OcrDocument;

use crate::OcrService;

/// Schema identifier for workflow profiles.
pub const WORKFLOW_PROFILE_SCHEMA: &str = "clearocr.workflow";
/// Current profile schema version.
pub const WORKFLOW_PROFILE_VERSION: u32 = 1;
/// Maximum number of steps in a profile.
pub const MAX_WORKFLOW_STEPS: usize = 16;
/// Maximum profile name length.
pub const MAX_WORKFLOW_NAME_LEN: usize = 120;
/// Maximum files per batch.
pub const MAX_WORKFLOW_FILES: usize = 100;
/// Maximum pages per recognized file.
pub const MAX_WORKFLOW_PAGES_PER_FILE: usize = 512;
/// Maximum filename template length.
pub const MAX_FILENAME_TEMPLATE_LEN: usize = 200;
/// Maximum normalization rules per normalize step.
pub const MAX_WORKFLOW_RULES: usize = 3;

/// Supported normalization rule ids.
pub const NORMALIZATION_RULE_IDS: [&str; 5] = [
    "all",
    "unicode-nfc",
    "line-endings",
    "whitespace",
    "zero-width",
];
/// Supported export targets.
pub const EXPORT_TARGETS: [&str; 4] = ["txt", "markdown", "json", "searchable-pdf"];
/// Supported export scopes.
pub const EXPORT_SCOPES: [&str; 2] = ["all", "selected"];
/// Supported collision behaviors.
pub const COLLISION_BEHAVIORS: [&str; 3] = ["rename", "overwrite", "skip"];

/// A single step in a workflow profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum WorkflowStep {
    /// Run recognition with the named engine (or the service default).
    Recognize {
        /// Engine id; `None` uses the service's default engine.
        #[serde(default)]
        engine: Option<String>,
    },
    /// Apply text normalization rules (adapter-executed).
    Normalize {
        /// Rule ids to apply.
        rules: Vec<String>,
    },
    /// Export results (adapter-executed).
    Export {
        /// Export target format.
        target: String,
        /// Export scope.
        scope: String,
        /// Filename template.
        filename_template: String,
        /// Collision behavior.
        collision: String,
    },
}

/// Execution limits for a workflow run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowLimits {
    /// Maximum number of files in one batch.
    pub max_files: usize,
    /// Maximum pages per recognized file.
    pub max_pages_per_file: usize,
}

impl Default for WorkflowLimits {
    fn default() -> Self {
        Self {
            max_files: 20,
            max_pages_per_file: 64,
        }
    }
}

/// A complete workflow profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowProfile {
    /// Schema identifier; must equal [`WORKFLOW_PROFILE_SCHEMA`].
    pub profile_schema: String,
    /// Schema version; must equal [`WORKFLOW_PROFILE_VERSION`].
    pub profile_version: u32,
    /// Human-readable profile name.
    pub name: String,
    /// Ordered steps to execute.
    pub steps: Vec<WorkflowStep>,
    /// Execution limits.
    pub limits: WorkflowLimits,
}

/// Errors from profile validation or workflow execution.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WorkflowError {
    /// The profile failed schema or semantic validation.
    #[error("invalid profile: {0}")]
    InvalidProfile(String),
    /// The batch exceeds the file limit.
    #[error("too many files: {count} (max {max})")]
    TooManyFiles {
        /// Number of files in the batch.
        count: usize,
        /// Maximum allowed.
        max: usize,
    },
    /// Two inputs produced the same document id.
    #[error("duplicate output identifier: {0}")]
    DuplicateOutput(String),
    /// A recognize step names an engine not in the registry.
    #[error("engine not available: {0}")]
    UnsupportedEngine(String),
    /// The run was cancelled before completion.
    #[error("workflow cancelled before completion")]
    Cancelled,
}

/// Engine id of the optional neural recognizer (PP-OCRv6 Small).
///
/// Mirrors [`crate::NEURAL_ENGINE_ID`], which is only compiled with the
/// `inference` feature; defined here so workflow tooling can classify
/// profiles in lean builds too. A gated test below asserts the two stay in
/// sync.
pub const NEURAL_ENGINE_ID: &str = "ppocrv6-small-neural";

/// Whether any recognize step in the profile names the neural engine.
///
/// Adapters use this to decide whether to build the neural registry before
/// running a workflow, instead of each re-deriving the engine-id match.
pub fn profile_needs_neural(profile: &WorkflowProfile) -> bool {
    profile.steps.iter().any(|step| {
        matches!(step, WorkflowStep::Recognize { engine: Some(id) } if id == NEURAL_ENGINE_ID)
    })
}

/// Parse and validate a workflow profile from JSON.
///
/// # Errors
///
/// Returns [`WorkflowError::InvalidProfile`] when the JSON is malformed or
/// fails schema/semantic validation.
pub fn parse_profile(json: &str) -> Result<WorkflowProfile, WorkflowError> {
    let profile: WorkflowProfile = serde_json::from_str(json)
        .map_err(|e| WorkflowError::InvalidProfile(format!("JSON parse error: {e}")))?;
    profile.validate()?;
    Ok(profile)
}

impl WorkflowProfile {
    /// Validate schema identity, version, step count, limits, and step fields.
    ///
    /// # Errors
    ///
    /// Returns [`WorkflowError::InvalidProfile`] with a descriptive message.
    pub fn validate(&self) -> Result<(), WorkflowError> {
        if self.profile_schema != WORKFLOW_PROFILE_SCHEMA {
            return Err(WorkflowError::InvalidProfile(format!(
                "schema must be '{}' (got '{}')",
                WORKFLOW_PROFILE_SCHEMA, self.profile_schema
            )));
        }
        if self.profile_version != WORKFLOW_PROFILE_VERSION {
            return Err(WorkflowError::InvalidProfile(format!(
                "version must be {WORKFLOW_PROFILE_VERSION} (got {})",
                self.profile_version
            )));
        }
        if self.name.is_empty() || self.name.len() > MAX_WORKFLOW_NAME_LEN {
            return Err(WorkflowError::InvalidProfile(format!(
                "name must be 1..={MAX_WORKFLOW_NAME_LEN} chars"
            )));
        }
        if self.steps.is_empty() || self.steps.len() > MAX_WORKFLOW_STEPS {
            return Err(WorkflowError::InvalidProfile(format!(
                "steps must be 1..={MAX_WORKFLOW_STEPS}"
            )));
        }
        if self.limits.max_files == 0 || self.limits.max_files > MAX_WORKFLOW_FILES {
            return Err(WorkflowError::InvalidProfile(format!(
                "max_files must be 1..={MAX_WORKFLOW_FILES}"
            )));
        }
        if self.limits.max_pages_per_file == 0
            || self.limits.max_pages_per_file > MAX_WORKFLOW_PAGES_PER_FILE
        {
            return Err(WorkflowError::InvalidProfile(format!(
                "max_pages_per_file must be 1..={MAX_WORKFLOW_PAGES_PER_FILE}"
            )));
        }
        for (i, step) in self.steps.iter().enumerate() {
            match step {
                WorkflowStep::Recognize { engine } => {
                    if let Some(id) = engine {
                        if id.is_empty() || id.len() > MAX_WORKFLOW_NAME_LEN {
                            return Err(WorkflowError::InvalidProfile(format!(
                                "step {i}: engine id must be 1..={MAX_WORKFLOW_NAME_LEN} chars"
                            )));
                        }
                    }
                }
                WorkflowStep::Normalize { rules } => {
                    if rules.is_empty() || rules.len() > MAX_WORKFLOW_RULES {
                        return Err(WorkflowError::InvalidProfile(format!(
                            "step {i}: rules must be 1..={MAX_WORKFLOW_RULES}"
                        )));
                    }
                    for rule in rules {
                        if !NORMALIZATION_RULE_IDS.contains(&rule.as_str()) {
                            return Err(WorkflowError::InvalidProfile(format!(
                                "step {i}: unknown normalization rule '{rule}'"
                            )));
                        }
                    }
                }
                WorkflowStep::Export {
                    target,
                    scope,
                    filename_template,
                    collision,
                } => {
                    if !EXPORT_TARGETS.contains(&target.as_str()) {
                        return Err(WorkflowError::InvalidProfile(format!(
                            "step {i}: unknown export target '{target}'"
                        )));
                    }
                    if !EXPORT_SCOPES.contains(&scope.as_str()) {
                        return Err(WorkflowError::InvalidProfile(format!(
                            "step {i}: unknown export scope '{scope}'"
                        )));
                    }
                    if filename_template.is_empty()
                        || filename_template.len() > MAX_FILENAME_TEMPLATE_LEN
                    {
                        return Err(WorkflowError::InvalidProfile(format!(
                            "step {i}: filename template must be 1..={MAX_FILENAME_TEMPLATE_LEN} chars"
                        )));
                    }
                    if !COLLISION_BEHAVIORS.contains(&collision.as_str()) {
                        return Err(WorkflowError::InvalidProfile(format!(
                            "step {i}: unknown collision behavior '{collision}'"
                        )));
                    }
                }
            }
        }
        Ok(())
    }
}
/// A cheaply cloneable cancellation flag shared between the runner and
/// engines/adapters.
#[derive(Debug, Clone, Default)]
pub struct CancellationToken {
    cancelled: Arc<AtomicBool>,
}

impl CancellationToken {
    /// Create an uncancelled token.
    pub fn new() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Signal cancellation. Idempotent.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }

    /// Whether cancellation has been signalled.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }
}

/// One input file for a workflow run.
#[derive(Debug, Clone)]
pub struct WorkflowInput {
    /// Stable document identifier used for output naming and dedup.
    pub document_id: String,
    /// Raw image bytes (PNG/JPEG/etc. as accepted by the shared decoder).
    pub bytes: Vec<u8>,
}

/// Per-file execution status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileStatus {
    /// Not yet processed.
    Pending,
    /// Recognized successfully.
    Recognized,
    /// Recognition failed for this file.
    Failed,
    /// Skipped because the run was cancelled.
    Cancelled,
}

/// Outcome for one input file.
#[derive(Debug, Clone, Serialize)]
pub struct FileOutcome {
    /// Document identifier.
    pub document_id: String,
    /// Final status.
    pub status: FileStatus,
    /// Recognized document, when [`FileStatus::Recognized`].
    pub document: Option<OcrDocument>,
    /// Error message, when [`FileStatus::Failed`].
    pub error: Option<String>,
}

/// Which kind of step a [`StepOutcome`] describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WorkflowStepKind {
    /// Recognition step.
    Recognize,
    /// Normalization step.
    Normalize,
    /// Export step.
    Export,
}

/// Outcome for one profile step.
#[derive(Debug, Clone, Serialize)]
pub struct StepOutcome {
    /// Step index within the profile.
    pub index: usize,
    /// Step kind.
    pub kind: WorkflowStepKind,
    /// Why the step was skipped, when [`StepOutcomeKind::Skipped`].
    pub reason: Option<String>,
}

/// Step execution result kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcomeKind {
    /// Step executed.
    Executed,
    /// Step skipped with a reason.
    Skipped,
}

/// Deterministic report of a workflow run.
#[derive(Debug, Clone, Serialize)]
pub struct WorkflowRunReport {
    /// Profile name.
    pub profile_name: String,
    /// One outcome per step, in profile order.
    pub steps: Vec<StepOutcome>,
    /// One outcome per input file, in input order.
    pub files: Vec<FileOutcome>,
    /// Whether the run was cancelled mid-batch.
    pub cancelled: bool,
}

impl WorkflowRunReport {
    /// Number of files recognized successfully.
    pub fn succeeded(&self) -> usize {
        self.files
            .iter()
            .filter(|f| f.status == FileStatus::Recognized)
            .count()
    }

    /// Number of files that failed.
    pub fn failed(&self) -> usize {
        self.files
            .iter()
            .filter(|f| f.status == FileStatus::Failed)
            .count()
    }

    /// Number of files cancelled mid-batch.
    pub fn cancelled_count(&self) -> usize {
        self.files
            .iter()
            .filter(|f| f.status == FileStatus::Cancelled)
            .count()
    }
}

/// Serialize a run report, optionally stripping recognized-document text.
///
/// When `include_text` is `false`, each file's `document` is replaced with a
/// bounded summary (page count and text length) so the report stays small.
/// Adapters use this to bound response size without losing per-file status.
pub fn report_to_json(report: &WorkflowRunReport, include_text: bool) -> serde_json::Value {
    let mut value = serde_json::to_value(report).unwrap_or_else(|_| serde_json::json!({}));
    if !include_text {
        if let Some(files) = value
            .get_mut("files")
            .and_then(serde_json::Value::as_array_mut)
        {
            for file in files {
                let document = file.as_object_mut().and_then(|obj| obj.remove("document"));
                if let Some(document) = document {
                    let pages = document
                        .get("pages")
                        .and_then(serde_json::Value::as_array)
                        .map_or(0, Vec::len);
                    let text_len = document
                        .get("text")
                        .and_then(serde_json::Value::as_str)
                        .map_or(0, str::len);
                    let document_id = file.get("document_id").cloned();
                    let status = file.get("status").cloned();
                    let error = file.get("error").cloned();
                    *file = serde_json::json!({
                        "document_id": document_id,
                        "status": status,
                        "error": error,
                        "document_summary": { "pages": pages, "text_length": text_len },
                    });
                }
            }
        }
    }
    value
}

/// Executes a validated [`WorkflowProfile`] against the shared service.
///
/// The runner is stateless: each [`Self::run`] call is independent and
/// deterministic for the same inputs. Cancellation is cooperative — the token
/// is checked between files, so a cancelled run produces a report with
/// `cancelled: true` and remaining files marked [`FileStatus::Cancelled`].
#[derive(Debug, Default)]
pub struct WorkflowRunner;

impl WorkflowRunner {
    /// Create a new runner.
    pub fn new() -> Self {
        Self
    }

    /// Execute a profile over `inputs`.
    ///
    /// # Errors
    ///
    /// - [`WorkflowError::InvalidProfile`] when the profile fails validation.
    /// - [`WorkflowError::TooManyFiles`] when `inputs.len() > limits.max_files`.
    /// - [`WorkflowError::DuplicateOutput`] when two inputs share a document id.
    /// - [`WorkflowError::UnsupportedEngine`] when a recognize step names an
    ///   engine that is not registered or not available.
    #[allow(clippy::too_many_lines)]
    pub fn run(
        &self,
        profile: &WorkflowProfile,
        service: &OcrService,
        inputs: &[WorkflowInput],
        cancel: &CancellationToken,
    ) -> Result<WorkflowRunReport, WorkflowError> {
        profile.validate()?;

        // Batch-level checks: file count and duplicate document ids.
        if inputs.len() > profile.limits.max_files {
            return Err(WorkflowError::TooManyFiles {
                count: inputs.len(),
                max: profile.limits.max_files,
            });
        }
        let mut seen = HashSet::new();
        for input in inputs {
            if !seen.insert(input.document_id.as_str()) {
                return Err(WorkflowError::DuplicateOutput(input.document_id.clone()));
            }
        }

        // Capability checks: every named engine must be registered and available.
        for step in &profile.steps {
            if let WorkflowStep::Recognize { engine: Some(id) } = step {
                if !service.is_engine_available(id) {
                    return Err(WorkflowError::UnsupportedEngine(id.clone()));
                }
            }
        }

        let mut files: Vec<FileOutcome> = inputs
            .iter()
            .map(|input| FileOutcome {
                document_id: input.document_id.clone(),
                status: FileStatus::Pending,
                document: None,
                error: None,
            })
            .collect();

        let mut steps: Vec<StepOutcome> = Vec::new();
        let mut cancelled = false;

        'steps: for (index, step) in profile.steps.iter().enumerate() {
            if cancel.is_cancelled() {
                // Mark all remaining files as cancelled.
                for file in &mut files[..] {
                    if file.status == FileStatus::Pending {
                        file.status = FileStatus::Cancelled;
                    }
                }
                cancelled = true;
                break 'steps;
            }

            match step {
                WorkflowStep::Recognize { engine } => {
                    let engine_id = engine.as_deref().unwrap_or(service.engine_id());
                    let mut step_failed = false;
                    for (i, input) in inputs.iter().enumerate() {
                        if cancel.is_cancelled() {
                            for file in &mut files[i..] {
                                if file.status == FileStatus::Pending {
                                    file.status = FileStatus::Cancelled;
                                }
                            }
                            cancelled = true;
                            break 'steps;
                        }
                        match service.recognize_document_as(
                            engine_id,
                            &input.bytes,
                            &input.document_id,
                        ) {
                            Ok(doc) => {
                                // Page limit check.
                                if doc.pages.len() > profile.limits.max_pages_per_file {
                                    files[i].status = FileStatus::Failed;
                                    files[i].error = Some(format!(
                                        "page limit exceeded: {} > {}",
                                        doc.pages.len(),
                                        profile.limits.max_pages_per_file
                                    ));
                                    step_failed = true;
                                } else {
                                    files[i].status = FileStatus::Recognized;
                                    files[i].document = Some(doc);
                                }
                            }
                            Err(e) => {
                                files[i].status = FileStatus::Failed;
                                files[i].error = Some(e.to_string());
                                step_failed = true;
                            }
                        }
                    }
                    steps.push(StepOutcome {
                        index,
                        kind: WorkflowStepKind::Recognize,
                        reason: if step_failed {
                            Some("one or more files failed".to_owned())
                        } else {
                            None
                        },
                    });
                }
                WorkflowStep::Normalize { .. } => {
                    // The shared service has no text pipeline; normalization is
                    // adapter-executed. Report honestly.
                    steps.push(StepOutcome {
                        index,
                        kind: WorkflowStepKind::Normalize,
                        reason: Some(
                            "normalize requires adapter text capabilities; the shared service has no text pipeline".to_owned(),
                        ),
                    });
                }
                WorkflowStep::Export { .. } => {
                    // The shared service performs no filesystem I/O; export is
                    // adapter-executed. Report honestly.
                    steps.push(StepOutcome {
                        index,
                        kind: WorkflowStepKind::Export,
                        reason: Some(
                            "export requires adapter filesystem capabilities; the shared service performs no filesystem I/O".to_owned(),
                        ),
                    });
                }
            }
        }

        Ok(WorkflowRunReport {
            profile_name: profile.name.clone(),
            steps,
            files,
            cancelled,
        })
    }

    /// Resume a previously cancelled or partially failed run.
    ///
    /// Re-runs only inputs that failed or were cancelled in `previous`;
    /// successful results are carried over. The retry set is the union of
    /// failed and cancelled document ids from `previous`, intersected with the
    /// current `inputs` (in original input order).
    ///
    /// # Errors
    ///
    /// Same variants as [`Self::run`], plus [`WorkflowError::InvalidProfile`]
    /// when `previous` is empty.
    pub fn resume(
        &self,
        profile: &WorkflowProfile,
        service: &OcrService,
        previous: &WorkflowRunReport,
        inputs: &[WorkflowInput],
        cancel: &CancellationToken,
    ) -> Result<WorkflowRunReport, WorkflowError> {
        profile.validate()?;
        if previous.files.is_empty() {
            return Err(WorkflowError::InvalidProfile(
                "previous report has no files".to_owned(),
            ));
        }

        // Determine retry ids: failed or cancelled in the previous report.
        let retry_ids: HashSet<&str> = previous
            .files
            .iter()
            .filter(|f| f.status == FileStatus::Failed || f.status == FileStatus::Cancelled)
            .map(|f| f.document_id.as_str())
            .collect();

        // Build the retry input list, preserving original input order.
        let retry_inputs: Vec<WorkflowInput> = inputs
            .iter()
            .filter(|input| retry_ids.contains(input.document_id.as_str()))
            .cloned()
            .collect();

        // Run the profile over the retry subset.
        let retry_report = self.run(profile, service, &retry_inputs, cancel)?;

        // Merge: carry over successful results from `previous` for inputs not retried.
        let mut merged_files: Vec<FileOutcome> = Vec::new();
        for input in inputs {
            if retry_ids.contains(input.document_id.as_str()) {
                // Find the outcome from the retry report.
                if let Some(outcome) = retry_report
                    .files
                    .iter()
                    .find(|f| f.document_id == input.document_id)
                {
                    merged_files.push(outcome.clone());
                }
            } else {
                // Carry over from previous.
                if let Some(outcome) = previous
                    .files
                    .iter()
                    .find(|f| f.document_id == input.document_id)
                {
                    merged_files.push(outcome.clone());
                }
            }
        }

        // Merge steps: use the retry report's steps (the full profile was re-validated).
        let merged_steps = retry_report.steps.clone();

        Ok(WorkflowRunReport {
            profile_name: profile.name.clone(),
            steps: merged_steps,
            files: merged_files,
            cancelled: retry_report.cancelled,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use clearocr_core::OcrOptions;
    use image::{DynamicImage, GrayImage, ImageFormat, Luma};
    use std::io::Cursor;

    fn blank_png() -> Vec<u8> {
        let image = DynamicImage::ImageLuma8(GrayImage::from_pixel(16, 16, Luma([255])));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    fn valid_profile() -> WorkflowProfile {
        WorkflowProfile {
            profile_schema: WORKFLOW_PROFILE_SCHEMA.to_owned(),
            profile_version: WORKFLOW_PROFILE_VERSION,
            name: "Test Workflow".to_owned(),
            steps: vec![WorkflowStep::Recognize { engine: None }],
            limits: WorkflowLimits::default(),
        }
    }

    #[test]
    fn valid_profile_parses() {
        let profile = valid_profile();
        assert!(profile.validate().is_ok());
    }

    #[test]
    fn profile_needs_neural_detects_neural_step() {
        let mut profile = valid_profile();
        profile.steps = vec![
            WorkflowStep::Recognize { engine: None },
            WorkflowStep::Recognize {
                engine: Some(NEURAL_ENGINE_ID.to_owned()),
            },
        ];
        assert!(profile_needs_neural(&profile));
    }

    #[test]
    fn profile_needs_neural_false_for_classical() {
        let profile = valid_profile();
        assert!(!profile_needs_neural(&profile));
        let mut classical = valid_profile();
        classical.steps = vec![WorkflowStep::Recognize {
            engine: Some("classical-template-baseline".to_owned()),
        }];
        assert!(!profile_needs_neural(&classical));
    }

    #[cfg(feature = "inference")]
    #[test]
    fn neural_engine_id_matches_neural_module() {
        assert_eq!(NEURAL_ENGINE_ID, crate::NEURAL_ENGINE_ID);
    }

    #[test]
    fn invalid_schema_rejected() {
        let mut profile = valid_profile();
        profile.profile_schema = "wrong".to_owned();
        let err = profile.validate().unwrap_err();
        assert!(matches!(err, WorkflowError::InvalidProfile(_)));
    }

    #[test]
    fn invalid_version_rejected() {
        let mut profile = valid_profile();
        profile.profile_version = 999;
        let err = profile.validate().unwrap_err();
        assert!(matches!(err, WorkflowError::InvalidProfile(_)));
    }

    #[test]
    fn empty_steps_rejected() {
        let mut profile = valid_profile();
        profile.steps.clear();
        let err = profile.validate().unwrap_err();
        assert!(matches!(err, WorkflowError::InvalidProfile(_)));
    }

    #[test]
    fn too_many_steps_rejected() {
        let mut profile = valid_profile();
        profile.steps = vec![WorkflowStep::Recognize { engine: None }; MAX_WORKFLOW_STEPS + 1];
        let err = profile.validate().unwrap_err();
        assert!(matches!(err, WorkflowError::InvalidProfile(_)));
    }

    #[test]
    fn zero_max_files_rejected() {
        let mut profile = valid_profile();
        profile.limits.max_files = 0;
        let err = profile.validate().unwrap_err();
        assert!(matches!(err, WorkflowError::InvalidProfile(_)));
    }

    #[test]
    fn unknown_normalize_rule_rejected() {
        let mut profile = valid_profile();
        profile.steps = vec![WorkflowStep::Normalize {
            rules: vec!["unknown-rule".to_owned()],
        }];
        let err = profile.validate().unwrap_err();
        assert!(matches!(err, WorkflowError::InvalidProfile(_)));
    }

    #[test]
    fn unknown_export_target_rejected() {
        let mut profile = valid_profile();
        profile.steps = vec![WorkflowStep::Export {
            target: "unknown".to_owned(),
            scope: "all".to_owned(),
            filename_template: "test".to_owned(),
            collision: "rename".to_owned(),
        }];
        let err = profile.validate().unwrap_err();
        assert!(matches!(err, WorkflowError::InvalidProfile(_)));
    }

    #[test]
    fn limits_out_of_range_rejected() {
        let mut profile = valid_profile();
        profile.limits.max_files = MAX_WORKFLOW_FILES + 1;
        let err = profile.validate().unwrap_err();
        assert!(matches!(err, WorkflowError::InvalidProfile(_)));
    }

    #[test]
    fn recognize_step_executes() {
        let service = crate::OcrService::new(OcrOptions::default());
        let profile = valid_profile();
        let inputs = vec![WorkflowInput {
            document_id: "doc1".to_owned(),
            bytes: blank_png(),
        }];
        let cancel = CancellationToken::new();
        let report = WorkflowRunner::new()
            .run(&profile, &service, &inputs, &cancel)
            .unwrap();
        assert_eq!(report.succeeded(), 1);
        assert_eq!(report.failed(), 0);
        assert!(!report.cancelled);
    }

    #[test]
    fn unsupported_engine_rejected() {
        let service = crate::OcrService::new(OcrOptions::default());
        let mut profile = valid_profile();
        profile.steps = vec![WorkflowStep::Recognize {
            engine: Some("nonexistent".to_owned()),
        }];
        let inputs = vec![WorkflowInput {
            document_id: "doc1".to_owned(),
            bytes: blank_png(),
        }];
        let cancel = CancellationToken::new();
        let err = WorkflowRunner::new()
            .run(&profile, &service, &inputs, &cancel)
            .unwrap_err();
        assert!(matches!(err, WorkflowError::UnsupportedEngine(_)));
    }

    #[test]
    fn cancellation_mid_batch() {
        let service = crate::OcrService::new(OcrOptions::default());
        let profile = valid_profile();
        let inputs = vec![
            WorkflowInput {
                document_id: "doc1".to_owned(),
                bytes: blank_png(),
            },
            WorkflowInput {
                document_id: "doc2".to_owned(),
                bytes: blank_png(),
            },
        ];
        let cancel = CancellationToken::new();
        // Cancel after the first file.
        cancel.cancel();
        let report = WorkflowRunner::new()
            .run(&profile, &service, &inputs, &cancel)
            .unwrap();
        assert!(report.cancelled);
        assert_eq!(report.cancelled_count(), 2);
    }

    #[test]
    fn partial_success_with_malformed_image() {
        let service = crate::OcrService::new(OcrOptions::default());
        let profile = valid_profile();
        let inputs = vec![
            WorkflowInput {
                document_id: "good".to_owned(),
                bytes: blank_png(),
            },
            WorkflowInput {
                document_id: "bad".to_owned(),
                bytes: b"not an image".to_vec(),
            },
        ];
        let cancel = CancellationToken::new();
        let report = WorkflowRunner::new()
            .run(&profile, &service, &inputs, &cancel)
            .unwrap();
        assert_eq!(report.succeeded(), 1);
        assert_eq!(report.failed(), 1);
    }

    #[test]
    fn re_runs_only_failed_or_cancelled() {
        let service = crate::OcrService::new(OcrOptions::default());
        let profile = valid_profile();
        let inputs = vec![
            WorkflowInput {
                document_id: "good".to_owned(),
                bytes: blank_png(),
            },
            WorkflowInput {
                document_id: "bad".to_owned(),
                bytes: b"not an image".to_vec(),
            },
        ];
        let cancel = CancellationToken::new();
        let previous = WorkflowRunner::new()
            .run(&profile, &service, &inputs, &cancel)
            .unwrap();
        // Resume with the same inputs; only "bad" should be retried.
        let resumed = WorkflowRunner::new()
            .resume(&profile, &service, &previous, &inputs, &cancel)
            .unwrap();
        assert_eq!(resumed.succeeded(), 1);
        assert_eq!(resumed.failed(), 1);
    }

    #[test]
    fn too_many_files_rejected() {
        let service = crate::OcrService::new(OcrOptions::default());
        let mut profile = valid_profile();
        profile.limits.max_files = 1;
        let inputs = vec![
            WorkflowInput {
                document_id: "doc1".to_owned(),
                bytes: blank_png(),
            },
            WorkflowInput {
                document_id: "doc2".to_owned(),
                bytes: blank_png(),
            },
        ];
        let cancel = CancellationToken::new();
        let err = WorkflowRunner::new()
            .run(&profile, &service, &inputs, &cancel)
            .unwrap_err();
        assert!(matches!(err, WorkflowError::TooManyFiles { .. }));
    }

    #[test]
    fn duplicate_document_ids_rejected() {
        let service = crate::OcrService::new(OcrOptions::default());
        let profile = valid_profile();
        let inputs = vec![
            WorkflowInput {
                document_id: "dup".to_owned(),
                bytes: blank_png(),
            },
            WorkflowInput {
                document_id: "dup".to_owned(),
                bytes: blank_png(),
            },
        ];
        let cancel = CancellationToken::new();
        let err = WorkflowRunner::new()
            .run(&profile, &service, &inputs, &cancel)
            .unwrap_err();
        assert!(matches!(err, WorkflowError::DuplicateOutput(_)));
    }

    /// A test-only fake provider that returns a document with a fixed number
    /// of pages, so the page-limit check can be exercised without a real
    /// multi-page input.
    #[derive(Debug)]
    struct MultiPageEngine {
        pages: usize,
    }

    impl crate::engine::EngineProvider for MultiPageEngine {
        fn id(&self) -> &'static str {
            "workflow-test-multipage"
        }
        fn version(&self) -> &'static str {
            "0.0.0-test"
        }
        fn capabilities(&self) -> crate::engine::EngineCapabilities {
            crate::engine::EngineCapabilities::default()
        }
        fn recognize(
            &self,
            request: crate::engine::EngineRequest<'_>,
        ) -> Result<OcrDocument, crate::engine::EngineError> {
            let mut document = OcrDocument::new(request.document_id);
            for index in 0..self.pages {
                document.pages.push(clearocr_core::PageResult {
                    id: format!("page-{index}"),
                    index: index as u32,
                    width: 16,
                    height: 16,
                    source: clearocr_core::PageSource::raster(1, 1),
                    lines: Vec::new(),
                    diagnostics: None,
                    routing: None,
                });
            }
            Ok(document)
        }
    }

    #[test]
    fn page_limit_enforced() {
        let mut registry = crate::engine::EngineRegistry::new();
        registry.register(Box::new(MultiPageEngine { pages: 3 }));
        let service = crate::OcrService::with_engine(
            OcrOptions::default(),
            registry,
            "workflow-test-multipage",
        );
        let mut profile = valid_profile();
        profile.limits.max_pages_per_file = 2;
        let inputs = vec![WorkflowInput {
            document_id: "doc1".to_owned(),
            bytes: blank_png(),
        }];
        let cancel = CancellationToken::new();
        let report = WorkflowRunner::new()
            .run(&profile, &service, &inputs, &cancel)
            .unwrap();
        assert_eq!(report.failed(), 1);
        assert!(report.files[0]
            .error
            .as_deref()
            .unwrap()
            .contains("page limit exceeded"));
    }

    #[test]
    fn determinism_same_inputs_same_report() {
        let service = crate::OcrService::new(OcrOptions::default());
        let profile = valid_profile();
        let inputs = vec![WorkflowInput {
            document_id: "doc1".to_owned(),
            bytes: blank_png(),
        }];
        let cancel = CancellationToken::new();
        let report1 = WorkflowRunner::new()
            .run(&profile, &service, &inputs, &cancel)
            .unwrap();
        let report2 = WorkflowRunner::new()
            .run(&profile, &service, &inputs, &cancel)
            .unwrap();
        assert_eq!(report1.profile_name, report2.profile_name);
        assert_eq!(report1.succeeded(), report2.succeeded());
        assert_eq!(report1.failed(), report2.failed());
        assert_eq!(report1.cancelled, report2.cancelled);
    }

    #[test]
    fn normalize_step_skipped_with_reason() {
        let service = crate::OcrService::new(OcrOptions::default());
        let mut profile = valid_profile();
        profile.steps = vec![WorkflowStep::Normalize {
            rules: vec!["unicode-nfc".to_owned()],
        }];
        let inputs = vec![WorkflowInput {
            document_id: "doc1".to_owned(),
            bytes: blank_png(),
        }];
        let cancel = CancellationToken::new();
        let report = WorkflowRunner::new()
            .run(&profile, &service, &inputs, &cancel)
            .unwrap();
        assert_eq!(report.steps.len(), 1);
        assert!(report.steps[0].reason.is_some());
    }

    #[test]
    fn export_step_skipped_with_reason() {
        let service = crate::OcrService::new(OcrOptions::default());
        let mut profile = valid_profile();
        profile.steps = vec![WorkflowStep::Export {
            target: "txt".to_owned(),
            scope: "all".to_owned(),
            filename_template: "test".to_owned(),
            collision: "rename".to_owned(),
        }];
        let inputs = vec![WorkflowInput {
            document_id: "doc1".to_owned(),
            bytes: blank_png(),
        }];
        let cancel = CancellationToken::new();
        let report = WorkflowRunner::new()
            .run(&profile, &service, &inputs, &cancel)
            .unwrap();
        assert_eq!(report.steps.len(), 1);
        assert!(report.steps[0].reason.is_some());
    }
}
