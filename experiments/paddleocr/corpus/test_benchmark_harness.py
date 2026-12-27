#!/usr/bin/env python3
"""Tests for the APP-027 manifest generator and benchmark runner.

Run with: python3 -m pytest test_benchmark_harness.py
       or: python3 test_benchmark_harness.py
"""
from __future__ import annotations

import json
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent))

from build_manifest import (  # noqa: E402
    FAMILY_OVERRIDES,
    assign_splits,
    build_fixtures,
    build_manifest,
    family_for,
)
from run_benchmark import build_report, sha256_file  # noqa: E402
from score import abstention_metrics, load_split_map  # noqa: E402
from validate_corpus import CorpusValidationError, validate_manifest  # noqa: E402


def sample_ground_truth():
    """A minimal ground-truth list mirroring the real corpus shape."""
    return [
        {
            "id": "latin_0",
            "slice": "printed_latin",
            "image": "images/latin_0.png",
            "sha256": "a" * 64,
            "width": 851,
            "height": 348,
            "lines": [],
            "font": "dejavu_sans",
            "size": 28,
        },
        {
            "id": "degraded_blur",
            "slice": "degraded_blur",
            "image": "images/degraded_blur.png",
            "sha256": "b" * 64,
            "width": 851,
            "height": 348,
            "lines": [],
            "degradation": "blur",
        },
        {
            "id": "receipt",
            "slice": "receipt",
            "image": "images/receipt.png",
            "sha256": "c" * 64,
            "width": 400,
            "height": 600,
            "lines": [],
            "font": "liberation_mono",
            "size": 20,
        },
    ]


class TestFamilyAssignment(unittest.TestCase):
    def test_degraded_variants_share_latin0_family(self):
        for doc_id in ("degraded_rotate", "degraded_blur", "degraded_low_contrast", "degraded_noise"):
            self.assertEqual(family_for(doc_id), "latin0")

    def test_latin0_maps_to_latin0_family(self):
        self.assertEqual(family_for("latin_0"), "latin0")

    def test_independent_docs_are_own_family(self):
        self.assertEqual(family_for("receipt"), "receipt")
        self.assertEqual(family_for("japanese"), "japanese")


class TestSplitAssignment(unittest.TestCase):
    def test_assign_splits_is_deterministic(self):
        families = ["latin0", "receipt", "japanese", "chinese", "invoice_table"]
        first = assign_splits(families)
        second = assign_splits(families)
        self.assertEqual(first, second)

    def test_assign_splits_is_order_independent(self):
        # The assignment must not depend on input ordering.
        families = ["latin0", "receipt", "japanese", "chinese", "invoice_table"]
        shuffled = ["japanese", "latin0", "invoice_table", "chinese", "receipt"]
        self.assertEqual(assign_splits(families), assign_splits(shuffled))

    def test_family_never_straddles_splits(self):
        # Every member of one family gets the same split.
        gt = sample_ground_truth()
        fixtures = build_fixtures(gt)
        by_family = {}
        for f in fixtures:
            by_family.setdefault(f["family"], set()).add(f["split"])
        for family, splits in by_family.items():
            self.assertEqual(len(splits), 1, f"family {family} straddles splits {splits}")

    def test_degraded_and_latin0_same_split(self):
        gt = sample_ground_truth()
        fixtures = build_fixtures(gt)
        splits = {f["id"]: f["split"] for f in fixtures}
        self.assertEqual(splits["latin_0"], splits["degraded_blur"])


