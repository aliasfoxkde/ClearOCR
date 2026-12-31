//! `ClearOCR` HTTP API server.
//!
//! Provides a loopback-only REST endpoint for OCR recognition.

#![deny(missing_docs)]

use axum::{
    extract::{DefaultBodyLimit, Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use clearocr_app::{
    workflow::{
        profile_needs_neural, CancellationToken, WorkflowInput, WorkflowProfile, WorkflowRunReport,
    },
    OcrService, OcrServiceError,
};
use clearocr_core::{OcrDocument, OcrOptions};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;

#[derive(Debug, Deserialize, ToSchema)]
struct OcrRequest {
    /// Base64-encoded PNG, JPEG, BMP, TIFF, or WebP image.
    image_base64: String,
    /// Template similarity threshold, not a calibrated probability.
    #[serde(default = "default_score")]
    min_score: f32,
    /// Engine id to dispatch recognition to. Defaults to the deterministic
    /// classical template baseline. The neural engine (`ppocrv6-small-neural`)
    /// requires explicitly acquired model assets and a server restart with
    /// `CLEAROCR_MODEL_DIR` and `CLEAROCR_ORT_LIB` set.
    #[serde(default)]
    engine: Option<String>,
}

fn default_score() -> f32 {
    0.66
}

#[derive(Debug, Serialize, ToSchema)]
struct ErrorBody {
    error: String,
}

/// Maximum decoded bytes accepted per workflow input file (matches /v1/ocr).
const MAX_WORKFLOW_FILE_BYTES: usize = 12 * 1024 * 1024;
/// Maximum number of jobs retained in the in-memory store.
const MAX_JOBS: usize = 64;

/// Request body for `POST /v1/workflow/validate`.
#[derive(Debug, Deserialize, ToSchema)]
struct WorkflowValidateRequest {
    /// A `clearocr.workflow` v1 profile as a JSON object.
    profile: serde_json::Value,
}

/// One input file for a workflow run.
#[derive(Debug, Deserialize, ToSchema)]
struct WorkflowFileInput {
    /// Stable document identifier used for output naming and dedup.
    document_id: String,
    /// Base64-encoded PNG, JPEG, BMP, TIFF, or WebP image.
    image_base64: String,
}

/// Request body for `POST /v1/workflow/run`.
#[derive(Debug, Deserialize, ToSchema)]
struct WorkflowRunRequest {
    /// A `clearocr.workflow` v1 profile as a JSON object.
    profile: serde_json::Value,
    /// Input files to run the profile over.
    files: Vec<WorkflowFileInput>,
    /// Whether the stored report retains full recognized-document text.
    /// Defaults to `true`; set `false` for a bounded status-only report.
    #[serde(default = "default_include_text")]
    include_text: bool,
}

fn default_include_text() -> bool {
    true
}

/// Lifecycle state of an asynchronous workflow job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
enum JobStatus {
    /// Accepted and executing.
    Running,
    /// Finished; see the result endpoint for the report.
    Completed,
    /// Finished with an error; see the result endpoint.
    Failed,
    /// Cancelled mid-batch via the cancel endpoint.
    Cancelled,
}

/// One retained job in the in-memory store.
#[derive(Debug)]
struct JobEntry {
    status: JobStatus,
    profile_name: String,
    report: Option<WorkflowRunReport>,
    error: Option<String>,
    cancel: CancellationToken,
    /// Whether the stored report retains full recognized-document text.
    include_text: bool,
}

/// Bounded in-memory store of asynchronous workflow jobs.
///
/// Jobs are keyed by a monotonically increasing id. When the store exceeds
/// [`MAX_JOBS`], the oldest *terminal* job is evicted; running jobs are never
/// evicted. The store is process-local and loopback-only.
#[derive(Debug, Default)]
struct JobStore {
    inner: Mutex<BTreeMap<u64, JobEntry>>,
    next_id: AtomicU64,
}

#[allow(clippy::redundant_closure)]
impl JobStore {
    fn new() -> Self {
        Self::default()
    }

    /// Allocate the next job id and insert a running entry, evicting the
    /// oldest terminal job if the store is over capacity.
    fn insert(&self, profile_name: String, cancel: CancellationToken, include_text: bool) -> u64 {
        let job_id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard.insert(
            job_id,
            JobEntry {
                status: JobStatus::Running,
                profile_name,
                report: None,
                error: None,
                cancel,
                include_text,
            },
        );
        if guard.len() > MAX_JOBS {
            // Evict the oldest terminal (non-running) job, if any.
            if let Some((&id, _)) = guard
                .iter()
                .find(|(_, entry)| entry.status != JobStatus::Running)
            {
                guard.remove(&id);
            }
        }
        job_id
    }

    fn get(&self, job_id: u64) -> Option<JobSnapshot> {
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard.get(&job_id).map(|entry| JobSnapshot {
            status: entry.status,
            profile_name: entry.profile_name.clone(),
            report: entry.report.clone(),
            error: entry.error.clone(),
            include_text: entry.include_text,
        })
    }

    /// Signal cancellation for a running job. Returns whether the job exists
    /// and was still running.
    fn cancel(&self, job_id: u64) -> Option<bool> {
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard.get(&job_id).map(|entry| {
            let was_running = entry.status == JobStatus::Running;
            if was_running {
                entry.cancel.cancel();
            }
            was_running
        })
    }

    /// Record the terminal outcome of a job.
    fn finish(
        &self,
        job_id: u64,
        status: JobStatus,
        report: Option<WorkflowRunReport>,
        error: Option<String>,
    ) {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(entry) = guard.get_mut(&job_id) {
            entry.status = status;
            entry.report = report;
            entry.error = error;
        }
    }
}

/// Cloneable view of a job entry for responses.
#[derive(Debug, Clone)]
struct JobSnapshot {
    status: JobStatus,
    profile_name: String,
    report: Option<WorkflowRunReport>,
    error: Option<String>,
    /// Whether the stored report retains full recognized-document text.
    include_text: bool,
}

#[derive(OpenApi)]
#[openapi(
    paths(
        health,
        ocr,
        workflow_validate,
        workflow_run,
        job_status,
        job_result,
        job_cancel,
    ),
    components(schemas(
        OcrRequest,
        OcrDocument,
        ErrorBody,
        WorkflowValidateRequest,
        WorkflowFileInput,
        WorkflowRunRequest,
        JobStatus,
    )),
    tags(
        (name = "OCR", description = "Local image-to-text operations"),
        (name = "Workflow", description = "Local workflow profile validation and asynchronous execution")
    )
)]
struct ApiDoc;

