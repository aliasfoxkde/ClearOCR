# Privacy and Security

## Privacy
ClearOCR is designed for local processing. No account, mandatory cloud OCR, telemetry, or automatic model download is required by the current design. Optional models are separately acquired. Browser-specific privacy guarantees cannot be made until the browser app is implemented and tested.

## Input safety
Images are untrusted. Size limits exist, but robust defenses against decompression bombs, pathological dimensions, decoder vulnerabilities, and CPU/memory exhaustion remain outstanding.

## Network exposure
The HTTP API binds to loopback by default. Do not expose it to public or untrusted networks as-is. Authentication, authorization, rate limiting, origin policy, and production operational controls are not implemented.

## Licensing
ClearOCR-authored application code is MIT licensed. Third-party dependencies, datasets, fonts, and model artifacts retain their own terms. Review the repository's third-party license register before redistribution.
