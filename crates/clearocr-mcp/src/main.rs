use base64::{engine::general_purpose::STANDARD, Engine};
use clearocr_core::{decode_image, recognize, OcrOptions};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};

fn response(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn handle(message: Value) -> Option<Value> {
    let method = message.get("method")?.as_str()?;
    let id = message.get("id").cloned().unwrap_or(Value::Null);

    match method {
        "notifications/initialized" => None,
        "initialize" => Some(response(
            id,
            json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {"tools": {}},
                "serverInfo": {
                    "name": "clearocr",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }),
        )),
        "ping" => Some(response(id, json!({}))),
        "tools/list" => Some(response(
            id,
            json!({
                "tools": [{
                    "name": "ocr_image",
                    "description": "Run deterministic OCR on a base64-encoded image. Initial scope: clean printed Latin.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "image_base64": {"type": "string"},
                            "min_score": {"type": "number", "minimum": 0, "maximum": 1, "default": 0.66}
                        },
                        "required": ["image_base64"]
                    }
                }]
            }),
        )),
        "tools/call" => {
            let params = message.get("params").cloned().unwrap_or(Value::Null);
            if params.get("name").and_then(Value::as_str) != Some("ocr_image") {
                return Some(error(id, -32602, "Unknown tool"));
            }
            let args = params.get("arguments").cloned().unwrap_or(Value::Null);
            let encoded = match args.get("image_base64").and_then(Value::as_str) {
                Some(value) => value,
                None => return Some(error(id, -32602, "image_base64 is required")),
            };
            if encoded.len() > 16 * 1024 * 1024 {
                return Some(error(
                    id,
                    -32602,
                    "Image payload exceeds the 16 MiB encoded limit",
                ));
            }

            let score = args
                .get("min_score")
                .and_then(Value::as_f64)
                .unwrap_or(0.66) as f32;
            if !(0.0..=1.0).contains(&score) {
                return Some(error(id, -32602, "min_score must be between 0 and 1"));
            }
            let bytes = match STANDARD.decode(encoded) {
                Ok(value) => value,
                Err(_) => return Some(error(id, -32602, "Invalid base64 image")),
            };
            let image = match decode_image(&bytes) {
                Ok(value) => value,
                Err(error_value) => return Some(error(id, -32602, &error_value.to_string())),
            };
            match recognize(
                &image,
                &OcrOptions {
                    min_glyph_score: score,
                    ..Default::default()
                },
            ) {
                Ok(result) => {
                    let text_output = result.text.clone();
                    Some(response(
                        id,
                        json!({
                            "content": [{"type": "text", "text": text_output}],
                            "structuredContent": result
                        }),
                    ))
                }
                Err(error_value) => Some(error(id, -32603, &error_value.to_string())),
            }
        }
        _ => {
            if id.is_null() {
                None
            } else {
                Some(error(id, -32601, "Method not found"))
            }
        }
    }
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::BufWriter::new(io::stdout().lock());

    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(value) => handle(value),
            Err(_) => Some(error(Value::Null, -32700, "Parse error")),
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
mod tests {
    use super::*;

    #[test]
    fn initialize_returns_server_info() {
        let message = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"});
        let reply = handle(message).unwrap();
        assert_eq!(reply["result"]["serverInfo"]["name"], "clearocr");
    }

    #[test]
    fn tool_list_exposes_ocr_image() {
        let message = json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"});
        let reply = handle(message).unwrap();
        assert_eq!(reply["result"]["tools"][0]["name"], "ocr_image");
    }

    #[test]
    fn malformed_image_is_rejected() {
        let message = json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "ocr_image",
                "arguments": {"image_base64": "not base64"}
            }
        });
        let reply = handle(message).unwrap();
        assert_eq!(reply["error"]["code"], -32602);
    }
}
