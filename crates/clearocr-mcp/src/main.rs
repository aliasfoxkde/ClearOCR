//! `ClearOCR` MCP (Model Context Protocol) stdio adapter.
//!
//! Exposes OCR recognition as an MCP tool over stdio.

#![deny(missing_docs)]

use base64::{engine::general_purpose::STANDARD, Engine};
use clearocr_app::OcrService;
use clearocr_core::OcrOptions;
use serde_json::{json, Value};
use std::io::{self, Write};

const MAX_LINE_BYTES: usize = 20 * 1024 * 1024;
const PROTOCOL_VERSION: &str = "2025-11-25";

#[allow(clippy::needless_pass_by_value)]
fn response(id: &Value, result: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    })
}

fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message
        }
    })
}

/// Engine ids advertised in the tool schema and capabilities resource.
/// Lean builds (no `neural` feature) only offer the deterministic engine.
fn engine_ids() -> Vec<&'static str> {
    let mut ids = vec!["classical-template-baseline"];
    #[cfg(feature = "neural")]
    ids.push("ppocrv6-small-neural");
    ids
}

fn engine_description() -> &'static str {
    #[cfg(feature = "neural")]
    {
        "Engine id: 'classical-template-baseline' (default) or 'ppocrv6-small-neural' (requires model assets)"
    }
    #[cfg(not(feature = "neural"))]
    {
        "Engine id: 'classical-template-baseline' (default; neural engine not compiled in)"
    }
}

#[allow(clippy::unwrap_used, clippy::too_many_lines)]
fn handle(message: &Value) -> Option<Value> {
    if message.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Some(error(
            message.get("id").unwrap_or(&Value::Null),
            -32600,
            "Invalid JSON-RPC request",
        ));
    }

    let method = message.get("method")?.as_str()?;
    let request_id = message.get("id").unwrap_or(&Value::Null);

    #[allow(clippy::needless_borrow)]
    match method {
        "notifications/initialized" | "notifications/cancelled" => None,
        "initialize" => Some(response(
            &request_id,
            json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": {"tools": {}, "resources": {}},
                "serverInfo": {
                    "name": "clearocr",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }),
        )),
        "ping" => Some(response(&request_id, json!({}))),
        "tools/list" => Some(response(
            &request_id,
            json!({
                "tools": [{
                    "name": "ocr_image",
                    "description": "Run local deterministic OCR on a base64 image. Scope is clean high-contrast Latin letters (upper and lower case) and digits; ambiguous glyphs are marked rejected.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "image_base64": {
                                "type": "string",
                                "description": "Base64 PNG, JPEG, BMP, TIFF, or WebP"
                            },
                            "min_score": {
                                "type": "number",
                                "minimum": 0,
                                "maximum": 1,
                                "default": 0.66
                            },
                            "engine": {
                                "type": "string",
                                "description": engine_description(),
                                "enum": engine_ids()
                            }
                        },
                        "required": ["image_base64"],
                        "additionalProperties": false
                    }
                }]
            }),
        )),
        "resources/list" => Some(response(
            &request_id,
            json!({
                "resources": [{
                    "uri": "clearocr://capabilities",
                    "name": "ClearOCR capabilities",
                    "mimeType": "application/json",
                    "description": "Current engine scope and limitations."
                }]
            }),
        )),
        "resources/read" => {
            let uri = message
                .pointer("/params/uri")
                .and_then(Value::as_str)
                .unwrap_or("");
            if uri != "clearocr://capabilities" {
                return Some(error(request_id, -32602, "Unknown resource URI"));
            }

            let data = json!({
                "engine": "classical-template-baseline",
                "engines": engine_ids(),
                "scripts": ["Latin uppercase", "Latin lowercase", "digits"],
                "handwriting": false,
                "multilingual": false,
                "neural_fallback": true,
                "confidence": "uncalibrated template similarity; rejected glyphs require review"
            });
            Some(response(
                &request_id,
                json!({
                    "contents": [{
                        "uri": uri,
                        "mimeType": "application/json",
                        "text": data.to_string()
                    }]
                }),
            ))
        }
        "tools/call" => {
            let params = message.get("params").cloned().unwrap_or(Value::Null);
            if params.get("name").and_then(Value::as_str) != Some("ocr_image") {
                return Some(error(&request_id, -32602, "Unknown tool"));
            }

            let args = params.get("arguments").cloned().unwrap_or(Value::Null);
            let Some(encoded) = args.get("image_base64").and_then(Value::as_str) else {
                return Some(error(&request_id, -32602, "image_base64 is required"));
            };
            if encoded.len() > 16 * 1024 * 1024 {
                return Some(error(
                    &request_id,
                    -32602,
                    "Encoded image exceeds the 16 MiB limit",
                ));
            }

            let score = args
                .get("min_score")
                .and_then(Value::as_f64)
                .unwrap_or(0.66) as f32;
            if !score.is_finite() || !(0.0..=1.0).contains(&score) {
                return Some(error(
                    &request_id,
                    -32602,
                    "min_score must be finite and between 0 and 1",
                ));
            }

            let Ok(bytes) = STANDARD.decode(encoded) else {
                return Some(error(&request_id, -32602, "Invalid base64 image"));
            };

            let engine = args
                .get("engine")
                .and_then(Value::as_str)
                .unwrap_or("classical-template-baseline");

            let options = OcrOptions {
                min_glyph_score: score,
                ..Default::default()
            };

            let service = match engine {
                "classical-template-baseline" => {
                    OcrService::with_engine(options, clearocr_app::default_registry(), engine)
                }
                #[cfg(feature = "neural")]
                "ppocrv6-small-neural" => {
                    let model_dir =
                        std::env::var("CLEAROCR_MODEL_DIR").unwrap_or_else(|_| "models".to_owned());
                    let ort_lib = std::env::var("CLEAROCR_ORT_LIB")
                        .unwrap_or_else(|_| "libonnxruntime.so".to_owned());
                    match clearocr_app::registry_with_neural(
                        std::path::Path::new(&model_dir),
                        std::path::Path::new(&ort_lib),
                    ) {
                        Ok(registry) => {
                            OcrService::with_engine(options, registry, "ppocrv6-small-neural")
                        }
                        Err(e) => {
                            return Some(error(
                                &request_id,
                                -32603,
                                &format!("neural engine unavailable: {e}"),
                            ));
                        }
                    }
                }
                other => {
                    return Some(error(
                        &request_id,
                        -32602,
                        &format!("unknown engine id: {other}"),
                    ));
                }
            };

            match service.recognize_document(&bytes, "mcp-document") {
                Ok(document) => Some(response(
                    &request_id,
                    json!({
                        "content": [{"type": "text", "text": document.text()}],
                        "structuredContent": document,
                        "isError": false
                    }),
                )),
                Err(error_value) => Some(response(
                    &request_id,
                    json!({
                        "content": [{"type": "text", "text": error_value.to_string()}],
                        "isError": true
                    }),
                )),
            }
        }
        _ => Some(error(&request_id, -32601, "Method not found")),
    }
}

