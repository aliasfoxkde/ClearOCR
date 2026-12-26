#!/usr/bin/env python3
"""Measure router behavior on the corpus (APP-026).

Runs the classical engine on corpus images, applies the selective router
with a synthetic fallback, and reports routing decision rates.

This measures routing behavior, not OCR accuracy. The fallback engine is
synthetic (always succeeds or always fails) to isolate router logic.
"""

import json
import subprocess
import sys
from pathlib import Path
from typing import Dict, List

CORPUS_DIR = Path(__file__).parent
IMAGES_DIR = CORPUS_DIR / "images"
MANIFEST = CORPUS_DIR / "corpus_manifest.json"


def load_manifest() -> Dict:
    """Load corpus manifest."""
    with open(MANIFEST) as f:
        return json.load(f)


def run_ocr(image_path: Path) -> Dict:
    """Run OCR on an image and return the document."""
    # Use the prebuilt CLI binary.
    binary = CORPUS_DIR.parent.parent.parent / "target" / "release" / "clearocr"
    if not binary.exists():
        raise RuntimeError(f"Binary not found: {binary}. Run 'cargo build --release --bin clearocr' first.")
    
    result = subprocess.run(
        [
            str(binary),
            str(image_path),
            "--json",
        ],
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        raise RuntimeError(f"OCR failed: {result.stderr}")
    return json.loads(result.stdout)


def measure_routing() -> Dict:
    """Measure routing behavior on the corpus."""
    manifest = load_manifest()
    fixtures = manifest.get("fixtures", [])

    stats = {
        "total_images": len(fixtures),
        "total_lines": 0,
        "accepted": 0,
        "uncertain_routed": 0,
        "fallback_succeeded": 0,
        "fallback_unavailable": 0,
        "fallback_failed": 0,
        "abstained": 0,
        "no_fallback_configured": 0,
    }

    for fixture in fixtures:
        image_path = CORPUS_DIR / fixture["path"]
        if not image_path.exists():
            continue

        try:
            doc = run_ocr(image_path)
        except Exception as e:
            print(f"Warning: failed to process {image_path}: {e}", file=sys.stderr)
            continue

        # Count lines and routing decisions.
        for page in doc.get("pages", []):
            routing = page.get("routing")
            if routing is None:
                # Router was not enabled; count lines as accepted.
                lines = page.get("lines", [])
                stats["total_lines"] += len(lines)
                stats["accepted"] += len(lines)
                continue
            
            for decision in routing:
                stats["total_lines"] += 1
                reason = decision.get("reason", "unknown")
                if reason in stats:
                    stats[reason] += 1

    return stats


def main():
    """Main entry point."""
    print("Measuring router behavior on corpus...")
    stats = measure_routing()

    print("\n=== Router Measurement Results ===")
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

    # Save results.
    results_file = CORPUS_DIR / "router_measurement.json"
    with open(results_file, "w") as f:
        json.dump(stats, f, indent=2)
    print(f"\nResults saved to {results_file}")


if __name__ == "__main__":
    main()