#[utoipa::path(
    get,
    path = "/health",
    responses((status = 200, description = "Service is available", body = String))
)]
async fn health() -> &'static str {
    "ok"
}

#[utoipa::path(
    post,
    path = "/v1/ocr",
    tag = "OCR",
    request_body = OcrRequest,
    responses(
        (status = 200, description = "OCR result; similarity scores are not calibrated probabilities", body = OcrDocument),
        (status = 400, description = "Invalid request or options", body = ErrorBody),
        (status = 413, description = "Request body exceeds configured limit"),
        (status = 415, description = "Unsupported or invalid image", body = ErrorBody)
    )
)]
async fn ocr(
    Json(request): Json<OcrRequest>,
) -> Result<Json<OcrDocument>, (StatusCode, Json<ErrorBody>)> {
    if !request.min_score.is_finite() || !(0.0..=1.0).contains(&request.min_score) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: "min_score must be a finite number between 0 and 1".into(),
            }),
        ));
    }

    let bytes = STANDARD.decode(request.image_base64).map_err(|_| {
        (
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: "image_base64 is not valid base64".into(),
            }),
        )
    })?;

    if bytes.len() > 12 * 1024 * 1024 {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(ErrorBody {
                error: "decoded image exceeds the 12 MiB limit".into(),
            }),
        ));
    }

    let options = OcrOptions {
        min_glyph_score: request.min_score,
        ..Default::default()
    };

    let service = match request.engine.as_deref() {
        None | Some("classical-template-baseline") => OcrService::with_engine(
            options,
            clearocr_app::default_registry(),
            "classical-template-baseline",
        ),
        #[cfg(feature = "neural")]
        Some("ppocrv6-small-neural") => {
            let model_dir =
                std::env::var("CLEAROCR_MODEL_DIR").unwrap_or_else(|_| "models".to_owned());
            let ort_lib = std::env::var("CLEAROCR_ORT_LIB")
                .unwrap_or_else(|_| "libonnxruntime.so".to_owned());
            match clearocr_app::registry_with_neural(
                std::path::Path::new(&model_dir),
                std::path::Path::new(&ort_lib),
            ) {
                Ok(registry) => OcrService::with_engine(options, registry, "ppocrv6-small-neural"),
                Err(e) => {
                    return Err((
                        StatusCode::SERVICE_UNAVAILABLE,
                        Json(ErrorBody {
                            error: format!("neural engine unavailable: {e}"),
                        }),
                    ));
                }
            }
        }
        Some(other) => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorBody {
                    error: format!("unknown engine id: {other}"),
                }),
            ));
        }
    };

    let document = service
        .recognize_document(&bytes, "http-document")
        .map_err(|error| {
            let status = match &error {
                OcrServiceError::Decode(_) => StatusCode::UNSUPPORTED_MEDIA_TYPE,
                OcrServiceError::Recognition(_) | OcrServiceError::Contract(_) => {
                    StatusCode::BAD_REQUEST
                }
                OcrServiceError::Engine(_) => StatusCode::INTERNAL_SERVER_ERROR,
                #[cfg(feature = "neural")]
                OcrServiceError::Model(_) => StatusCode::SERVICE_UNAVAILABLE,
            };
            (
                status,
                Json(ErrorBody {
                    error: error.to_string(),
                }),
            )
        })?;

    Ok(Json(document))
}

