#!/usr/bin/env python3
"""Tests for the APP-027 corpus validation harness.

Run with: python3 -m pytest test_validate_corpus.py
       or: python3 test_validate_corpus.py
"""
from __future__ import annotations

import hashlib
import json
import tempfile
import unittest
from pathlib import Path

from validate_corpus import (
    CorpusValidationError,
    validate_fixture,
    validate_manifest,
)

VALID_SHA = "a" * 64


def make_fixture(**overrides):
    """A minimal valid fixture record, with optional overrides."""
    fixture = {
        "id": "doc-001",
        "family": "family-a",
        "split": "development",
        "sha256": VALID_SHA,
        "license": "CC-BY-4.0",
        "permission": "evaluation and redistribution permitted",
        "redistribution": "allowed",
    }
    fixture.update(overrides)
    return fixture


def make_manifest(*fixtures):
    return {"fixtures": list(fixtures)}


class TestValidateFixture(unittest.TestCase):
    def test_valid_fixture_passes(self):
        validate_fixture(make_fixture(), 0)  # should not raise

    def test_missing_license_rejected(self):
        fixture = make_fixture()
        del fixture["license"]
        with self.assertRaises(CorpusValidationError):
            validate_fixture(fixture, 0)

    def test_empty_license_rejected(self):
        with self.assertRaises(CorpusValidationError):
            validate_fixture(make_fixture(license="   "), 0)

    def test_missing_permission_rejected(self):
        fixture = make_fixture()
        del fixture["permission"]
        with self.assertRaises(CorpusValidationError):
            validate_fixture(fixture, 0)

    def test_missing_redistribution_rejected(self):
        fixture = make_fixture()
        del fixture["redistribution"]
        with self.assertRaises(CorpusValidationError):
            validate_fixture(fixture, 0)

    def test_missing_family_rejected(self):
        fixture = make_fixture()
        del fixture["family"]
        with self.assertRaises(CorpusValidationError):
            validate_fixture(fixture, 0)

    def test_unknown_split_rejected(self):
        with self.assertRaises(CorpusValidationError):
            validate_fixture(make_fixture(split="training"), 0)

    def test_malformed_sha256_rejected(self):
        with self.assertRaises(CorpusValidationError):
            validate_fixture(make_fixture(sha256="not-a-digest"), 0)

    def test_uppercase_sha256_rejected(self):
        with self.assertRaises(CorpusValidationError):
            validate_fixture(make_fixture(sha256="A" * 64), 0)

    def test_short_sha256_rejected(self):
        with self.assertRaises(CorpusValidationError):
            validate_fixture(make_fixture(sha256="abc123"), 0)


class TestValidateManifest(unittest.TestCase):
    def test_valid_manifest_returns_splits(self):
        manifest = make_manifest(
            make_fixture(id="a", family="f1", split="development"),
            make_fixture(id="b", family="f2", split="validation"),
            make_fixture(id="c", family="f3", split="held-out"),
        )
        splits = validate_manifest(manifest)
        self.assertEqual(splits, ["development", "held-out", "validation"])

    def test_empty_fixture_list_rejected(self):
        with self.assertRaises(CorpusValidationError):
            validate_manifest({"fixtures": []})

    def test_missing_fixtures_key_rejected(self):
        with self.assertRaises(CorpusValidationError):
            validate_manifest({})

    def test_split_family_isolation_enforced(self):
        # Two images of the same family in different splits must be rejected.
        manifest = make_manifest(
            make_fixture(id="a", family="shared", split="development"),
            make_fixture(id="b", family="shared", split="held-out"),
        )
        with self.assertRaises(CorpusValidationError):
            validate_manifest(manifest)

    def test_same_family_same_split_allowed(self):
        manifest = make_manifest(
            make_fixture(id="a", family="shared", split="development"),
            make_fixture(id="b", family="shared", split="development"),
        )
        splits = validate_manifest(manifest)
        self.assertEqual(splits, ["development"])

    def test_fixture_without_rights_rejected_in_manifest(self):
        fixture = make_fixture()
        del fixture["license"]
        with self.assertRaises(CorpusValidationError):
            validate_manifest(make_manifest(fixture))


class TestHashVerification(unittest.TestCase):
    def test_matching_hash_passes(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            content = b"hello corpus"
            digest = hashlib.sha256(content).hexdigest()
            (base / "img.png").write_bytes(content)
            manifest = make_manifest(
                make_fixture(path="img.png", sha256=digest)
            )
            manifest["_base_dir"] = str(base)
            validate_manifest(manifest, verify_hashes=True)  # should not raise

    def test_mismatched_hash_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            (base / "img.png").write_bytes(b"actual content")
            manifest = make_manifest(
                make_fixture(path="img.png", sha256="b" * 64)
            )
            manifest["_base_dir"] = str(base)
            with self.assertRaises(CorpusValidationError):
                validate_manifest(manifest, verify_hashes=True)

    def test_missing_file_skipped(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            manifest = make_manifest(make_fixture(path="absent.png"))
            manifest["_base_dir"] = str(base)
            # A missing file is not a hash mismatch; validation passes.
            validate_manifest(manifest, verify_hashes=True)

    def test_verify_hashes_requires_base_dir(self):
        manifest = make_manifest(make_fixture(path="img.png"))
        with self.assertRaises(CorpusValidationError):
            validate_manifest(manifest, verify_hashes=True)


if __name__ == "__main__":
    unittest.main()