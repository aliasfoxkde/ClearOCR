//! Integration tests for the `ClearOCR` MCP stdio adapter.

#![allow(clippy::unwrap_used)]

use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn png_base64() -> String {
    let image =
        image::DynamicImage::ImageLuma8(image::GrayImage::from_pixel(8, 8, image::Luma([255])));
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    STANDARD.encode(bytes.into_inner())
}

fn run_session(lines: &[String]) -> (Option<i32>, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_clearocr-mcp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let input = child.stdin.as_mut().unwrap();
        for line in lines {
            let _ = writeln!(input, "{line}");
        }
    }
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn stdio_server_completes_initialize_handshake() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_clearocr-mcp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    {
        let input = child.stdin.as_mut().unwrap();
        writeln!(
            input,
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"2025-11-25","capabilities":{{}},"clientInfo":{{"name":"test","version":"0.1"}}}}}}"#
        )
        .unwrap();
        writeln!(
            input,
            r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#
        )
        .unwrap();
    }
    drop(child.stdin.take());

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let line = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .unwrap()
        .to_owned();
    let response: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(response["result"]["serverInfo"]["name"], "clearocr");
}

#[test]
fn stdio_tool_call_returns_structured_result() {
    let (code, stdout, stderr) = run_session(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"0.1"}}}"#.to_owned(),
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.to_owned(),
        format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"ocr_image","arguments":{{"image_base64":"{}"}}}}}}"#,
            png_base64()
        ),
    ]);
    assert_eq!(code, Some(0), "stderr: {stderr}");
    let replies: Vec<Value> = stdout
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(replies.len(), 2);
    let call = &replies[1];
    assert_eq!(call["id"], 2);
    assert_eq!(call["result"]["isError"], false);
    // The blank fixture produces no glyphs, so the contract has no pages.
    assert_eq!(
        call["result"]["structuredContent"]["schema_version"],
        clearocr_core::SCHEMA_VERSION
    );
    assert_eq!(
        call["result"]["structuredContent"]["document_id"],
        "mcp-document"
    );
    assert_eq!(
        call["result"]["structuredContent"]["pages"]
            .as_array()
            .map(Vec::len),
        Some(0)
    );
}

#[test]
fn stdio_malformed_json_returns_parse_error() {
    let (code, stdout, stderr) = run_session(&["{not json".to_owned()]);
    assert_eq!(code, Some(0), "stderr: {stderr}");
    let reply: Value = serde_json::from_str(stdout.lines().next().unwrap()).unwrap();
    assert_eq!(reply["error"]["code"], -32700);
    assert_eq!(reply["id"], Value::Null);
}

#[test]
fn stdio_wrong_jsonrpc_version_returns_invalid_request() {
    let (code, stdout, stderr) =
        run_session(&[r#"{"jsonrpc":"1.0","id":9,"method":"ping"}"#.to_owned()]);
    assert_eq!(code, Some(0), "stderr: {stderr}");
    let reply: Value = serde_json::from_str(stdout.lines().next().unwrap()).unwrap();
    assert_eq!(reply["error"]["code"], -32600);
    assert_eq!(reply["id"], 9);
}

#[test]
fn stdio_oversized_frame_is_rejected() {
    let oversized = "a".repeat(20 * 1024 * 1024 + 1024);
    let (code, _stdout, stderr) = run_session(&[oversized]);
    assert_ne!(code, Some(0));
    assert!(stderr.contains("size limit"), "stderr: {stderr}");
}
