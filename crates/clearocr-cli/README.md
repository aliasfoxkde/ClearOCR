# clearocr-cli

`clearocr` is the headless CLI surface of ClearOCR: local deterministic OCR
for clean printed Latin text, plus an explicit model manager for the optional
neural backend. Everything runs locally; nothing is uploaded, and no model is
ever downloaded without an explicit `clearocr model fetch`.

## Quick start

```sh
clearocr scan.png                     # recognized text on stdout
clearocr scan.png --json              # full structured document as JSON
cat scan.png | clearocr -             # read an image from stdin
clearocr model fetch                  # explicitly download neural assets
clearocr model status                 # check availability and integrity
```

## Recognition

| Flag | Default | Meaning |
|------|---------|---------|
| `--min-score <0..1>` | `0.66` | Minimum template similarity; not a calibrated probability. |
| `--binarization <otsu\|sauvola>` | `otsu` | Binarization strategy for the classical engine. |
| `--json` | off | Emit the complete structured document as JSON. |
| `--engine <id>` | `classical-template-baseline` | Engine id to dispatch recognition to. |
| `--router-fallback <id>` | off | Route uncertain lines to the named fallback engine. |
| `--model-dir <dir>` | `models` | Neural model asset directory (neural builds). |
| `--ort-lib <path>` | `libonnxruntime.so` | ONNX Runtime shared library (neural builds). |

`INPUT` may be `-` to read the image from stdin (binary-safe, same 12 MiB
budget). Plain output prints recognized text on stdout; `--json` writes only
JSON to stdout.

## Routing

The selective router routes uncertain lines to a fallback engine. Set
`--router-fallback <id>` to enable it; if the fallback engine is configured
but not registered, uncertain lines are marked `fallback_unavailable`. If the
engine runs but fails, they are marked `fallback_failed`. Routing decisions
are observable in JSON output via `pages[].routing`.

## Model management

| Action | Flags | Meaning |
|--------|-------|---------|
| `fetch` | `--dir`, `--retries`, `--timeout-secs`, `--max-bytes`, `--dry-run` | Download and SHA-256-verify the PP-OCRv6 Small detector and recognizer. Idempotent. `--dry-run` previews the plan without network or writes. |
| `status` | `--dir`, `--json` | Report backend availability and per-file integrity (`verified` / `checksum_mismatch` / `missing`). |
| `clear` | `--dir` | Remove downloaded model files. |
| `license` | — | Show the model license and provenance. |

## Profile validation

`clearocr profile validate <path> [--json]` parses a `clearocr.workflow` v1
profile through the shared application service and reports schema, version,
step and limit validation. Exits 0 when valid, 2 when invalid.

## Workflow execution

`clearocr workflow --profile <path> [INPUTS...] [--json]` executes a workflow
profile over input files through the shared service. Per-file 12 MiB limit
applies.

## Folder watch

`clearocr watch --root <ROOTS> [--output <dir>] [--recursive] [--json]` scans
configured root directories for images, deduplicates by SHA-256 content hash,
processes through a bounded queue, and writes recognized text atomically.
Failed files are quarantined with a reason. Designed for OS-scheduler
invocation (cron, systemd timer) rather than a permanent daemon.

## Global options

| Flag | Meaning |
|------|---------|
| `--help`, `-h` | Print help (layered: root, subcommand, and per-action). |
| `--version`, `-V` | Print version. |

## Exit codes

| Code | Meaning |
|------|---------|
| `0` | Success. |
| `2` | Error: usage error, missing or invalid input, validation failure, or engine failure. |

Errors are written to stderr with a `clearocr:` prefix.

## Full reference

See [docs/CLI.md](../../docs/CLI.md) for the complete CLI reference including
resource limits, pipeline examples, and adapter parity notes.
