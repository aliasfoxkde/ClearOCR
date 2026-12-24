#!/usr/bin/env sh
# Run the Aegis pattern scan against the repository root.
#
# The scan uses .aegisignore to skip vendored/untracked noise and
# .aegis-baseline.json to suppress known false positives, so the exit
# code reflects only NEW findings. Regenerate the baseline after
# intentional changes with:
#
#   aegis --format json scan -c production . \
#     | jq '{findings: [.findings[] | {fingerprint}]}' > .aegis-baseline.json
#
# Aegis is a local developer tool (not published to crates.io); install
# it from the project's toolchain before running this script.
set -eu

repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo_root"

if ! command -v aegis >/dev/null 2>&1; then
  echo "aegis not found on PATH; install the Aegis scanner first." >&2
  exit 127
fi

exec aegis --format json scan -c production --baseline .aegis-baseline.json .