class TestBuildFixtures(unittest.TestCase):
    def test_fixtures_have_rights_metadata(self):
        fixtures = build_fixtures(sample_ground_truth())
        for f in fixtures:
            self.assertTrue(f["license"])
            self.assertTrue(f["permission"])
            self.assertTrue(f["redistribution"])

    def test_fixtures_carry_sha256_and_path(self):
        fixtures = build_fixtures(sample_ground_truth())
        for f in fixtures:
            self.assertEqual(len(f["sha256"]), 64)
            self.assertTrue(f["path"].startswith("images/"))

    def test_degradation_field_preserved(self):
        fixtures = build_fixtures(sample_ground_truth())
        blur = next(f for f in fixtures if f["id"] == "degraded_blur")
        self.assertEqual(blur["degradation"], "blur")

    def test_per_document_rights_override(self):
        # Tier-C sources carry their own per-document rights evidence; the
        # synthetic defaults must not overwrite an explicit override.
        gt = sample_ground_truth()
        gt[0]["license"] = "CC-BY-4.0"
        gt[0]["permission"] = "partner document, written rights granted"
        gt[0]["redistribution"] = "not redistributable"
        fixtures = build_fixtures(gt)
        first = next(f for f in fixtures if f["id"] == "latin_0")
        self.assertEqual(first["license"], "CC-BY-4.0")
        self.assertEqual(first["permission"], "partner document, written rights granted")
        self.assertEqual(first["redistribution"], "not redistributable")
        # Untouched records keep the synthetic defaults.
        other = next(f for f in fixtures if f["id"] == "receipt")
        self.assertTrue(other["license"].startswith("CC0"))

    def test_empty_rights_override_falls_back_to_default(self):
        gt = sample_ground_truth()
        gt[0]["license"] = ""
        fixtures = build_fixtures(gt)
        first = next(f for f in fixtures if f["id"] == "latin_0")
        self.assertTrue(first["license"].startswith("CC0"))

    def test_generated_manifest_validates(self):
        import tempfile

        gt = sample_ground_truth()
        summary = {"generated_utc": "2026-12-22T00:00:00Z", "seed": 1, "slices": ["printed_latin"]}
        manifest = build_manifest(gt, summary)
        # Point at an empty temp dir: fixture files are absent, so the hash
        # check skips them and only the structural/rights rules are exercised.
        with tempfile.TemporaryDirectory() as tmp:
            manifest["_base_dir"] = tmp
            # Should not raise.
            validate_manifest(manifest, verify_hashes=True)


class TestBuildReport(unittest.TestCase):
    def test_report_contains_required_sections(self):
        report = build_report(
            tier="small",
            corpus_hashes={"manifest_sha256": "a" * 64, "image_count": 1},
            model_hashes={"tier": "small", "det": {"sha256": "b" * 64}, "rec": {"sha256": "c" * 64}},
            runtime={"python": "3.13.5", "onnxruntime": "1.24.2"},
            commands=["cmd"],
            metrics={"by_slice": {}},
            generated_utc="2026-12-25T00:00:00Z",
        )
        for key in ("benchmark", "corpus", "models", "runtime", "commands", "metrics", "caveats"):
            self.assertIn(key, report)
        self.assertEqual(report["benchmark"], "ppocrv6-native-small")

    def test_report_flags_synthetic_caveat(self):
        report = build_report(
            tier="small",
            corpus_hashes={},
            model_hashes={},
            runtime={},
            commands=[],
            metrics={},
            generated_utc="2026-12-25T00:00:00Z",
        )
        self.assertTrue(any("NOT production" in c for c in report["caveats"]))


class TestSha256File(unittest.TestCase):
    def test_sha256_matches_known_digest(self):
        import hashlib
        import tempfile

        with tempfile.NamedTemporaryFile(delete=False) as tmp:
            tmp.write(b"hello")
            path = Path(tmp.name)
        try:
            expected = hashlib.sha256(b"hello").hexdigest()
            self.assertEqual(sha256_file(path), expected)
        finally:
            path.unlink()


class TestSplitMap(unittest.TestCase):
    """The scorer's split map must agree with the manifest generator."""

    def _manifest(self):
        gt = sample_ground_truth()
        summary = {"generated_utc": "2026-12-25T00:00:00Z", "seed": 1,
                   "slices": ["printed_latin", "degraded_blur", "receipt"]}
        return build_manifest(gt, summary)

    def test_load_split_map_matches_build_fixtures(self):
        import tempfile

        manifest = self._manifest()
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "corpus_manifest.json"
            path.write_text(json.dumps(manifest))
            split_map = load_split_map(path)
        expected = {f["id"]: f["split"] for f in build_fixtures(sample_ground_truth())}
        self.assertEqual(split_map, expected)

    def test_load_split_map_covers_every_fixture(self):
        import tempfile

        manifest = self._manifest()
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "corpus_manifest.json"
            path.write_text(json.dumps(manifest))
            split_map = load_split_map(path)
        fixture_ids = {f["id"] for f in build_fixtures(sample_ground_truth())}
        self.assertEqual(set(split_map), fixture_ids)

    def test_split_map_values_are_known_splits(self):
        import tempfile

        manifest = self._manifest()
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "corpus_manifest.json"
            path.write_text(json.dumps(manifest))
            split_map = load_split_map(path)
        known = {"development", "validation", "held-out"}
        self.assertTrue(set(split_map.values()) <= known)


