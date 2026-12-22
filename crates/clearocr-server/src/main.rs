use axum::{
    extract::DefaultBodyLimit,
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use clearocr_core::{recognize, OcrOptions};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct OcrRequest {
    image_base64: String,
    #[serde(default = "default_score")]
    min_score: f32,
}

fn default_score() -> f32 {
    0.66
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

async fn health() -> &'static str {
    "ok"
}

async fn ocr(
    Json(request): Json<OcrRequest>,
) -> Result<Json<clearocr_core::OcrResult>, (StatusCode, Json<ErrorBody>)> {
    if !(0.0..=1.0).contains(&request.min_score) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: "min_score must be between 0 and 1".into(),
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
    let image = image::load_from_memory(&bytes).map_err(|_| {
        (
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Json(ErrorBody {
                error: "unsupported or invalid image".into(),
            }),
        )
    })?;
    let result = recognize(
        &image,
        &OcrOptions {
            min_glyph_score: request.min_score,
            ..Default::default()
        },
    )
    .map_err(|error| {
        (
            StatusCode::BAD_REQUEST,
            Json(ErrorBody {
                error: error.to_string(),
            }),
        )
    })?;

    Ok(Json(result))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/ocr", post(ocr))
        .layer(DefaultBodyLimit::max(12 * 1024 * 1024));
    let address =
        std::env::var("CLEAROCR_LISTEN").unwrap_or_else(|_| "127.0.0.1:8787".into());
    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .expect("bind local API listener");
    println!("ClearOCR API listening on http://{address}");
    axum::serve(listener, app).await.expect("serve API");
}
