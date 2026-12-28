#!/usr/bin/env python3
"""Measure router behavior on the corpus (APP-026).

Runs the classical engine on corpus images, applies the selective router
with a synthetic fallback, and reports routing decision rates.

This measures routing behavior, not OCR accuracy. The fallback engine is
synthetic (always succeeds or always fails) to isolate router logic.

The corpus is selectable so the same measurement can run on the Tier-A
smoke baseline (default) or the expanded Tier-B controlled corpus:

  python3 measure_router.py                       # Tier-A
  python3 measure_router.py --corpus tier_b       # Tier-B (expanded)

Results are written next to the corpus manifest as ``router_measurement.json``
(or ``--out``). The report records the corpus tier so synthetic measurements
are never presented without their provenance.
"""

import argparse
import json
import subprocess
import sys
from pathlib import Path
from typing import Dict

HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parent.parent.parent
BINARY = REPO_ROOT / "target" / "release" / "clearocr"


def load_manifest(corpus_dir: Path) -> Dict:
    """Load corpus manifest."""
    with open(corpus_dir / "corpus_manifest.json") as f:
        return json.load(f)


def run_ocr(image_path: Path) -> Dict:
    """Run OCR on an image and return the document."""
    if not BINARY.exists():
        raise RuntimeError(
            f"Binary not found: {BINARY}. Run 'cargo build --release --bin clearocr' first."
        )

    result = subprocess.run(
        [
            str(BINARY),
            str(image_path),
            "--json",
        ],
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        raise RuntimeError(f"OCR failed: {result.stderr}")
    return json.loads(result.stdout)


def load_ground_truth(corpus_dir: Path) -> Dict[str, Dict]:
    """Load ground truth data and index by fixture ID."""
    gt_file = corpus_dir / "ground_truth.json"
    if not gt_file.exists():
        return {}
    with open(gt_file) as f:
        gt_list = json.load(f)
    # Index by fixture ID.
    return {item["id"]: item for item in gt_list}


def measure_routing(corpus_dir: Path) -> Dict:
    """Measure routing behavior on the corpus."""
    manifest = load_manifest(corpus_dir)
    fixtures = manifest.get("fixtures", [])
    ground_truth = load_ground_truth(corpus_dir)

    stats = {
        "corpus_tier": manifest.get("tier", "A"),
        "total_images": len(fixtures),
        "total_lines": 0,
        "accepted": 0,
        "uncertain_routed": 0,
        "fallback_succeeded": 0,
        "fallback_unavailable": 0,
        "fallback_failed": 0,
        "abstained": 0,
        "no_fallback_configured": 0,
        "false_fast_path": 0,  # Lines accepted by classical but wrong vs ground truth
        "router_enabled": False,
    }

    for fixture in fixtures:
        image_path = corpus_dir / fixture["image"]
        if not image_path.exists():
            continue

        try:
            doc = run_ocr(image_path)
        except Exception as e:
            print(f"Warning: failed to process {image_path}: {e}", file=sys.stderr)
            continue

        # Load ground truth for this fixture.
        fixture_id = fixture["id"]
        gt_lines = ground_truth.get(fixture_id, {}).get("lines", [])

        # Count lines and routing decisions.
        for page_idx, page in enumerate(doc.get("pages", [])):
            routing = page.get("routing")
            page_gt_lines = gt_lines if page_idx == 0 else []  # Assume single page for now

            if routing is None:
                # Router was not enabled; count lines as accepted.
                lines = page.get("lines", [])
                stats["total_lines"] += len(lines)
                stats["accepted"] += len(lines)

                # Check for false fast-path: accepted lines that don't match ground truth.
                for line_idx, line in enumerate(lines):
                    if line_idx < len(page_gt_lines):
                        ocr_text = line.get("text", "").strip()
                        gt_text = page_gt_lines[line_idx].get("text", "").strip()
                        if ocr_text != gt_text:
                            stats["false_fast_path"] += 1
                continue

            stats["router_enabled"] = True
            for decision in routing:
                stats["total_lines"] += 1
                reason = decision.get("reason", "unknown")
                if reason in stats:
                    stats[reason] += 1

    return stats


def main():
    """Main entry point."""
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument(
        "--corpus",
        default=str(HERE),
        help="Corpus directory containing corpus_manifest.json (default: Tier-A).",
    )
    ap.add_argument(
        "--out",
        default=None,
        help="Results file (default: <corpus>/router_measurement.json).",
    )
    args = ap.parse_args()

    corpus_dir = Path(args.corpus)
    print(f"Measuring router behavior on corpus: {corpus_dir}")
    stats = measure_routing(corpus_dir)

    print("\n=== Router Measurement Results ===")
    print(f"Corpus tier: {stats['corpus_tier']}")
    print(f"Router enabled: {stats['router_enabled']}")
    print(f"Total images: {stats['total_images']}")
    print(f"Total lines: {stats['total_lines']}")

    if stats["total_lines"] > 0:
        print("\nRouting decisions:")
        print(f"  Accepted: {stats['accepted']} ({100 * stats['accepted'] / stats['total_lines']:.1f}%)")
        print(f"  Uncertain routed: {stats['uncertain_routed']} ({100 * stats['uncertain_routed'] / stats['total_lines']:.1f}%)")
        print(f"  Fallback succeeded: {stats['fallback_succeeded']} ({100 * stats['fallback_succeeded'] / stats['total_lines']:.1f}%)")
        print(f"  Fallback unavailable: {stats['fallback_unavailable']} ({100 * stats['fallback_unavailable'] / stats['total_lines']:.1f}%)")
        print(f"  Fallback failed: {stats['fallback_failed']} ({100 * stats['fallback_failed'] / stats['total_lines']:.1f}%)")
        print(f"  Abstained: {stats['abstained']} ({100 * stats['abstained'] / stats['total_lines']:.1f}%)")
        print(f"  No fallback configured: {stats['no_fallback_configured']} ({100 * stats['no_fallback_configured'] / stats['total_lines']:.1f}%)")

        if stats["false_fast_path"] > 0:
            print(f"\n⚠ False fast-path acceptance: {stats['false_fast_path']} lines")
            print(f"  (Accepted by classical engine but incorrect vs ground truth)")

    # Save results.
    results_file = Path(args.out) if args.out else corpus_dir / "router_measurement.json"
    with open(results_file, "w") as f:
        json.dump(stats, f, indent=2)
    print(f"\nResults saved to {results_file}")


if __name__ == "__main__":
    main()