# Scripts

Place model manifest verification, opt-in model downloads, corpus preparation, and release automation here. Downloads must verify pinned SHA-256 hashes.

## Security pattern scan

`scan-security.sh` runs the Aegis pattern scanner over the repository. It uses `.aegisignore` to skip vendored and untracked noise and `.aegis-baseline.json` to suppress known false positives, so the exit code reflects only new findings.

Aegis is a local developer tool and is not published to crates.io; install it from the project toolchain before running the script. After intentional changes that shift known false positives, regenerate the baseline:

    aegis --format json scan -c production . \
      | jq '{findings: [.findings[] | {fingerprint}]}' > .aegis-baseline.json
