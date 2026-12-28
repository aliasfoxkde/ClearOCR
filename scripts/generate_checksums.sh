#!/bin/bash
set -e

# Generate SHA256 checksums for release artifacts.
# Usage: ./scripts/generate_checksums.sh <artifact-dir>

ARTIFACT_DIR="${1:-.}"

if [ ! -d "$ARTIFACT_DIR" ]; then
    echo "Error: artifact directory not found: $ARTIFACT_DIR"
    exit 1
fi

echo "Generating SHA256 checksums for artifacts in $ARTIFACT_DIR..."

# Find all files (excluding checksums themselves) and generate SHA256 sums.
find "$ARTIFACT_DIR" -type f \
    ! -name "*.sha256" \
    ! -name "*.md5" \
    ! -name "SHA256SUMS*" \
    ! -name "MD5SUMS*" \
    -exec sha256sum {} \; > "$ARTIFACT_DIR/SHA256SUMS.txt"

echo "✓ SHA256 checksums written to $ARTIFACT_DIR/SHA256SUMS.txt"
cat "$ARTIFACT_DIR/SHA256SUMS.txt"