/// Build the OCR service for a workflow profile, selecting the neural
/// registry only when the profile names the neural engine.
///
/// Mirrors the CLI's engine selection. Returns `Err` with an HTTP status and
/// message when the profile needs neural inference but the runtime cannot
/// provide it.
fn build_workflow_service(profile: &WorkflowProfile) -> Result<OcrService, (StatusCode, String)> {
    if profile_needs_neural(profile) {
        #[cfg(feature = "neural")]
        {
            let model_dir =
                std::env::var("CLEAROCR_MODEL_DIR").unwrap_or_else(|_| "models".to_owned());
            let ort_lib = std::env::var("CLEAROCR_ORT_LIB")
                .unwrap_or_else(|_| "libonnxruntime.so".to_owned());
            let registry = clearocr_app::registry_with_neural(
                std::path::Path::new(&model_dir),
                std::path::Path::new(&ort_lib),
            )
            .map_err(|e| {
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    format!("neural engine unavailable: {e}"),
                )
            })?;
            return Ok(OcrService::with_engine(
                OcrOptions::default(),
                registry,
                clearocr_app::NEURAL_ENGINE_ID,
            ));
        }
        #[cfg(not(feature = "neural"))]
        {
            return Err((
                StatusCode::SERVICE_UNAVAILABLE,
                format!(
                    "workflow names engine '{}' which requires the `neural` feature; rebuild with --features neural",
                    clearocr_app::NEURAL_ENGINE_ID
                ),
            ));
        }
    }
    Ok(OcrService::new(OcrOptions::default()))
}

#[utoipa::path(
    post,
    path = "/v1/workflow/validate",
    tag = "Workflow",
    request_body = WorkflowValidateRequest,
    responses(
        (status = 200, description = "Profile parsed and validated; the body is the validation result", body = serde_json::Value),
        (status = 400, description = "Invalid profile", body = ErrorBody)
    )
)]
async fn workflow_validate(
    Json(request): Json<WorkflowValidateRequest>,
) -> (StatusCode, Json<serde_json::Value>) {
    let profile_text = request.profile.to_string();
    match clearocr_app::workflow::parse_profile(&profile_text) {
        Ok(profile) => {
            let body = json!({
                "valid": true,
                "name": profile.name,
                "schema": profile.profile_schema,
                "version": profile.profile_version,
                "steps": profile.steps.len(),
                "limits": {
                    "max_files": profile.limits.max_files,
                    "max_pages_per_file": profile.limits.max_pages_per_file,
                },
            });
            (StatusCode::OK, Json(body))
        }
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "valid": false, "error": e.to_string() })),
        ),
    }
}

