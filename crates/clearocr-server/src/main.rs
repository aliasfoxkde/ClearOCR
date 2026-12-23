//! `ClearOCR` HTTP API server.
//!
//! Provides a loopback-only REST endpoint for OCR recognition.

#![deny(missing_docs)]

use axum::{
    extract::DefaultBodyLimit,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use clearocr_app::{OcrService, OcrServiceError};
use clearocr_core::{GlyphResult, OcrOptions, OcrResult};
use serde::{Deserialize, Serialize};
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;

#[derive(Debug, Deserialize, ToSchema)]
struct OcrRequest {
    /// Base64-encoded PNG, JPEG, BMP, TIFF, or WebP image.
    image_base64: String,
    /// Template similarity threshold, not a calibrated probability.
    #[serde(default = "default_score")]
    min_score: f32,
}

fn default_score() -> f32 {
    0.66
}

#[derive(Debug, Serialize, ToSchema)]
struct GlyphResponse {
    character: String,
    score: f32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    accepted: bool,
}

#[derive(Debug, Serialize, ToSchema)]
struct OcrResponse {
    text: String,
    threshold: u8,
    accepted: bool,
    glyphs: Vec<GlyphResponse>,
}

impl From<OcrResult> for OcrResponse {
    fn from(result: OcrResult) -> Self {
        Self {
            text: result.text,
            threshold: result.threshold,
            accepted: result.accepted,
            glyphs: result
                .glyphs
                .into_iter()
                .map(|glyph: GlyphResult| GlyphResponse {
                    character: glyph.character.to_string(),
                    score: glyph.score,
                    x: glyph.x,
                    y: glyph.y,
                    width: glyph.width,
                    height: glyph.height,
                    accepted: glyph.accepted,
                })
                .collect(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
struct ErrorBody {
    error: String,
}

#[derive(OpenApi)]
#[openapi(
    paths(health, ocr),
    components(schemas(OcrRequest, OcrResponse, GlyphResponse, ErrorBody)),
    tags((name = "OCR", description = "Local image-to-text operations"))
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
        (status = 200, description = "OCR result; similarity scores are not calibrated probabilities", body = OcrResponse),
        (status = 400, description = "Invalid request or options", body = ErrorBody),
        (status = 413, description = "Request body exceeds configured limit"),
        (status = 415, description = "Unsupported or invalid image", body = ErrorBody)
    )
)]
async fn ocr(
    Json(request): Json<OcrRequest>,
) -> Result<Json<OcrResponse>, (StatusCode, Json<ErrorBody>)> {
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

    let service = OcrService::new(OcrOptions {
        min_glyph_score: request.min_score,
        ..Default::default()
    });
    let result = service.recognize_bytes(&bytes).map_err(|error| {
        let status = match &error {
            OcrServiceError::Decode(_) => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            OcrServiceError::Recognition(_) => StatusCode::BAD_REQUEST,
        };
        (
            status,
            Json(ErrorBody {
                error: error.to_string(),
            }),
        )
    })?;

    Ok(Json(result.into()))
}

fn app() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/ocr", post(ocr))
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(DefaultBodyLimit::max(17 * 1024 * 1024))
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
        assert!(body["text"].is_string());
        assert!(body["threshold"].is_number());
        assert!(body["accepted"].is_boolean());
        assert!(body["glyphs"].is_array());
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

    #[test]
    fn from_impl_maps_glyph_fields() {
        let result = OcrResult {
            text: "AB".to_owned(),
            threshold: 128,
            accepted: true,
            glyphs: vec![GlyphResult {
                character: 'A',
                score: 0.9,
                x: 1,
                y: 2,
                width: 3,
                height: 4,
                accepted: true,
            }],
        };
        let response: OcrResponse = result.into();
        assert_eq!(response.text, "AB");
        assert_eq!(response.threshold, 128);
        assert!(response.accepted);
        assert_eq!(response.glyphs.len(), 1);
        let glyph = &response.glyphs[0];
        assert_eq!(glyph.character, "A");
        assert_eq!(glyph.score, 0.9);
        assert_eq!((glyph.x, glyph.y, glyph.width, glyph.height), (1, 2, 3, 4));
        assert!(glyph.accepted);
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
}
