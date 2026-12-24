//! OCR evaluation corpus manifest validation (APP-027).
//!
//! A licensed OCR corpus ships with a versioned manifest recording
//! provenance, source-document families, SHA-256 hashes, licence/permission
//! records, ground-truth text, and development/validation/held-out splits.
//! This module validates that manifest contract deterministically.
//!
//! The schema is documented in
//! `docs/knowledge/ocr-corpus-manifest.schema.json`.

use serde_json::Value;

/// Current OCR corpus manifest schema version.
pub const OCR_CORPUS_SCHEMA_VERSION: &str = "clearocr-ocr-corpus/1";

/// Split names for the OCR corpus.
pub const SPLITS: [&str; 3] = ["development", "validation", "held-out"];

/// Errors returned while validating an OCR corpus manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestError {
    /// Human-readable description of the violation.
    pub message: String,
}

impl ManifestError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

/// Validate an OCR corpus manifest value against the contract.
///
/// Enforces: required top-level fields, schema version, split counts,
/// per-item required fields (id, family, path, sha256, split, ground truth),
/// SHA-256 shape, split membership, family isolation (all items of one
/// source-document family share one split), and rights metadata on every
/// item.
///
/// # Errors
///
/// Returns [`ManifestError`] describing the first violation found.
pub fn validate_ocr_manifest(manifest: &Value) -> Result<(), ManifestError> {
    let obj = manifest
        .as_object()
        .ok_or_else(|| ManifestError::new("manifest must be an object"))?;

    for field in [
        "schema_version",
        "corpus_id",
        "license",
        "splits",
        "items",
    ] {
        if !obj.contains_key(field) {
            return Err(ManifestError::new(format!("missing required field: {field}")));
        }
    }

    if obj["schema_version"].as_str() != Some(OCR_CORPUS_SCHEMA_VERSION) {
        return Err(ManifestError::new(format!(
            "schema_version must be {OCR_CORPUS_SCHEMA_VERSION}"
        )));
    }

    let corpus_id = obj["corpus_id"].as_str().ok_or_else(|| {
        ManifestError::new("corpus_id must be a string")
    })?;
    if corpus_id.is_empty() {
        return Err(ManifestError::new("corpus_id must not be empty"));
    }

    validate_license(&obj["license"])?;
    validate_splits(&obj["splits"])?;

    let items = obj["items"]
        .as_array()
        .ok_or_else(|| ManifestError::new("items must be an array"))?;
    if items.is_empty() {
        return Err(ManifestError::new("items must not be empty"));
    }

    // Family isolation: every item of one source-document family must stay in
    // one split. Track family -> split.
    let mut family_split: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();

    for (index, item) in items.iter().enumerate() {
        let item = item
            .as_object()
            .ok_or_else(|| ManifestError::new(format!("item {index} must be an object")))?;

        for field in ["id", "family", "path", "sha256", "split", "ground_truth"] {
            if !item.contains_key(field) {
                return Err(ManifestError::new(format!(
                    "item {index} missing field: {field}"
                )));
            }
        }

        let id = item["id"].as_str().ok_or_else(|| {
            ManifestError::new(format!("item {index} id must be a string"))
        })?;
        if id.is_empty() {
            return Err(ManifestError::new(format!(
                "item {index} id must not be empty"
            )));
        }

        let family = item["family"].as_str().ok_or_else(|| {
            ManifestError::new(format!("item {index} family must be a string"))
        })?;
        if family.is_empty() {
            return Err(ManifestError::new(format!(
                "item {index} family must not be empty"
            )));
        }

        let path = item["path"].as_str().ok_or_else(|| {
            ManifestError::new(format!("item {index} path must be a string"))
        })?;
        if path.is_empty() {
            return Err(ManifestError::new(format!(
                "item {index} path must not be empty"
            )));
        }

        let sha = item["sha256"].as_str().unwrap_or_default();
        if sha.len() != 64 || !sha.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        {
            return Err(ManifestError::new(format!(
                "item {index} sha256 must be 64 lowercase hex chars"
            )));
        }

        let split = item["split"].as_str().ok_or_else(|| {
            ManifestError::new(format!("item {index} split must be a string"))
        })?;
        if !SPLITS.contains(&split) {
            return Err(ManifestError::new(format!(
                "item {index} has invalid split: {split}"
            )));
        }

        // Ground truth must be present and a non-empty string.
        let ground_truth = item["ground_truth"].as_str().ok_or_else(|| {
            ManifestError::new(format!("item {index} ground_truth must be a string"))
        })?;
        if ground_truth.is_empty() {
            return Err(ManifestError::new(format!(
                "item {index} ground_truth must not be empty"
            )));
        }

        // Rights metadata is required on every item.
        validate_item_rights(index, &item["rights"])?;

        // Family isolation check.
        match family_split.insert(family, split) {
            Some(previous_split) if previous_split != split => {
                return Err(ManifestError::new(format!(
                    "family {family} spans splits {previous_split} and {split}"
                )));
            }
            _ => {}
        }
    }

    Ok(())
}