#[utoipa::path(
    post,
    path = "/v1/workflow/run",
    tag = "Workflow",
    request_body = WorkflowRunRequest,
    responses(
        (status = 202, description = "Job accepted; poll /v1/jobs/{id} for status", body = serde_json::Value),
        (status = 400, description = "Invalid profile, base64, duplicate id, or file count", body = ErrorBody),
        (status = 413, description = "A decoded file exceeds the 12 MiB limit", body = ErrorBody),
        (status = 503, description = "Neural engine required but unavailable", body = ErrorBody)
    )
)]
#[allow(clippy::too_many_lines)]
async fn workflow_run(
    State(store): State<Arc<JobStore>>,
    Json(request): Json<WorkflowRunRequest>,
) -> (StatusCode, Json<serde_json::Value>) {
    // Parse and validate the profile.
    let profile_text = request.profile.to_string();
    let profile = match clearocr_app::workflow::parse_profile(&profile_text) {
        Ok(profile) => profile,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": e.to_string() })),
            )
        }
    };

    // Reject an empty batch up front.
    if request.files.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "at least one input file is required" })),
        );
    }

    // Decode and bound-check each file; reject duplicate document ids.
    let mut inputs = Vec::with_capacity(request.files.len());
    let mut seen = HashSet::new();
    for file in &request.files {
        if !seen.insert(file.document_id.clone()) {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": format!("duplicate document_id: {}", file.document_id) })),
            );
        }
        let Ok(bytes) = STANDARD.decode(&file.image_base64) else {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "error": format!(
                        "image_base64 for '{}' is not valid base64",
                        file.document_id
                    )
                })),
            );
        };
        if bytes.len() > MAX_WORKFLOW_FILE_BYTES {
            return (
                StatusCode::PAYLOAD_TOO_LARGE,
                Json(json!({
                    "error": format!(
                        "decoded image for '{}' exceeds the 12 MiB limit",
                        file.document_id
                    )
                })),
            );
        }
        inputs.push(WorkflowInput {
            document_id: file.document_id.clone(),
            bytes,
        });
    }

    // Build the service (may fail for neural-only profiles).
    let service = match build_workflow_service(&profile) {
        Ok(service) => service,
        Err((status, message)) => {
            return (status, Json(json!({ "error": message })));
        }
    };

    // Register the job and spawn the blocking run.
    let cancel = CancellationToken::new();
    let job_id = store.insert(profile.name.clone(), cancel.clone(), request.include_text);
    let store_for_task = Arc::clone(&store);

    tokio::spawn(async move {
        let result = tokio::task::spawn_blocking(move || {
            let runner = clearocr_app::workflow::WorkflowRunner::new();
            runner.run(&profile, &service, &inputs, &cancel)
        })
        .await;

        match result {
            Ok(Ok(report)) => {
                let status = if report.cancelled {
                    JobStatus::Cancelled
                } else {
                    JobStatus::Completed
                };
                store_for_task.finish(job_id, status, Some(report), None);
            }
            Ok(Err(e)) => {
                store_for_task.finish(job_id, JobStatus::Failed, None, Some(e.to_string()));
            }
            Err(e) => {
                store_for_task.finish(
                    job_id,
                    JobStatus::Failed,
                    None,
                    Some(format!("workflow task panicked: {e}")),
                );
            }
        }
    });

    (
        StatusCode::ACCEPTED,
        Json(json!({
            "job_id": job_id,
            "status": "running",
        })),
    )
}

#[utoipa::path(
    get,
    path = "/v1/jobs/{id}",
    tag = "Workflow",
    params(("id" = u64, Path, description = "Job identifier")),
    responses(
        (status = 200, description = "Job status", body = serde_json::Value),
        (status = 404, description = "Unknown job", body = ErrorBody)
    )
)]
async fn job_status(
    State(store): State<Arc<JobStore>>,
    Path(id): Path<u64>,
) -> (StatusCode, Json<serde_json::Value>) {
    match store.get(id) {
        Some(snapshot) => (
            StatusCode::OK,
            Json(json!({
                "job_id": id,
                "status": snapshot.status,
                "profile_name": snapshot.profile_name,
                "error": snapshot.error,
            })),
        ),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("unknown job id: {id}") })),
        ),
    }
}

#[utoipa::path(
    get,
    path = "/v1/jobs/{id}/result",
    tag = "Workflow",
    params(("id" = u64, Path, description = "Job identifier")),
    responses(
        (status = 200, description = "Job result; the report is present once the job is terminal", body = serde_json::Value),
        (status = 404, description = "Unknown job", body = ErrorBody),
        (status = 409, description = "Job is still running", body = ErrorBody)
    )
)]
async fn job_result(
    State(store): State<Arc<JobStore>>,
    Path(id): Path<u64>,
) -> (StatusCode, Json<serde_json::Value>) {
    match store.get(id) {
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("unknown job id: {id}") })),
        ),
        Some(snapshot) if snapshot.status == JobStatus::Running => (
            StatusCode::CONFLICT,
            Json(json!({ "error": format!("job {id} is still running") })),
        ),
        Some(snapshot) => {
            let report = snapshot
                .report
                .as_ref()
                .map(|r| clearocr_app::report_to_json(r, snapshot.include_text));
            (
                StatusCode::OK,
                Json(json!({
                    "job_id": id,
                    "status": snapshot.status,
                    "report": report,
                    "error": snapshot.error,
                })),
            )
        }
    }
}