fn read_bounded_line<R: std::io::BufRead>(reader: &mut R) -> io::Result<Option<String>> {
    use std::io::ErrorKind;

    let mut bytes = Vec::with_capacity(4096);
    #[allow(clippy::unwrap_used)]
    loop {
        let (chunk, consumed, complete, overflow, eof) = {
            let buffer = reader.fill_buf()?;
            if buffer.is_empty() {
                (Vec::new(), 0, false, false, true)
            } else {
                let newline = buffer.iter().position(|byte| *byte == b'\n');
                let length = newline.unwrap_or(buffer.len());
                let overflow = bytes.len() + length > MAX_LINE_BYTES;
                let chunk = if overflow {
                    Vec::new()
                } else {
                    buffer[..length].to_vec()
                };
                let consumed = length + usize::from(newline.is_some());
                (chunk, consumed, newline.is_some(), overflow, false)
            }
        };

        if eof {
            if bytes.is_empty() {
                return Ok(None);
            }
            break;
        }

        reader.consume(consumed);
        if overflow {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "MCP message exceeds configured size limit",
            ));
        }
        bytes.extend_from_slice(&chunk);
        if complete {
            break;
        }
    }

    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| io::Error::new(ErrorKind::InvalidData, "MCP message is not valid UTF-8"))
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut stdout = io::BufWriter::new(io::stdout().lock());

    while let Some(line) = read_bounded_line(&mut input)? {
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(value) => handle(&value),
            Err(_) => Some(error(&Value::Null, -32700, "Parse error")),
        };
        if let Some(reply) = reply {
            serde_json::to_writer(&mut stdout, &reply)?;
            stdout.write_all(b"\n")?;
            stdout.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn initialize_advertises_tools() {
        let reply = handle(&json!({"jsonrpc":"2.0","id":1,"method":"initialize"})).unwrap();
        assert_eq!(reply["result"]["serverInfo"]["name"], "clearocr");
        assert!(reply["result"]["capabilities"]["tools"].is_object());
    }

    #[test]
    fn tool_list_exposes_ocr() {
        let reply = handle(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})).unwrap();
        assert_eq!(reply["result"]["tools"][0]["name"], "ocr_image");
    }

    #[test]
    fn capabilities_resource_is_readable() {
        let reply = handle(&json!({
            "jsonrpc":"2.0",
            "id":3,
            "method":"resources/read",
            "params":{"uri":"clearocr://capabilities"}
        }))
        .unwrap();
        assert!(reply["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("classical-template-baseline"));
    }

    #[test]
    fn notifications_are_one_way() {
        assert!(handle(&json!({
            "jsonrpc":"2.0",
            "method":"notifications/initialized"
        }))
        .is_none());
    }

    #[test]
    fn malformed_image_returns_tool_error() {
        let reply = handle(&json!({
            "jsonrpc":"2.0",
            "id":4,
            "method":"tools/call",
            "params":{
                "name":"ocr_image",
                "arguments":{"image_base64":"bm90IGFuIGltYWdl"}
            }
        }))
        .unwrap();
        assert_eq!(reply["result"]["isError"], true);
    }

    #[test]
    fn oversized_frame_is_rejected() {
        // Create a line that exceeds MAX_LINE_BYTES (20MB)
        let oversized_line = "x".repeat(MAX_LINE_BYTES + 1);
        let mut cursor = std::io::Cursor::new(oversized_line.as_bytes());
        let result = read_bounded_line(&mut cursor);
        assert!(result.is_err());
    }

    #[test]
    fn malformed_jsonrpc_missing_version_is_rejected() {
        let reply = handle(&json!({
            "id":1,
            "method":"initialize"
        }));
        assert!(reply.is_some());
        let reply = reply.unwrap();
        assert_eq!(reply["error"]["code"], -32600);
    }

    #[test]
    fn malformed_jsonrpc_invalid_version_is_rejected() {
        let reply = handle(&json!({
            "jsonrpc":"1.0",
            "id":1,
            "method":"initialize"
        }));
        assert!(reply.is_some());
        let reply = reply.unwrap();
        assert_eq!(reply["error"]["code"], -32600);
    }

    #[test]
    fn unknown_method_returns_error() {
        let reply = handle(&json!({
            "jsonrpc":"2.0",
            "id":1,
            "method":"unknown/method"
        }))
        .unwrap();
        assert!(reply["error"].is_object());
    }

    #[test]
    fn ping_returns_empty_result() {
        let reply = handle(&json!({"jsonrpc":"2.0","id":5,"method":"ping"})).unwrap();
        assert!(reply["result"].is_object());
    }

    #[test]
    fn resources_list_exposes_capabilities() {
        let reply = handle(&json!({"jsonrpc":"2.0","id":6,"method":"resources/list"})).unwrap();
        assert_eq!(
            reply["result"]["resources"][0]["uri"],
            "clearocr://capabilities"
        );
    }

    #[test]
    fn unknown_resource_uri_is_rejected() {
        let reply = handle(&json!({
            "jsonrpc":"2.0",
            "id":7,
            "method":"resources/read",
            "params":{"uri":"clearocr://other"}
        }))
        .unwrap();
        assert_eq!(reply["error"]["code"], -32602);
    }

    #[test]
    fn unknown_tool_is_rejected() {
        let reply = handle(&json!({
            "jsonrpc":"2.0",
            "id":8,
            "method":"tools/call",
            "params":{"name":"other_tool","arguments":{}}
        }))
        .unwrap();
        assert_eq!(reply["error"]["code"], -32602);
    }

    #[test]
    fn missing_image_argument_is_rejected() {
        let reply = handle(&json!({
            "jsonrpc":"2.0",
            "id":9,
            "method":"tools/call",
            "params":{"name":"ocr_image","arguments":{}}
        }))
        .unwrap();
        assert_eq!(reply["error"]["code"], -32602);
    }

    #[test]
    fn oversized_encoded_image_is_rejected() {
        let oversized = "a".repeat(16 * 1024 * 1024 + 1);
        let reply = handle(&json!({
            "jsonrpc":"2.0",
            "id":10,
            "method":"tools/call",
            "params":{"name":"ocr_image","arguments":{"image_base64":oversized}}
        }))
        .unwrap();
        assert_eq!(reply["error"]["code"], -32602);
    }

    #[test]
    fn out_of_range_score_is_rejected() {
        let reply = handle(&json!({
            "jsonrpc":"2.0",
            "id":11,
            "method":"tools/call",
            "params":{"name":"ocr_image","arguments":{"image_base64":"aGk=","min_score":1.5}}
        }))
        .unwrap();
        assert_eq!(reply["error"]["code"], -32602);
    }

    #[test]
    fn invalid_base64_is_rejected() {
        let reply = handle(&json!({
            "jsonrpc":"2.0",
            "id":12,
            "method":"tools/call",
            "params":{"name":"ocr_image","arguments":{"image_base64":"not base64"}}
        }))
        .unwrap();
        assert_eq!(reply["error"]["code"], -32602);
    }

    #[test]
    fn valid_tool_call_returns_text_content() {
        use base64::{engine::general_purpose::STANDARD, Engine};
        let image =
            image::DynamicImage::ImageLuma8(image::GrayImage::from_pixel(8, 8, image::Luma([255])));
        let mut bytes = std::io::Cursor::new(Vec::new());
        image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        let encoded = STANDARD.encode(bytes.into_inner());
        let reply = handle(&json!({
            "jsonrpc":"2.0",
            "id":13,
            "method":"tools/call",
            "params":{"name":"ocr_image","arguments":{"image_base64":encoded}}
        }))
        .unwrap();
        assert_eq!(reply["result"]["isError"], false);
        assert!(reply["result"]["content"][0]["text"].is_string());
    }

    fn blank_png_base64() -> String {
        use base64::{engine::general_purpose::STANDARD, Engine};
        let image =
            image::DynamicImage::ImageLuma8(image::GrayImage::from_pixel(8, 8, image::Luma([255])));
        let mut bytes = std::io::Cursor::new(Vec::new());
        image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        STANDARD.encode(bytes.into_inner())
    }

    #[test]
    fn explicit_classical_engine_id_succeeds() {
        let reply = handle(&json!({
            "jsonrpc":"2.0",
            "id":14,
            "method":"tools/call",
            "params":{"name":"ocr_image","arguments":{
                "image_base64": blank_png_base64(),
                "engine": "classical-template-baseline"
            }}
        }))
        .unwrap();
        assert_eq!(reply["result"]["isError"], false);
        assert_eq!(
            reply["result"]["structuredContent"]["provenance"]["engine"]["id"],
            "classical-template-baseline"
        );
    }

    #[test]
    fn unknown_engine_id_is_rejected() {
        let reply = handle(&json!({
            "jsonrpc":"2.0",
            "id":15,
            "method":"tools/call",
            "params":{"name":"ocr_image","arguments":{
                "image_base64": blank_png_base64(),
                "engine": "nonexistent-engine"
            }}
        }))
        .unwrap();
        // Parameter validation errors use the JSON-RPC error shape (same as
        // min_score validation), not a tool-result isError.
        assert!(reply["error"]["message"]
            .as_str()
            .unwrap()
            .contains("nonexistent-engine"));
    }

    #[test]
    fn neural_engine_without_models_reports_error() {
        let reply = handle(&json!({
            "jsonrpc":"2.0",
            "id":16,
            "method":"tools/call",
            "params":{"name":"ocr_image","arguments":{
                "image_base64": blank_png_base64(),
                "engine": "ppocrv6-small-neural"
            }}
        }))
        .unwrap();
        // Without model assets the neural engine must fail clearly rather than
        // silently fall back to classical.
        assert!(reply["error"]["message"]
            .as_str()
            .unwrap()
            .contains("neural"));
    }

    #[test]
    fn read_bounded_line_returns_none_on_empty_input() {
        let mut cursor = std::io::Cursor::new(b"");
        assert!(read_bounded_line(&mut cursor).unwrap().is_none());
    }

    #[test]
    fn read_bounded_line_reads_line_without_trailing_newline() {
        let mut cursor = std::io::Cursor::new(b"{\"a\":1}");
        let line = read_bounded_line(&mut cursor).unwrap().unwrap();
        assert_eq!(line, "{\"a\":1}");
    }

    #[test]
    fn read_bounded_line_rejects_invalid_utf8() {
        let mut cursor = std::io::Cursor::new([0xff, 0xfe]);
        assert!(read_bounded_line(&mut cursor).is_err());
    }

    #[test]
    fn read_bounded_line_skips_empty_lines_in_main_loop() {
        // The main loop skips blank lines; verify read_bounded_line returns the
        // empty line so the caller can decide to skip it.
        let mut cursor = std::io::Cursor::new(b"\n\n");
        let first = read_bounded_line(&mut cursor).unwrap().unwrap();
        assert_eq!(first.trim(), "");
    }
}
