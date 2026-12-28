#!/bin/sh
# Orchestrates the searchable-PDF visual regression harness:
#   1. export-searchable.mjs  - builds exports from fixtures, verifies alignment
#   2. visual_regression.py   - pixel-compares source vs export in two readers
# Exits non-zero if any step fails.
set -eu
cd "$(dirname "$0")"
node export-searchable.mjs
python3 visual_regression.py