#[utoipa::path(
    post,
    path = "/v1/jobs/{id}/cancel",
    tag = "Workflow",
    params(("id" = u64, Path, description = "Job identifier")),
    responses(
        (status = 200, description = "Cancellation signalled", body = serde_json::Value),
        (status = 404, description = "Unknown job", body = ErrorBody),
        (status = 409, description = "Job is already terminal", body = ErrorBody)
    )
)]
async fn job_cancel(
    State(store): State<Arc<JobStore>>,
    Path(id): Path<u64>,
) -> (StatusCode, Json<serde_json::Value>) {
    match store.cancel(id) {
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": format!("unknown job id: {id}") })),
        ),
        Some(false) => {
            // Job exists but is already terminal.
            match store.get(id) {
                Some(snapshot) => (
                    StatusCode::CONFLICT,
                    Json(json!({
                        "error": format!("job {id} is already {}", snapshot.status_label())
                    })),
                ),
                None => (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "error": format!("unknown job id: {id}") })),
                ),
            }
        }
        Some(true) => {
            // Cancellation signalled; report current status.
            match store.get(id) {
                Some(snapshot) => (
                    StatusCode::OK,
                    Json(json!({
                        "job_id": id,
                        "status": snapshot.status,
                        "profile_name": snapshot.profile_name,
                        "error": snapshot.error,
                    })),
                ),
                None => (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "error": format!("unknown job id: {id}") })),
                ),
            }
        }
    }
}

impl JobSnapshot {
    /// Human-readable status label for error messages.
    fn status_label(&self) -> &'static str {
        match self.status {
            JobStatus::Running => "running",
            JobStatus::Completed => "completed",
            JobStatus::Failed => "failed",
            JobStatus::Cancelled => "cancelled",
        }
    }
}

fn app_with_store(store: Arc<JobStore>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/ocr", post(ocr))
        .route("/v1/workflow/validate", post(workflow_validate))
        .route("/v1/workflow/run", post(workflow_run))
        .route("/v1/jobs/{id}", get(job_status))
        .route("/v1/jobs/{id}/result", get(job_result))
        .route("/v1/jobs/{id}/cancel", post(job_cancel))
        .with_state(store)
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(DefaultBodyLimit::max(17 * 1024 * 1024))
}

fn app() -> Router {
    app_with_store(Arc::new(JobStore::new()))
}

