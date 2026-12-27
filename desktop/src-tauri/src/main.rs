#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct OcrRequest {
    image_path: String,
}

#[derive(Serialize, Deserialize)]
struct OcrResponse {
    text: String,
}

#[tauri::command]
fn run_ocr(request: OcrRequest) -> Result<OcrResponse, String> {
    // Placeholder: call clearocr-app service in-process.
    // For now, return a stub response.
    Ok(OcrResponse {
        text: format!("OCR result for {}", request.image_path),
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
