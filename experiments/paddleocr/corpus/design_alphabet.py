#!/usr/bin/env python3
"""Design-time check for the shipped 5x7 template alphabet.

Parses the template table directly from the Rust engine source so this check
can never drift from what ships. It is a fast, cargo-free pre-check; the
authoritative correctness gates are the Rust tests
(`expanded_alphabet_is_present_and_classifiable` and
`every_template_round_trips_through_full_pipeline` in lib.rs), which this
script supplements rather than replaces.

Hard failures (the alphabet is broken):
1. A character appears twice, or a template has no ink.
2. Two distinct templates are identical after inked-extent normalization
   (Hamming distance 0): the nearest-neighbour classifier can never tell
   them apart, so one of them is unreachable.

Design-margin warnings (reported, not fatal):
3. Pairs closer than 3 cells after normalization. The shipped 5x7 set
   legitimately contains near-twins (5/S, D/O) that real pixel fonts share;
   clean-input correctness is guaranteed by the Rust round-trip test, so a
   tight margin is a robustness note, not a defect.

Not part of the runtime; run manually when the alphabet changes:
    python3 experiments/paddleocr/corpus/design_alphabet.py
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

W, H = 5, 7
CELLS = W * H
REPO_ROOT = Path(__file__).resolve().parents[3]
LIB_RS = REPO_ROOT / "crates" / "clearocr-classical" / "src" / "lib.rs"

ENTRY = re.compile(
    r"\(\s*('(?:\\'|[^'])')\s*,\s*\[((?:\s*\"[01]{5}\",?)+)\s*\]\s*,?\s*\)",
    re.S,
)


def load_templates() -> dict[str, list[str]]:
    source = LIB_RS.read_text(encoding="utf-8")
    match = re.search(r"fn templates\(\).*?\n\}\n", source, re.S)
    if match is None:
        sys.exit("ERROR: templates() not found in lib.rs")
    alphabet: dict[str, list[str]] = {}
    for char, rows in ENTRY.findall(match.group(0)):
        key = char.strip("'").replace("\\'", "'")
        if key in alphabet:
            sys.exit(f"ERROR: duplicate template {key!r}")
        pattern = re.findall(r'"([01]{5})"', rows)
        if len(pattern) != H:
            sys.exit(f"ERROR: template {key!r} has {len(pattern)} rows, expected {H}")
        alphabet[key] = pattern
    if not alphabet:
        sys.exit("ERROR: no templates parsed")
    return alphabet


def normalize(rows: list[str]) -> list[str]:
    """Mirror of the engine's normalize_template: crop to the inked extent and
    stretch back to the full 5x7 grid with the same integer-division mapping."""
    inked_rows = [i for i, r in enumerate(rows) if "1" in r]
    inked_cols = [j for j in range(W) if any(r[j] == "1" for r in rows)]
    if not inked_rows or not inked_cols:
        return rows
    r0, r1 = inked_rows[0], inked_rows[-1]
    c0, c1 = inked_cols[0], inked_cols[-1]
    if r0 == 0 and r1 == H - 1 and c0 == 0 and c1 == W - 1:
        return rows
    out = []
    for ty in range(H):
        sy = r0 + ty * (r1 - r0 + 1) // H
        row = ""
        for tx in range(W):
            sx = c0 + tx * (c1 - c0 + 1) // W
            row += rows[min(sy, r1)][min(sx, c1)]
        out.append(row)
    return out


def hamming(a: list[str], b: list[str]) -> int:
    return sum(x != y for ra, rb in zip(a, b) for x, y in zip(ra, rb))


def main() -> None:
    alphabet = load_templates()
    normalized = {ch: normalize(rows) for ch, rows in alphabet.items()}
    chars = sorted(alphabet)

    failures: list[str] = []
    warnings: list[str] = []

    # Hard: every template must carry ink.
    for ch, rows in alphabet.items():
        if sum(r.count("1") for r in rows) == 0:
            failures.append(f"empty template: {ch!r} has no ink")

    # Hard + margin: pairwise separation between normalized templates.
    worst = (CELLS, None, None)
    for i, a in enumerate(chars):
        for b in chars[i + 1:]:
            d = hamming(normalized[a], normalized[b])
            if d < worst[0]:
                worst = (d, a, b)
            if d == 0:
                failures.append(f"collision: {a!r} and {b!r} are identical after normalization")
            elif d < 3:
                warnings.append(f"tight margin: {a!r} vs {b!r} distance {d}")

    if failures:
        for f in failures:
            print(f"FAIL: {f}")
        sys.exit(1)

    for w in warnings:
        print(f"WARN: {w}")
    print(
        f"OK: {len(alphabet)} templates, min pairwise distance {worst[0]} "
        f"({worst[1]!r}/{worst[2]!r}), {len(warnings)} tight-margin pair(s)"
    )


if __name__ == "__main__":
    main()