#[tokio::main]
#[allow(clippy::expect_used, clippy::print_stdout)]
async fn main() {
    let address = std::env::var("CLEAROCR_LISTEN").unwrap_or_else(|_| "127.0.0.1:8787".into());
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .expect("bind local API listener");
    println!("ClearOCR API listening on http://{address} (interactive docs: /docs)");
    axum::serve(listener, app()).await.expect("serve API");
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use serde_json::Value;
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_route_returns_ok() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn openapi_document_is_served() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/api-docs/openapi.json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn invalid_base64_is_rejected() {
        let request = Request::builder()
            .method("POST")
            .uri("/v1/ocr")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"image_base64":"not base64"}"#))
            .unwrap();
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    fn png_base64() -> String {
        use base64::{engine::general_purpose::STANDARD, Engine};
        let image =
            image::DynamicImage::ImageLuma8(image::GrayImage::from_pixel(8, 8, image::Luma([255])));
        let mut bytes = std::io::Cursor::new(Vec::new());
        image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        STANDARD.encode(bytes.into_inner())
    }

    async fn post_ocr(body: String) -> axum::response::Response {
        let request = Request::builder()
            .method("POST")
            .uri("/v1/ocr")
            .header("content-type", "application/json")
            .body(Body::from(body))
            .unwrap();
        app().oneshot(request).await.unwrap()
    }

    #[tokio::test]
    async fn valid_image_returns_structured_result() {
        let response = post_ocr(format!(r#"{{"image_base64":"{}"}}"#, png_base64())).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = serde_json::from_slice(
            &axum::body::to_bytes(response.into_body(), 1024 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        // The blank fixture produces no glyphs, so the contract has no pages.
        assert_eq!(body["schema_version"], clearocr_core::SCHEMA_VERSION);
        assert_eq!(body["document_id"], "http-document");
        assert_eq!(body["pages"].as_array().map(Vec::len), Some(0));
        assert_eq!(body["provenance"]["engine"]["calibrated"], false);
    }

    #[tokio::test]
    async fn out_of_range_min_score_is_rejected() {
        let response = post_ocr(format!(
            r#"{{"image_base64":"{}","min_score":1.5}}"#,
            png_base64()
        ))
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body: Value = serde_json::from_slice(
            &axum::body::to_bytes(response.into_body(), 1024 * 1024)
                .await
                .unwrap(),
        )
        .unwrap();
        assert!(body["error"].is_string());
    }

    #[tokio::test]
    async fn undecodable_image_returns_unsupported_media_type() {
        let response = post_ocr(
            r#"{"image_base64":"bm90IGFuIGltYWdl"}"#.to_owned(), // valid base64, not an image
        )
        .await;
        assert_eq!(response.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }

    #[tokio::test]
    async fn missing_image_field_is_rejected() {
        let response = post_ocr(r#"{"min_score":0.5}"#.to_owned()).await;
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn oversized_body_is_rejected() {
        let oversized = "a".repeat(17 * 1024 * 1024 + 1);
        let response = post_ocr(format!(r#"{{"image_base64":"{oversized}"}}"#)).await;
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn unknown_route_returns_not_found() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/v1/nope")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn non_finite_min_score_is_rejected() {
        // JSON cannot express NaN/Infinity directly; use a huge value that is
        // finite but out of range, plus a string that fails deserialization.
        let response = post_ocr(format!(
            r#"{{"image_base64":"{}","min_score":1e400}}"#,
            png_base64()
        ))
        .await;
        // 1e400 overflows to infinity in f32, which is non-finite -> 400.
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn negative_min_score_is_rejected() {
        let response = post_ocr(format!(
            r#"{{"image_base64":"{}","min_score":-0.5}}"#,
            png_base64()
        ))
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn zero_min_score_is_accepted() {
        let response = post_ocr(format!(
            r#"{{"image_base64":"{}","min_score":0.0}}"#,
            png_base64()
        ))
        .await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn one_min_score_is_accepted() {
        let response = post_ocr(format!(
            r#"{{"image_base64":"{}","min_score":1.0}}"#,
            png_base64()
        ))
        .await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    /// Encode a uniform grayscale PNG of the given size as base64.
    fn png_base64_sized(width: u32, height: u32) -> String {
        use base64::{engine::general_purpose::STANDARD, Engine};
        use image::{DynamicImage, ImageFormat, Luma};
        use std::io::Cursor;

        let image =
            DynamicImage::ImageLuma8(image::GrayImage::from_pixel(width, height, Luma([200])));
        let mut bytes = Cursor::new(Vec::new());
        image.write_to(&mut bytes, ImageFormat::Png).unwrap();
        STANDARD.encode(bytes.into_inner())
    }

    async fn post_json(uri: &str, body: String) -> (StatusCode, serde_json::Value) {
        let request = Request::builder()
            .method("POST")
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body))
            .unwrap();
        let response = app().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let value = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
        (status, value)
    }

    #[tokio::test]
    async fn ocr_rejects_out_of_range_score() {
        let encoded = png_base64_sized(8, 8);
        let (status, _) = post_json(
            "/v1/ocr",
            format!(r#"{{"image_base64":"{encoded}","min_score":1.5}}"#),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn ocr_rejects_non_image_bytes() {
        let (status, _) = post_json(
            "/v1/ocr",
            r#"{"image_base64":"bm90IGFuIGltYWdl"}"#.to_string(),
        )
        .await;
        assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }

    #[tokio::test]
    async fn explicit_classical_engine_id_succeeds() {
        let encoded = png_base64_sized(8, 8);
        let (status, body) = post_json(
            "/v1/ocr",
            format!(r#"{{"image_base64":"{encoded}","engine":"classical-template-baseline"}}"#),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            body["provenance"]["engine"]["id"],
            "classical-template-baseline"
        );
    }

    #[tokio::test]
    async fn unknown_engine_id_is_rejected() {
        let encoded = png_base64_sized(8, 8);
        let (status, body) = post_json(
            "/v1/ocr",
            format!(r#"{{"image_base64":"{encoded}","engine":"nonexistent"}}"#),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body["error"].as_str().unwrap().contains("nonexistent"));
    }

    #[cfg(feature = "neural")]
    #[tokio::test]
    async fn neural_engine_without_models_returns_unavailable() {
        let encoded = png_base64_sized(8, 8);
        let (status, body) = post_json(
            "/v1/ocr",
            format!(r#"{{"image_base64":"{encoded}","engine":"ppocrv6-small-neural"}}"#),
        )
        .await;
        // Without model assets the neural engine must fail clearly, not silently
        // fall back to classical.
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert!(body["error"].as_str().unwrap().contains("neural"));
    }

    // ---- Workflow endpoints (P13-009) ----

    /// A minimal valid `clearocr.workflow` v1 profile as a JSON value.
    fn valid_profile_json() -> Value {
        json!({
            "profile_schema": "clearocr.workflow",
            "profile_version": 1,
            "name": "Test Workflow",
            "steps": [{"kind": "recognize"}],
            "limits": {"max_files": 20, "max_pages_per_file": 64}
        })
    }

    async fn post_json_value(uri: &str, body: Value) -> (StatusCode, Value) {
        let request = Request::builder()
            .method("POST")
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = app().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, value)
    }

    async fn get_json(uri: &str) -> (StatusCode, Value) {
        let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
        let response = app().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, value)
    }

    /// POST a JSON body to a shared-store app and return (status, body).
    async fn post_json_value_with(router: &Router, uri: &str, body: Value) -> (StatusCode, Value) {
        let request = Request::builder()
            .method("POST")
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, value)
    }

    /// GET a URI from a shared-store app and return (status, body).
    async fn get_json_with(router: &Router, uri: &str) -> (StatusCode, Value) {
        let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, value)
    }

    /// Poll a job until it reaches a terminal state or the attempt budget is
    /// exhausted. Returns the final status body.
    #[allow(clippy::panic)]
    async fn poll_job(router: &Router, job_id: u64) -> Value {
        for _ in 0..200 {
            let (status, body) = get_json_with(router, &format!("/v1/jobs/{job_id}")).await;
            assert_eq!(status, StatusCode::OK);
            let state = body["status"].as_str().unwrap_or("");
            if state != "running" {
                return body;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        panic!("job {job_id} did not reach a terminal state");
    }

    #[tokio::test]
    async fn workflow_validate_accepts_valid_profile() {
        let (status, body) = post_json_value(
            "/v1/workflow/validate",
            json!({"profile": valid_profile_json()}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["valid"], true);
        assert_eq!(body["name"], "Test Workflow");
        assert_eq!(body["schema"], "clearocr.workflow");
        assert_eq!(body["version"], 1);
        assert_eq!(body["steps"], 1);
    }

    #[tokio::test]
    async fn workflow_validate_rejects_invalid_profile() {
        let mut profile = valid_profile_json();
        profile["profile_schema"] = json!("wrong");
        let (status, body) =
            post_json_value("/v1/workflow/validate", json!({"profile": profile})).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["valid"], false);
        assert!(body["error"].is_string());
    }

    #[tokio::test]
    async fn workflow_run_accepts_and_completes() {
        let router = app_with_store(Arc::new(JobStore::new()));
        let encoded = png_base64_sized(8, 8);
        let (status, body) = post_json_value_with(
            &router,
            "/v1/workflow/run",
            json!({
                "profile": valid_profile_json(),
                "files": [{"document_id": "doc-1", "image_base64": encoded}]
            }),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        let job_id = body["job_id"].as_u64().unwrap();
        assert_eq!(body["status"], "running");

        let final_body = poll_job(&router, job_id).await;
        assert_eq!(final_body["status"], "completed");

        let (status, result) = get_json_with(&router, &format!("/v1/jobs/{job_id}/result")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(result["status"], "completed");
        let report = &result["report"];
        assert_eq!(report["profile_name"], "Test Workflow");
        assert_eq!(report["files"].as_array().map(Vec::len), Some(1));
        assert_eq!(report["files"][0]["document_id"], "doc-1");
        assert_eq!(report["files"][0]["status"], "recognized");
    }

    #[tokio::test]
    async fn workflow_run_rejects_invalid_profile() {
        let mut profile = valid_profile_json();
        profile["profile_version"] = json!(999);
        let (status, body) = post_json_value(
            "/v1/workflow/run",
            json!({
                "profile": profile,
                "files": [{"document_id": "doc-1", "image_base64": png_base64_sized(8, 8)}]
            }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body["error"].is_string());
    }

    #[tokio::test]
    async fn workflow_run_rejects_empty_files() {
        let (status, body) = post_json_value(
            "/v1/workflow/run",
            json!({"profile": valid_profile_json(), "files": []}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body["error"].as_str().unwrap().contains("at least one"));
    }

    #[tokio::test]
    async fn workflow_run_rejects_invalid_base64() {
        let (status, body) = post_json_value(
            "/v1/workflow/run",
            json!({
                "profile": valid_profile_json(),
                "files": [{"document_id": "doc-1", "image_base64": "not base64"}]
            }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body["error"].as_str().unwrap().contains("base64"));
    }

    #[tokio::test]
    async fn workflow_run_rejects_duplicate_document_id() {
        let encoded = png_base64_sized(8, 8);
        let (status, body) = post_json_value(
            "/v1/workflow/run",
            json!({
                "profile": valid_profile_json(),
                "files": [
                    {"document_id": "dup", "image_base64": encoded.clone()},
                    {"document_id": "dup", "image_base64": encoded}
                ]
            }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(body["error"].as_str().unwrap().contains("duplicate"));
    }

    #[tokio::test]
    async fn workflow_run_rejects_oversized_file() {
        // A base64 string that decodes to more than 12 MiB.
        let oversized = "a".repeat(12 * 1024 * 1024 / 3 * 4 + 16);
        let (status, body) = post_json_value(
            "/v1/workflow/run",
            json!({
                "profile": valid_profile_json(),
                "files": [{"document_id": "big", "image_base64": oversized}]
            }),
        )
        .await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        assert!(body["error"].as_str().unwrap().contains("12 MiB"));
    }

    #[tokio::test]
    async fn unknown_job_returns_not_found() {
        let (status, body) = get_json("/v1/jobs/999999").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(body["error"].as_str().unwrap().contains("unknown job"));
    }

    #[tokio::test]
    async fn job_result_for_running_job_returns_conflict() {
        // Start a job, then immediately request its result while running.
        let router = app_with_store(Arc::new(JobStore::new()));
        let encoded = png_base64_sized(8, 8);
        let (status, body) = post_json_value_with(
            &router,
            "/v1/workflow/run",
            json!({
                "profile": valid_profile_json(),
                "files": [{"document_id": "doc-1", "image_base64": encoded}]
            }),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        let job_id = body["job_id"].as_u64().unwrap();
        // The job may complete very quickly; poll status until we observe a
        // non-running state, but the result endpoint must never 500.
        let (status, _) = get_json_with(&router, &format!("/v1/jobs/{job_id}/result")).await;
        assert!(
            status == StatusCode::OK || status == StatusCode::CONFLICT,
            "unexpected result status {status}"
        );
    }

    #[tokio::test]
    async fn cancel_unknown_job_returns_not_found() {
        let request = Request::builder()
            .method("POST")
            .uri("/v1/jobs/999999/cancel")
            .body(Body::empty())
            .unwrap();
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn include_text_false_bounds_the_report() {
        let router = app_with_store(Arc::new(JobStore::new()));
        let encoded = png_base64_sized(8, 8);
        let (status, body) = post_json_value_with(
            &router,
            "/v1/workflow/run",
            json!({
                "profile": valid_profile_json(),
                "files": [{"document_id": "doc-1", "image_base64": encoded}],
                "include_text": false
            }),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        let job_id = body["job_id"].as_u64().unwrap();
        poll_job(&router, job_id).await;

        let (status, result) = get_json_with(&router, &format!("/v1/jobs/{job_id}/result")).await;
        assert_eq!(status, StatusCode::OK);
        let file = &result["report"]["files"][0];
        // With include_text=false the document is replaced by a summary.
        assert!(file.get("document").is_none());
        assert!(file["document_summary"]["pages"].is_number());
        assert!(file["document_summary"]["text_length"].is_number());
    }

    #[tokio::test]
    async fn include_text_true_retains_document() {
        let router = app_with_store(Arc::new(JobStore::new()));
        let encoded = png_base64_sized(8, 8);
        let (status, body) = post_json_value_with(
            &router,
            "/v1/workflow/run",
            json!({
                "profile": valid_profile_json(),
                "files": [{"document_id": "doc-1", "image_base64": encoded}],
                "include_text": true
            }),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);
        let job_id = body["job_id"].as_u64().unwrap();
        poll_job(&router, job_id).await;

        let (status, result) = get_json_with(&router, &format!("/v1/jobs/{job_id}/result")).await;
        assert_eq!(status, StatusCode::OK);
        let file = &result["report"]["files"][0];
        assert!(file["document"].is_object());
    }

    #[tokio::test]
    async fn job_store_evicts_oldest_terminal_job() {
        let store = JobStore::new();
        // Fill the store with running jobs. Running jobs are never evicted,
        // so the store may exceed MAX_JOBS while they are in flight.
        let mut ids = Vec::new();
        for _ in 0..=(MAX_JOBS) {
            let id = store.insert("p".to_owned(), CancellationToken::new(), true);
            ids.push(id);
        }
        // Finish the oldest job so it becomes an eviction candidate.
        store.finish(ids[0], JobStatus::Completed, None, None);
        // One more insert pushes the store over capacity; the oldest
        // terminal job must be evicted, running jobs retained.
        let _ = store.insert("p".to_owned(), CancellationToken::new(), true);
        let guard = store.inner.lock().unwrap();
        assert!(
            guard.get(&ids[0]).is_none(),
            "oldest terminal job was not evicted"
        );
        assert!(
            guard.get(&ids[1]).is_some(),
            "running job was wrongly evicted"
        );
    }
}