class TestAbstentionMetrics(unittest.TestCase):
    """Detection abstention and false fast-path acceptance are measured."""

    @staticmethod
    def _quad(x, y, w=100, h=20):
        return [[x, y], [x + w, y], [x + w, y + h], [x, y + h]]

    def test_perfect_detection_has_no_abstention_or_false_accept(self):
        gt = [{"text": "hello", "quad": self._quad(0, 0)}]
        pred = [{"text": "hello", "quad": self._quad(0, 0), "score": 0.9}]
        m = abstention_metrics(gt, pred)
        self.assertEqual(m["gt_misses"], 0)
        self.assertEqual(m["false_accepts"], 0)
        self.assertEqual(m["abstention_rate"], 0.0)
        self.assertEqual(m["false_accept_rate"], 0.0)

    def test_missed_gt_line_counts_as_abstention(self):
        gt = [{"text": "hello", "quad": self._quad(0, 0)},
              {"text": "world", "quad": self._quad(0, 40)}]
        pred = [{"text": "hello", "quad": self._quad(0, 0), "score": 0.9}]
        m = abstention_metrics(gt, pred)
        self.assertEqual(m["gt_misses"], 1)
        self.assertAlmostEqual(m["abstention_rate"], 0.5)

    def test_misrecognized_match_counts_as_false_accept(self):
        gt = [{"text": "hello", "quad": self._quad(0, 0)}]
        pred = [{"text": "hellp", "quad": self._quad(0, 0), "score": 0.9}]
        m = abstention_metrics(gt, pred)
        self.assertEqual(m["false_accepts"], 1)
        self.assertEqual(m["false_accept_rate"], 1.0)

    def test_low_confidence_threshold_flags_uncertain_lines(self):
        gt = [{"text": "hello", "quad": self._quad(0, 0)}]
        pred = [{"text": "hello", "quad": self._quad(0, 0), "score": 0.2}]
        self.assertEqual(abstention_metrics(gt, pred, score_thr=0.5)["low_confidence"], 1)
        self.assertEqual(abstention_metrics(gt, pred, score_thr=0.1)["low_confidence"], 0)


def tier_b_ground_truth():
    """A minimal Tier-B ground-truth list with explicit family fields."""
    return [
        {
            "id": "font_letter",
            "slice": "letter",
            "image": "images/font_letter.png",
            "sha256": "a" * 64,
            "width": 800,
            "height": 300,
            "family": "font_letter",
            "lines": [],
            "font": "dejavu_sans",
            "size": 26,
        },
        {
            "id": "geo_rotate",
            "slice": "geometric_rotate",
            "image": "images/geo_rotate.png",
            "sha256": "b" * 64,
            "width": 900,
            "height": 400,
            "family": "letter_base",
            "lines": [],
            "degradation": "rotate",
        },
        {
            "id": "photo_noise",
            "slice": "photometric_noise",
            "image": "images/photo_noise.png",
            "sha256": "c" * 64,
            "width": 900,
            "height": 400,
            "family": "letter_base",
            "lines": [],
            "degradation": "noise",
        },
    ]


class TestTierBManifest(unittest.TestCase):
    """Tier-B ground truth carries explicit family fields; the manifest
    generator must honour them and keep derived images in one split."""

    def test_family_for_prefers_explicit_family_field(self):
        doc = {"id": "geo_rotate", "family": "letter_base"}
        self.assertEqual(family_for("geo_rotate", doc), "letter_base")

    def test_family_for_falls_back_without_family_field(self):
        # Tier-A records have no family field; id-based overrides still apply.
        self.assertEqual(family_for("degraded_blur", {"id": "degraded_blur"}), "latin0")
        self.assertEqual(family_for("receipt", {"id": "receipt"}), "receipt")

    def test_tier_b_degradations_share_letter_base_family(self):
        gt = tier_b_ground_truth()
        fixtures = build_fixtures(gt)
        by_family = {}
        for f in fixtures:
            by_family.setdefault(f["family"], set()).add(f["split"])
        for family, splits in by_family.items():
            self.assertEqual(len(splits), 1, f"family {family} straddles splits {splits}")
        splits = {f["id"]: f["split"] for f in fixtures}
        self.assertEqual(splits["geo_rotate"], splits["photo_noise"])

    def test_tier_b_manifest_records_tier_b(self):
        gt = tier_b_ground_truth()
        summary = {"generated_utc": "2026-12-27T00:00:00Z", "seed": 1,
                   "tier": "B", "slices": ["letter"]}
        manifest = build_manifest(gt, summary)
        self.assertEqual(manifest["tier"], "B")

    def test_tier_b_generated_manifest_validates(self):
        import tempfile

        gt = tier_b_ground_truth()
        summary = {"generated_utc": "2026-12-27T00:00:00Z", "seed": 1,
                   "tier": "B", "slices": ["letter"]}
        manifest = build_manifest(gt, summary)
        with tempfile.TemporaryDirectory() as tmp:
            manifest["_base_dir"] = tmp
            validate_manifest(manifest, verify_hashes=True)


if __name__ == "__main__":
    unittest.main()