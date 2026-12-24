#![allow(clippy::unwrap_used)]
//! Validates a corpus manifest against the taxonomy contract (VIS-003).
//!
//! No corpus is bundled. This test proves the manifest *contract* is enforceable:
//! required fields, split membership, SHA-256 shape, and that every label ID is a
//! known taxonomy label. It guards the schema in
//! `docs/knowledge/corpus-manifest.schema.json`.

use clearocr_core::vision::{is_known_label, TAXONOMY_VERSION};
use serde_json::{json, Value};

fn sample_manifest() -> Value {
    json!({
        "corpus_id": "synthetic-contract-fixture",
        "taxonomy_version": TAXONOMY_VERSION,
        "license": {
            "spdx": "CC0-1.0",
            "redistributable": true
        },
        "splits": { "train": 1, "validation": 1, "test": 1 },
        "items": [
            {
                "path": "fixtures/a.png",
                "sha256": "a".repeat(64),
                "labels": ["document.receipt"],
                "split": "train"
            },
            {
                "path": "fixtures/b.png",
                "sha256": "b".repeat(64),
                "labels": ["document.invoice", "document.table"],
                "split": "validation"
            },
            {
                "path": "fixtures/c.png",
                "sha256": "c".repeat(64),
                "labels": ["unknown"],
                "split": "test"
            }
        ]
    })
}

fn validate(manifest: &Value) -> Result<(), String> {
    let obj = manifest.as_object().ok_or("manifest must be an object")?;
    for field in [
        "corpus_id",
        "taxonomy_version",
        "license",
        "splits",
        "items",
    ] {
        if !obj.contains_key(field) {
            return Err(format!("missing required field: {field}"));
        }
    }
    if obj["taxonomy_version"].as_str() != Some(TAXONOMY_VERSION) {
        return Err("taxonomy_version mismatch".into());
    }
    let items = obj["items"].as_array().ok_or("items must be an array")?;
    if items.is_empty() {
        return Err("items must not be empty".into());
    }
    for (i, item) in items.iter().enumerate() {
        let item = item.as_object().ok_or("item must be an object")?;
        for field in ["path", "sha256", "labels", "split"] {
            if !item.contains_key(field) {
                return Err(format!("item {i} missing field: {field}"));
            }
        }
        let sha = item["sha256"].as_str().unwrap_or_default();
        if sha.len() != 64 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("item {i} sha256 must be 64 lowercase hex chars"));
        }
        let split = item["split"].as_str().unwrap_or_default();
        if !["train", "validation", "test"].contains(&split) {
            return Err(format!("item {i} has invalid split: {split}"));
        }
        let labels = item["labels"].as_array().ok_or("labels must be an array")?;
        if labels.is_empty() {
            return Err(format!("item {i} must have at least one label"));
        }
        for label in labels {
            let id = label.as_str().ok_or("label must be a string")?;
            if !is_known_label(id) {
                return Err(format!("item {i} has unknown label: {id}"));
            }
        }
    }
    Ok(())
}

#[test]
fn sample_manifest_is_valid() {
    assert!(validate(&sample_manifest()).is_ok());
}

#[test]
fn manifest_rejects_unknown_label() {
    let mut manifest = sample_manifest();
    manifest["items"][0]["labels"] = json!(["document.not_a_real_label"]);
    assert!(validate(&manifest).is_err());
}

#[test]
fn manifest_rejects_bad_sha() {
    let mut manifest = sample_manifest();
    manifest["items"][0]["sha256"] = json!("not-a-hash");
    assert!(validate(&manifest).is_err());
}

#[test]
fn manifest_rejects_taxonomy_mismatch() {
    let mut manifest = sample_manifest();
    manifest["taxonomy_version"] = json!("clearocr-vision/999");
    assert!(validate(&manifest).is_err());
}

#[test]
fn manifest_rejects_missing_field() {
    let mut manifest = sample_manifest();
    manifest.as_object_mut().unwrap().remove("license");
    assert!(validate(&manifest).is_err());
}
