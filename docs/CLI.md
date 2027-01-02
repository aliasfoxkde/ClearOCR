# ClearOCR CLI reference

**Status:** current
**Applies to:** `clearocr-cli` (binary `clearocr`)

The CLI is the headless surface of ClearOCR: local deterministic OCR for
clean printed Latin text, plus an explicit model manager for the optional
neural backend. Everything runs locally; nothing is uploaded, and no model
is ever downloaded without an explicit `clearocr model fetch`.

## Quick start

```sh
clearocr scan.png                     # recognized text on stdout
clearocr scan.png --json              # full structured document as JSON
cat scan.png | clearocr -             # read an image from stdin
clearocr model fetch                  # explicitly download neural assets
clearocr model status                 # check availability and integrity
```

## Commands

### `clearocr [INPUT]` — recognize

| Flag | Default | Meaning |
|------|---------|---------|
| `--min-score <0..1>` | `0.66` | Minimum template similarity; not a calibrated probability. |
| `--binarization <otsu\|sauvola>` | `otsu` | Binarization strategy for the classical engine. |
| `--json` | off | Emit the complete structured document as JSON. |
| `--engine <id>` | `classical-template-baseline` | Engine id to dispatch recognition to. |
| `--router-fallback <id>` | off | Route uncertain lines to the named fallback engine. |
| `--model-dir <dir>` | `models` | Neural model asset directory (neural builds). |
| `--ort-lib <path>` | `libonnxruntime.so` | ONNX Runtime shared library (neural builds). |
| `--help`, `-h` | — | Print help (layered: root, subcommand, and per-action). |
| `--version`, `-V` | — | Print version. |

`INPUT` may be `-` to read the image from stdin (binary-safe, same 12 MiB
budget). Plain output prints recognized text on stdout and writes a review
warning to stderr when glyphs were rejected; `--json` writes only JSON to
stdout.

### `clearocr model <action>` — neural model management

| Action | Flags | Meaning |
|--------|-------|---------|
| `fetch` | `--dir`, `--retries`, `--timeout-secs`, `--max-bytes`, `--dry-run` | Download and SHA-256-verify the PP-OCRv6 Small detector and recognizer. Idempotent: present, verified files are skipped. `--dry-run` previews the plan without network or writes. |
| `status` | `--dir`, `--json` | Report backend availability and per-file integrity (`verified` / `checksum_mismatch` / `missing`). |
| `clear` | `--dir` | Remove downloaded model files. |
| `license` | — | Show the model license and provenance. |

### `clearocr profile validate <path>` — profile validation

Parses a `clearocr.workflow` v1 profile through the shared application
service and reports schema, version, step and limit validation. `--json`
emits a machine-readable report. Exits 0 when valid, 2 when invalid.

### `clearocr workflow --profile <path> [INPUTS...]` — batch execution

Executes a workflow profile over input files through the shared service.
`--json` emits the complete run report. Per-file 12 MiB limit applies.

### `clearocr watch --root <ROOTS>` — folder scan and batch recognition

Scans configured root directories for images, deduplicates by SHA-256
content hash, processes through a bounded queue, and writes recognized
text atomically. Failed files are quarantined with a reason. Designed for
OS-scheduler invocation (cron, systemd timer) rather than a permanent
daemon.

| Flag | Default | Meaning |
|------|---------|---------|
| `--root <ROOTS>` | — | Root directories to scan (repeatable). |
| `--output <dir>` | `output` | Output directory for recognized text files. |
| `--quarantine <dir>` | `quarantine` | Quarantine directory for failed files. |
| `--state-file <path>` | `.clearocr-watch-state.json` | State file for hash dedupe tracking. |
| `--max-files <n>` | `0` | Maximum files per run (`0` = unlimited). |
| `--recursive` | off | Scan directories recursively. |
| `--json` | off | Emit the run report as JSON. |

## Exit codes

| Code | Meaning |
|------|---------|
| `0` | Success. |
| `2` | Error: usage error, missing or invalid input, validation failure, or engine failure. |

Errors are written to stderr with a `clearocr:` prefix. Machine-readable
surfaces (`--json`) write only the payload to stdout.

## Pipeline examples

```sh
# Recognize and post-process
clearocr scan.png | tr -d '\r' > scan.txt

# Batch over a directory
for f in scans/*.png; do clearocr "$f" --json > "${f%.png}.json"; done

# Preview a model download before committing
clearocr model fetch --dry-run

# Validate a profile in CI
clearocr profile validate profile.json --json

# Batch-scan a folder via cron/systemd timer
clearocr watch --root /path/to/scans --output /path/to/text --recursive
```

## Resource limits

- Input images: 12 MiB per file (file or stdin).
- Model fetch: per-request timeout (default 60 s), retries (default 2),
  and a total byte budget (default 512 MiB, `0` = unlimited).

## Related

- [Success metrics](standards/SUCCESS_METRICS.md) — scored quality rubric.
- [Adapter parity](standards/ADAPTER_PARITY.md) — CLI/HTTP/MCP error contract.
- [Benchmarks](BENCHMARKS.md) — measured latency and accuracy.