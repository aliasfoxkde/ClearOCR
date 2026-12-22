use image::{DynamicImage, ImageFormat, Luma};
use std::{io::Cursor, process::Command};

fn fixture_path() -> std::path::PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!(
        "clearocr-cli-{}-{nonce}.png",
        std::process::id()
    ))
}

fn write_fixture() -> std::path::PathBuf {
    let image = DynamicImage::ImageLuma8(image::GrayImage::from_pixel(24, 16, Luma([255])));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).unwrap();
    let path = fixture_path();
    std::fs::write(&path, bytes.into_inner()).unwrap();
    path
}

#[test]
fn cli_emits_json_for_valid_image() {
    let path = write_fixture();
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(&path)
        .arg("--json")
        .output()
        .unwrap();
    let _ = std::fs::remove_file(path);

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["accepted"], false);
    assert_eq!(json["text"], "");
}

#[test]
fn cli_rejects_out_of_range_score() {
    let path = write_fixture();
    let output = Command::new(env!("CARGO_BIN_EXE_clearocr"))
        .arg(&path)
        .arg("--min-score")
        .arg("1.5")
        .output()
        .unwrap();
    let _ = std::fs::remove_file(path);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--min-score"));
}
