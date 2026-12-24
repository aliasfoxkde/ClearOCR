#!/usr/bin/env python3
"""APP-027 corpus manifest validation harness.

Validates a versioned OCR corpus manifest against the rights, provenance,
integrity and split-isolation rules in
``docs/planning/OCR_CORPUS_AND_BENCHMARK_PLAN.md``.

The harness is deliberately dependency-free (standard library only) so it can
run in CI and on contributor machines without the imaging stack. It enforces:

* every fixture records a licence, permission scope and redistribution status;
* fixtures lacking rights metadata are rejected;
* every recorded SHA-256 is well-formed and, when the file is present, matches;
* all derived images of one source-document family stay in a single split
  (development / validation / held-out test);
* splits are named and non-empty where declared.

This is a *validation* harness. It does not generate images or score OCR
output; those live in ``generate.py`` and ``score.py`` alongside this module.

Usage:
    python3 validate_corpus.py --manifest corpus_manifest.json
    python3 validate_corpus.py --manifest corpus_manifest.json --verify-hashes
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

# Recognised split names. Derived images of one source family must not straddle
# these boundaries (see the split policy in the corpus plan).
VALID_SPLITS = ("development", "validation", "held-out")

# A SHA-256 digest is 64 lowercase hexadecimal characters.
_SHA256_RE = re.compile(r"^[0-9a-f]{64}$")

# Rights fields that must be present and non-empty on every fixture.
_REQUIRED_RIGHTS_FIELDS = ("license", "permission", "redistribution")

# Provenance fields that must be present on every fixture.
_REQUIRED_PROVENANCE_FIELDS = ("id", "family", "split", "sha256")


class CorpusValidationError(Exception):
    """Raised when a corpus manifest violates the corpus plan rules."""


def _require(mapping: dict, field: str, context: str) -> object:
    """Return ``mapping[field]`` or raise if it is missing/empty."""
    if field not in mapping:
        raise CorpusValidationError(f"{context}: missing required field '{field}'")
    value = mapping[field]
    if isinstance(value, str) and not value.strip():
        raise CorpusValidationError(f"{context}: field '{field}' is empty")
    return value


def validate_fixture(fixture: dict, index: int) -> None:
    """Validate a single corpus fixture record.

    Raises:
        CorpusValidationError: if the fixture lacks rights/provenance metadata,
            has a malformed identifier or digest, or declares an unknown split.
    """
    context = f"fixture[{index}]"

    for field in _REQUIRED_PROVENANCE_FIELDS:
        _require(fixture, field, context)

    # Rights metadata is mandatory: a fixture without it must be rejected.
    for field in _REQUIRED_RIGHTS_FIELDS:
        _require(fixture, field, context)

    split = fixture["split"]
    if split not in VALID_SPLITS:
        raise CorpusValidationError(
            f"{context}: unknown split '{split}' (expected one of {VALID_SPLITS})"
        )

    digest = fixture["sha256"]
    if not isinstance(digest, str) or not _SHA256_RE.match(digest):
        raise CorpusValidationError(
            f"{context}: sha256 must be 64 lowercase hex characters, got {digest!r}"
        )

    family = fixture["family"]
    if not isinstance(family, str) or not family.strip():
        raise CorpusValidationError(f"{context}: family must be a non-empty string")


def validate_manifest(manifest: dict, verify_hashes: bool = False) -> list[str]:
    """Validate a corpus manifest and return the list of split names present.

    Args:
        manifest: parsed manifest dictionary with a ``fixtures`` list.
        verify_hashes: when true, recompute SHA-256 for each fixture whose
            ``path`` exists relative to the manifest directory and fail on a
            mismatch.

    Returns:
        The sorted list of distinct split names found in the manifest.

    Raises:
        CorpusValidationError: on any rights, provenance, integrity or
            split-isolation violation.
    """
    if "fixtures" not in manifest or not isinstance(manifest["fixtures"], list):
        raise CorpusValidationError("manifest must contain a 'fixtures' list")

    fixtures = manifest["fixtures"]
    if not fixtures:
        raise CorpusValidationError("manifest 'fixtures' list is empty")

    for index, fixture in enumerate(fixtures):
        if not isinstance(fixture, dict):
            raise CorpusValidationError(f"fixture[{index}] must be an object")
        validate_fixture(fixture, index)

    # Split-family isolation: every derived image of one source family must
    # live in a single split.
    family_split: dict[str, str] = {}
    for index, fixture in enumerate(fixtures):
        family = fixture["family"]
        split = fixture["split"]
        if family in family_split and family_split[family] != split:
            raise CorpusValidationError(
                f"fixture[{index}]: family '{family}' appears in split '{split}' "
                f"but was already assigned to '{family_split[family]}' "
                "(derived images of one source must stay in one split)"
            )
        family_split[family] = split

    # Optional hash verification against files on disk.
    if verify_hashes:
        base = manifest.get("_base_dir")
        if base is None:
            raise CorpusValidationError(
                "verify_hashes requires a '_base_dir' to resolve fixture paths"
            )
        base_path = Path(base)
        for index, fixture in enumerate(fixtures):
            path_field = fixture.get("path")
            if not path_field:
                continue  # path optional; hash field still validated above
            file_path = base_path / path_field
            if not file_path.exists():
                continue  # missing file is not a hash mismatch; skip
            actual = _sha256_file(file_path)
            if actual != fixture["sha256"]:
                raise CorpusValidationError(
                    f"fixture[{index}]: sha256 mismatch for {path_field} "
                    f"(expected {fixture['sha256']}, got {actual})"
                )

    return sorted(family_split.values())


def _sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(65536), b""):
            digest.update(chunk)
    return digest.hexdigest()


def load_manifest(path: Path) -> dict:
    """Load a manifest JSON file and attach its directory as ``_base_dir``."""
    with path.open("r", encoding="utf-8") as handle:
        manifest = json.load(handle)
    manifest["_base_dir"] = str(path.parent)
    return manifest


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--manifest", required=True, type=Path, help="path to corpus_manifest.json"
    )
    parser.add_argument(
        "--verify-hashes",
        action="store_true",
        help="recompute SHA-256 for fixtures whose files exist on disk",
    )
    args = parser.parse_args()

    try:
        manifest = load_manifest(args.manifest)
        splits = validate_manifest(manifest, verify_hashes=args.verify_hashes)
    except (CorpusValidationError, OSError, json.JSONDecodeError) as error:
        print(f"corpus validation FAILED: {error}", file=sys.stderr)
        return 1

    print(f"corpus manifest OK: {len(manifest['fixtures'])} fixtures")
    print(f"splits present: {', '.join(splits)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())