fn validate_license(license: &Value) -> Result<(), ManifestError> {
    let license = license
        .as_object()
        .ok_or_else(|| ManifestError::new("license must be an object"))?;
    for field in ["spdx", "redistributable"] {
        if !license.contains_key(field) {
            return Err(ManifestError::new(format!(
                "license missing field: {field}"
            )));
        }
    }
    if license["spdx"].as_str().unwrap_or("").is_empty() {
        return Err(ManifestError::new("license.spdx must not be empty"));
    }
    if !license["redistributable"].is_boolean() {
        return Err(ManifestError::new("license.redistributable must be a boolean"));
    }
    Ok(())
}

fn validate_splits(splits: &Value) -> Result<(), ManifestError> {
    let splits = splits
        .as_object()
        .ok_or_else(|| ManifestError::new("splits must be an object"))?;
    for split in SPLITS {
        let count = splits[*split].as_u64().ok_or_else(|| {
            ManifestError::new(format!("splits.{split} must be a non-negative integer"))
        })?;
        let _ = count;
    }
    Ok(())
}

fn validate_item_rights(index: usize, rights: &Value) -> Result<(), ManifestError> {
    let rights = rights.as_object().ok_or_else(|| {
        ManifestError::new(format!("item {index} rights must be an object"))
    })?;
    for field in ["permission", "redistribution"] {
        if !rights.contains_key(field) {
            return Err(ManifestError::new(format!(
                "item {index} rights missing field: {field}"
            )));
        }
    }
    if rights["permission"].as_str().unwrap_or("").is_empty() {
        return Err(ManifestError::new(format!(
            "item {index} rights.permission must not be empty"
        )));
    }
    if !rights["redistribution"].is_boolean() {
        return Err(ManifestError::new(format!(
            "item {index} rights.redistribution must be a boolean"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_manifest() -> Value {
        json!({
            "schema_version": OCR_CORPUS_SCHEMA_VERSION,
            "corpus_id": "synthetic-ocr-fixture",
            "license": {
                "spdx": "CC0-1.0",
                "redistributable": true
            },
            "splits": {
                "development": 1,
                "validation": 1,
                "held-out": 1
            },
            "items": [
                {
                    "id": "item-a",
                    "family": "family-a",
                    "path": "fixtures/a.png",
                    "sha256": "a".repeat(64),
                    "split": "development",
                    "ground_truth": "HELLO WORLD",
                    "rights": {
                        "permission": "CC0-1.0",
                        "redistribution": true
                    }
                },
                {
                    "id": "item-b",
                    "family": "family-b",
                    "path": "fixtures/b.png",
                    "sha256": "b".repeat(64),
                    "split": "validation",
                    "ground_truth": "SECOND LINE",
                    "rights": {
                        "permission": "CC0-1.0",
                        "redistribution": true
                    }
                },
                {
                    "id": "item-c",
                    "family": "family-c",
                    "path": "fixtures/c.png",
                    "sha256": "c".repeat(64),
                    "split": "held-out",
                    "ground_truth": "THIRD LINE",
                    "rights": {
                        "permission": "CC0-1.0",
                        "redistribution": true
                    }
                }
            ]
        })
    }

    #[test]
    fn sample_manifest_is_valid() {
        assert!(validate_ocr_manifest(&sample_manifest()).is_ok());
    }

    #[test]
    fn rejects_missing_required_field() {
        let mut manifest = sample_manifest();
        manifest
            .as_object_mut()
            .unwrap()
            .remove("corpus_id");
        let err = validate_ocr_manifest(&manifest).unwrap_err();
        assert!(err.message.contains("corpus_id"));
    }

    #[test]
    fn rejects_wrong_schema_version() {
        let mut manifest = sample_manifest();
        manifest["schema_version"] = json!("clearocr-ocr-corpus/0");
        let err = validate_ocr_manifest(&manifest).unwrap_err();
        assert!(err.message.contains("schema_version"));
    }

    #[test]
    fn rejects_bad_sha256() {
        let mut manifest = sample_manifest();
        manifest["items"][0]["sha256"] = json!("not-a-hash");
        let err = validate_ocr_manifest(&manifest).unwrap_err();
        assert!(err.message.contains("sha256"));
    }

    #[test]
    fn rejects_uppercase_sha256() {
        let mut manifest = sample_manifest();
        manifest["items"][0]["sha256"] = json!("A".repeat(64));
        let err = validate_ocr_manifest(&manifest).unwrap_err();
        assert!(err.message.contains("sha256"));
    }

    #[test]
    fn rejects_invalid_split() {
        let mut manifest = sample_manifest();
        manifest["items"][0]["split"] = json!("training");
        let err = validate_ocr_manifest(&manifest).unwrap_err();
        assert!(err.message.contains("invalid split"));
    }

    #[test]
    fn rejects_empty_ground_truth() {
        let mut manifest = sample_manifest();
        manifest["items"][0]["ground_truth"] = json!("");
        let err = validate_ocr_manifest(&manifest).unwrap_err();
        assert!(err.message.contains("ground_truth"));
    }

    #[test]
    fn rejects_missing_rights() {
        let mut manifest = sample_manifest();
        manifest["items"][0]
            .as_object_mut()
            .unwrap()
            .remove("rights");
        let err = validate_ocr_manifest(&manifest).unwrap_err();
        assert!(err.message.contains("rights"));
    }

    #[test]
    fn rejects_empty_permission() {
        let mut manifest = sample_manifest();
        manifest["items"][0]["rights"]["permission"] = json!("");
        let err = validate_ocr_manifest(&manifest).unwrap_err();
        assert!(err.message.contains("permission"));
    }

    #[test]
    fn rejects_family_spanning_splits() {
        // Move item-b into family-a but keep it in the validation split.
        let mut manifest = sample_manifest();
        manifest["items"][1]["family"] = json!("family-a");
        let err = validate_ocr_manifest(&manifest).unwrap_err();
        assert!(err.message.contains("family"));
        assert!(err.message.contains("spans splits"));
    }

    #[test]
    fn allows_same_family_in_same_split() {
        // Two items from one family, both in development.
        let mut manifest = sample_manifest();
        manifest["items"][1]["family"] = json!("family-a");
        manifest["items"][1]["split"] = json!("development");
        assert!(validate_ocr_manifest(&manifest).is_ok());
    }

    #[test]
    fn rejects_empty_items() {
        let mut manifest = sample_manifest();
        manifest["items"] = json!([]);
        let err = validate_ocr_manifest(&manifest).unwrap_err();
        assert!(err.message.contains("items"));
    }

    #[test]
    fn rejects_missing_item_field() {
        let mut manifest = sample_manifest();
        manifest["items"][0]
            .as_object_mut()
            .unwrap()
            .remove("family");
        let err = validate_ocr_manifest(&manifest).unwrap_err();
        assert!(err.message.contains("family"));
    }

    #[test]
    fn validation_is_deterministic() {
        let manifest = sample_manifest();
        let first = validate_ocr_manifest(&manifest);
        let second = validate_ocr_manifest(&manifest);
        assert_eq!(first.is_ok(), second.is_ok());
    }
}