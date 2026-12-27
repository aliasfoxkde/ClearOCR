#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};

/// Request payload for the `run_ocr` command.
#[derive(Serialize, Deserialize)]
struct OcrRequest {
    image_path: String,
}

/// Response payload for the `run_ocr` command.
#[derive(Serialize, Deserialize)]
struct OcrResponse {
    text: String,
    line_count: usize,
}

/// Run deterministic OCR on a local image file using the shared
/// `clearocr-app` service (ADR-0002/ADR-0007: no second OCR implementation).
///
/// The desktop host is a thin adapter: it reads the file, delegates to the
/// same `OcrService` the CLI/HTTP/MCP adapters use, and returns the result.
/// No network access, no telemetry, local-only by construction.
#[tauri::command]
fn run_ocr(request: OcrRequest) -> Result<OcrResponse, String> {
    let bytes = std::fs::read(&request.image_path)
        .map_err(|e| format!("failed to read {}: {e}", request.image_path))?;

    let service = clearocr_app::OcrService::new(clearocr_core::OcrOptions::default());
    let document = service
        .recognize_document(&bytes, "desktop-document")
        .map_err(|e| e.to_string())?;

    let line_count = document.pages.iter().map(|p| p.lines.len()).sum();

    Ok(OcrResponse {
        text: document.text(),
        line_count,
    })
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![run_ocr])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}