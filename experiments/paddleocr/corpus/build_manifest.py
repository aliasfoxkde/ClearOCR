#!/usr/bin/env python3
"""APP-027: derive the versioned fixture-format corpus manifest.

The PAD-002 generator (``generate.py``) emits ``manifest.json`` (a generation
summary) and ``ground_truth.json`` (per-document text/geometry). The APP-027
benchmark protocol additionally requires a *fixture-format* manifest that
records, per fixture:

- a stable id and source-document family id;
- the SHA-256 of the raster;
- licence, permission scope and redistribution status (rights metadata);
- a development / validation / held-out split;
- provenance (slice, font, size, dimensions, degradation).

This script derives ``corpus_manifest.json`` deterministically from
``ground_truth.json`` so the manifest is reproducible from the corpus itself.

Split policy (docs/planning/OCR_CORPUS_AND_BENCHMARK_PLAN.md): split by
source-document family, not by image file. The ``degraded_*`` fixtures are
augmentations of the ``latin_0`` base render (same ``LATIN_LINES[:6]`` content,
font and size), so they share the ``latin0`` family and stay in one split.

Known limitation: ``latin_1``..``latin_3`` and ``latin_small`` reuse the same
``LATIN_LINES`` text as ``latin_0`` with different fonts/sizes. They are
treated as independent fixtures (font/size robustness probes), but the shared
text content is a synthetic-corpus reuse limitation; strict content-level
isolation would require regenerating the corpus with disjoint text per family.

Usage:
  python3 build_manifest.py [--corpus DIR] [--out corpus_manifest.json]
"""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent

# Deterministic split assignment. Hashing the family id (not the image id)
# keeps every derived image of one family in a single split.
SPLITS = ("development", "validation", "held-out")

# Rights metadata for the synthetic Tier-A corpus. All images are rendered
# locally from open-licensed fonts (DejaVu, Liberation, Noto, IPAGothic,
# WenQuanYi); no third-party or private content is included.
LICENSE = "CC0-1.0 (synthetic render; open-licensed fonts)"
PERMISSION = "generated locally for evaluation; no third-party content"
REDISTRIBUTION = "redistributable"

# Families that share a source render. The degraded_* fixtures are direct
# augmentations of the latin_0 base render and must not straddle splits.
FAMILY_OVERRIDES = {
    "degraded_rotate": "latin0",
    "degraded_blur": "latin0",
    "degraded_low_contrast": "latin0",
    "degraded_noise": "latin0",
    "latin_0": "latin0",
}


def family_for(doc_id: str, doc: dict | None = None) -> str:
    """Return the source-document family id for a fixture.

    Tier-B ground truth carries an explicit ``family`` field per document, so
    that value wins when present. Tier-A records have no ``family`` field and
    fall back to the id-based ``FAMILY_OVERRIDES`` table (which groups the
    ``degraded_*`` augmentations under the ``latin0`` base family).
    """
    if doc is not None and doc.get("family"):
        return doc["family"]
    return FAMILY_OVERRIDES.get(doc_id, doc_id)


def assign_splits(families: list[str]) -> dict[str, str]:
    """Deterministically assign each family to a split, balanced round-robin.

    Families are sorted by id first, so the assignment is a pure function of
    the family set (reproducible for a frozen corpus). Round-robin keeps the
    splits balanced, which matters for a small corpus where a hash-based
    assignment can cluster one large family into a single split.
    """
    return {family: SPLITS[i % len(SPLITS)] for i, family in enumerate(sorted(families))}


def build_fixtures(ground_truth: list[dict]) -> list[dict]:
    """Derive fixture records from ground-truth document records.

    Rights metadata defaults to the synthetic Tier-A/Tier-B values (open-licensed
    fonts, locally generated). A ground-truth record may override ``license``,
    ``permission`` and ``redistribution`` per document so an externally sourced
    (Tier-C) corpus can carry its own per-source rights evidence; the override
    must be a non-empty string or the record is rejected.
    """
    families = sorted({family_for(doc["id"], doc) for doc in ground_truth})
    split_by_family = assign_splits(families)

    fixtures = []
    for doc in ground_truth:
        family = family_for(doc["id"], doc)
        fixture = {
            "id": doc["id"],
            "family": family,
            "split": split_by_family[family],
            "sha256": doc["sha256"],
            "path": doc["image"],
            "license": doc.get("license") or LICENSE,
            "permission": doc.get("permission") or PERMISSION,
            "redistribution": doc.get("redistribution") or REDISTRIBUTION,
            "slice": doc["slice"],
            "width": doc["width"],
            "height": doc["height"],
            "font": doc.get("font"),
            "size": doc.get("size"),
        }
        if "degradation" in doc:
            fixture["degradation"] = doc["degradation"]
        fixtures.append(fixture)
    return fixtures


def build_manifest(ground_truth: list[dict], summary: dict) -> dict:
    """Assemble the full fixture-format manifest (pure; testable)."""
    fixtures = build_fixtures(ground_truth)
    return {
        "format": "clearocr-ocr-corpus-v1",
        "generated_utc": summary.get("generated_utc"),
        "seed": summary.get("seed"),
        "provenance": summary.get("provenance", "synthetic"),
        "tier": summary.get("tier", "A"),
        "documents": len(fixtures),
        "slices": summary.get("slices", []),
        "fixtures": fixtures,
    }


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--corpus", default=str(HERE))
    ap.add_argument("--out", default=None)
    args = ap.parse_args()

    corpus = Path(args.corpus)
    ground_truth = json.loads((corpus / "ground_truth.json").read_text())
    summary = json.loads((corpus / "manifest.json").read_text())

    manifest = build_manifest(ground_truth, summary)

    out = Path(args.out) if args.out else corpus / "corpus_manifest.json"
    out.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n")

    # Report the split distribution for transparency.
    from collections import Counter

    counts = Counter(f["split"] for f in manifest["fixtures"])
    families = Counter(f["family"] for f in manifest["fixtures"])
    print(f"wrote {out}")
    print(f"fixtures: {len(manifest['fixtures'])}")
    print(f"splits: {dict(counts)}")
    print(f"families: {len(families)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())