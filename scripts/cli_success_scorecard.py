#!/usr/bin/env python3
"""Run the repeatable ClearOCR CLI quality scorecard.

The score is evidence coverage, not OCR accuracy. Each metric is scored as the
fraction of its named checks that pass, multiplied by ten. Any unmeasured
required check fails closed.
"""

from __future__ import annotations

import argparse
import json
import math
import os
import platform
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path


METRICS = {
    "M1": "feature coverage",
    "M2": "functional correctness",
    "M3": "failure behavior",
    "M4": "resource and destructive-action safety",
    "M5": "automation usability",
    "M6": "determinism and adapter parity",
    "M7": "privacy",
    "M8": "performance and footprint",
    "M9": "platform and installation",
    "M10": "documentation and discoverability",
}

FEATURES = {
    "ocr": "Raster OCR, threshold, plain/JSON output",
    "routing": "Engine selection and fallback routing",
    "model": "Model fetch/status/clear/license",
    "profile": "Versioned profile validation",
    "workflow": "Bounded workflow execution and reporting",
}


class Scorecard:
    def __init__(self) -> None:
        self.checks: list[dict[str, object]] = []
        self.timings: dict[str, object] = {}

    def check(self, metric: str, feature: str, name: str, ok: bool, detail: str = "") -> None:
        self.checks.append(
            {
                "metric": metric,
                "feature": feature,
                "name": name,
                "passed": bool(ok),
                "detail": detail,
            }
        )

    def score(self) -> dict[str, object]:
        by_metric: dict[str, dict[str, object]] = {}
        for metric, label in METRICS.items():
            selected = [c for c in self.checks if c["metric"] == metric]
            passed = sum(bool(c["passed"]) for c in selected)
            total = len(selected)
            by_metric[metric] = {
                "name": label,
                "passed": passed,
                "total": total,
                "score": round(10 * passed / total, 1) if total else 0.0,
            }
        by_feature: dict[str, dict[str, object]] = {}
        for feature, label in FEATURES.items():
            selected = [c for c in self.checks if c["feature"] == feature]
            passed = sum(bool(c["passed"]) for c in selected)
            total = len(selected)
            by_feature[feature] = {
                "name": label,
                "passed": passed,
                "total": total,
                "score": round(10 * passed / total, 1) if total else 0.0,
            }
        all_scores = [float(v["score"]) for v in by_metric.values()] + [
            float(v["score"]) for v in by_feature.values()
        ]
        return {
            "metrics": by_metric,
            "features": by_feature,
            "minimum_score": min(all_scores, default=0.0),
            "target": 8.0,
            "all_at_target": bool(all_scores) and all(score >= 8.0 for score in all_scores),
            "checks": self.checks,
            "timings": self.timings,
        }


def execute(binary: Path, args: list[str], timeout: float = 10.0) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(
        [str(binary), *args],
        capture_output=True,
        timeout=timeout,
        check=False,
    )


def json_stdout(result: subprocess.CompletedProcess[bytes]) -> object | None:
    try:
        return json.loads(result.stdout)
    except (UnicodeDecodeError, json.JSONDecodeError):
        return None


def p95(values: list[float]) -> float:
    ordered = sorted(values)
    return ordered[max(0, math.ceil(len(ordered) * 0.95) - 1)]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--readme", type=Path)
    parser.add_argument("--platform-evidence", type=Path, default=Path("docs/metrics/cli-platform-evidence.json"))
    parser.add_argument("--report", type=Path)
    parser.add_argument("--runs", type=int, default=21)
    args = parser.parse_args()
    binary = args.binary.resolve()
    repo = args.repo.resolve()
    if not binary.is_file():
        parser.error(f"CLI binary does not exist: {binary}")
    if args.runs < 5:
        parser.error("--runs must be at least 5 for a useful P95 estimate")

    input_image = repo / "fixtures" / "parity" / "input.png"
    expected_path = repo / "fixtures" / "parity" / "expected_document.json"
    valid_profile = repo / "fixtures" / "profiles" / "valid_minimal.json"
    invalid_profile = repo / "fixtures" / "profiles" / "invalid_schema.json"
    score = Scorecard()
    output: dict[str, object] = {
        "commit": subprocess.run(
            ["git", "-C", str(repo), "rev-parse", "HEAD"], capture_output=True, text=True, check=False
        ).stdout.strip(),
        "binary": str(args.binary),
        "os": platform.platform(),
        "architecture": platform.machine(),
        "python": platform.python_version(),
        "build_features": [],
        "fixture_sha256": {},
    }
    import hashlib

    for path in (input_image, expected_path, valid_profile, invalid_profile):
        output["fixture_sha256"][path.name] = hashlib.sha256(path.read_bytes()).hexdigest()

    help_commands = [
        ("root", ["--help"]),
        ("model", ["model", "--help"]),
        ("model fetch", ["model", "fetch", "--help"]),
        ("model status", ["model", "status", "--help"]),
        ("model clear", ["model", "clear", "--help"]),
        ("model license", ["model", "license", "--help"]),
        ("profile", ["profile", "--help"]),
        ("profile validate", ["profile", "validate", "--help"]),
        ("workflow", ["workflow", "--help"]),
    ]
    help_results: list[tuple[str, list[str], bytes]] = []
    for label, command in help_commands:
        result = execute(binary, command)
        text = result.stdout.decode(errors="replace")
        ok = result.returncode == 0 and "Usage:" in text
        score.check("M1", "ocr" if label == "root" else label.split()[0], f"help: {label}", ok)
        score.check("M5", "ocr" if label == "root" else label.split()[0], f"help exits and is layered: {label}", ok)
        has_example = "Example:" in text or "Examples:" in text
        copyable_example = has_example and "clearocr " in text.split("Example", 1)[-1]
        score.check("M5", "ocr" if label == "root" else label.split()[0], f"help has copyable example: {label}", copyable_example)
        help_results.append((label, command, result.stdout))
    root_help = next((data.decode(errors="replace") for label, _command, data in help_results if label == "root"), "")
    output["build_features"] = ["neural"] if "--ort-lib" in root_help else ["lean/no-neural"]

    version = execute(binary, ["--version"])
    score.check("M1", "ocr", "version command", version.returncode == 0 and b"clearocr" in version.stdout)

    # OCR success, output schema, threshold behavior and canonical shared fixture parity.
    ocr_json = execute(binary, [str(input_image), "--json"])
    document = json_stdout(ocr_json)
    expected = json.loads(expected_path.read_text(encoding="utf-8"))
    normalized = document.copy() if isinstance(document, dict) else None
    if normalized is not None:
        normalized["document_id"] = expected.get("document_id")
    expected_normalized = dict(expected)
    expected_normalized["document_id"] = expected.get("document_id")
    score.check("M1", "ocr", "OCR JSON invocation", ocr_json.returncode == 0 and isinstance(document, dict))
    score.check(
        "M2", "ocr", "OCR contract matches canonical parity fixture", normalized == expected_normalized
    )
    score.check(
        "M5", "ocr", "JSON mode writes parseable JSON only to stdout", isinstance(document, dict) and not ocr_json.stderr
    )
    plain = execute(binary, [str(input_image)])
    score.check("M2", "ocr", "plain-text OCR invocation", plain.returncode == 0 and plain.stdout.endswith(b"\n"))

    explicit_engine = execute(
        binary, [str(input_image), "--engine", "classical-template-baseline", "--json"]
    )
    score.check(
        "M1", "routing", "explicit classical engine", explicit_engine.returncode == 0 and isinstance(json_stdout(explicit_engine), dict)
    )
    routed = execute(
        binary,
        [str(input_image), "--min-score", "1.0", "--router-fallback", "classical-template-baseline", "--json"],
    )
    routed_document = json_stdout(routed)
    routing_present = (
        isinstance(routed_document, dict)
        and bool(routed_document.get("pages"))
        and routed_document["pages"][0].get("routing") is not None
    )
    score.check("M1", "routing", "router fallback option executes", routed.returncode == 0 and routing_present)

    # Failure contracts.
    missing = execute(binary, [str(repo / "missing-cli-scorecard-image.png")])
    invalid_threshold = execute(binary, [str(input_image), "--min-score", "1.1"])
    unknown_engine = execute(binary, [str(input_image), "--engine", "not-an-engine"])
    score.check("M3", "ocr", "missing image exits 2 with CLI context", missing.returncode == 2 and b"clearocr:" in missing.stderr)
    score.check("M3", "ocr", "out-of-range threshold exits 2", invalid_threshold.returncode == 2 and b"--min-score" in invalid_threshold.stderr)
    score.check("M3", "routing", "unknown engine exits 2 with diagnostic", unknown_engine.returncode == 2 and b"not-an-engine" in unknown_engine.stderr)

    # Isolated model manager checks; the clear operation only sees this temp directory.
    with tempfile.TemporaryDirectory(prefix="clearocr-scorecard-") as temp:
        temp_dir = Path(temp)
        status = execute(binary, ["model", "status", "--dir", str(temp_dir / "missing")])
        license_result = execute(binary, ["model", "license"])
        score.check("M1", "model", "model status", status.returncode == 0 and b"unavailable" in status.stdout)
        score.check("M1", "model", "model license", license_result.returncode == 0 and b"SPDX:" in license_result.stdout)
        score.check("M2", "model", "license includes attribution", b"Apache-2.0" in license_result.stdout and b"Publisher:" in license_result.stdout)
        for name in ("det.onnx", "rec.onnx", "rec.yml"):
            (temp_dir / name).write_bytes(b"intentionally-invalid-scorecard-fixture")
        sentinel = temp_dir / "unmanaged.txt"
        sentinel.write_text("preserve", encoding="utf-8")
        corrupt = execute(binary, ["model", "status", "--dir", str(temp_dir)])
        cleared = execute(binary, ["model", "clear", "--dir", str(temp_dir)])
        cleared_again = execute(binary, ["model", "clear", "--dir", str(temp_dir)])
        score.check("M4", "model", "checksum mismatch is reported", corrupt.returncode == 0 and corrupt.stdout.count(b"checksum_mismatch") == 3)
        score.check("M4", "model", "clear only removes known assets", cleared.returncode == 0 and sentinel.exists())
        score.check("M4", "model", "clear is idempotent", cleared_again.returncode == 0 and b"No model files present" in cleared_again.stdout)

    # Profile and workflow command behavior.
    valid = execute(binary, ["profile", "validate", str(valid_profile), "--json"])
    valid_json = json_stdout(valid)
    invalid = execute(binary, ["profile", "validate", str(invalid_profile), "--json"])
    invalid_json = json_stdout(invalid)
    score.check("M1", "profile", "valid profile validation", valid.returncode == 0 and isinstance(valid_json, dict) and valid_json.get("valid") is True)
    score.check("M2", "profile", "profile report fields", isinstance(valid_json, dict) and {"name", "schema", "version", "steps", "limits"} <= valid_json.keys())
    score.check("M3", "profile", "invalid profile returns JSON and exit 2", invalid.returncode == 2 and isinstance(invalid_json, dict) and invalid_json.get("valid") is False)
    score.check("M1", "workflow", "workflow command is available", execute(binary, ["workflow", "--help"]).returncode == 0)
    no_inputs = execute(binary, ["workflow", "--profile", str(valid_profile), "--json"])
    score.check("M3", "workflow", "workflow without inputs exits 2", no_inputs.returncode == 2)
    workflow = execute(binary, ["workflow", "--profile", str(valid_profile), str(input_image), "--json"])
    workflow_json = json_stdout(workflow)
    score.check("M1", "workflow", "workflow valid profile executes", workflow.returncode == 0 and isinstance(workflow_json, dict))
    score.check("M2", "workflow", "workflow report contains file outcomes", isinstance(workflow_json, dict) and isinstance(workflow_json.get("files"), list) and len(workflow_json["files"]) == 1)
    missing_workflow_input = execute(
        binary,
        ["workflow", "--profile", str(valid_profile), str(repo / "missing-workflow-input.png"), "--json"],
    )
    score.check("M3", "workflow", "missing workflow input exits 2 with path context", missing_workflow_input.returncode == 2 and b"missing-workflow-input.png" in missing_workflow_input.stderr)

    with tempfile.TemporaryDirectory(prefix="clearocr-resource-scorecard-") as temp:
        temp_dir = Path(temp)
        oversized = temp_dir / "over-limit.png"
        oversized.write_bytes(b"x" * (12 * 1024 * 1024 + 1))
        over_limit = execute(binary, [str(oversized)])
        score.check("M4", "ocr", "oversized input is rejected before decode", over_limit.returncode == 2 and b"12 MiB" in over_limit.stderr)
        profile = json.loads(valid_profile.read_text(encoding="utf-8"))
        profile["limits"]["max_files"] = 1
        bounded_profile = temp_dir / "one-file-profile.json"
        bounded_profile.write_text(json.dumps(profile), encoding="utf-8")
        batch: list[Path] = []
        for index in range(2):
            path = temp_dir / f"bounded-{index}.png"
            shutil.copyfile(input_image, path)
            batch.append(path)
        over_batch = execute(binary, ["workflow", "--profile", str(bounded_profile), *map(str, batch), "--json"])
        score.check("M4", "workflow", "workflow enforces profile max_files", over_batch.returncode == 2 and b"max 1" in over_batch.stderr)

    # Determinism. Compare semantic data, not runtime measurements if the contract later adds them.
    repeated = execute(binary, [str(input_image), "--json"])
    score.check("M6", "ocr", "repeat OCR JSON is byte-identical", repeated.returncode == 0 and repeated.stdout == ocr_json.stdout)
    score.check("M6", "ocr", "CLI output matches WASM parity fixture", normalized == expected_normalized)
    repeated_workflow = execute(binary, ["workflow", "--profile", str(valid_profile), str(input_image), "--json"])
    score.check("M6", "workflow", "repeat workflow report is byte-identical", repeated_workflow.returncode == 0 and repeated_workflow.stdout == workflow.stdout)

    # Privacy: trace default local commands on Linux. A source guard covers the shared path on other OSes.
    main_source = (repo / "crates" / "clearocr-cli" / "src" / "main.rs").read_text(encoding="utf-8")
    ocr_source = main_source.split("fn run_ocr(", 1)[1].split("fn run_workflow(", 1)[0]
    workflow_source = main_source.split("fn run_workflow(", 1)[1].split("fn run_profile(", 1)[0]
    local_source = main_source.split("fn run_profile_validate(", 1)[1].split("fn manifest_file_state(", 1)[0]
    no_transport = all(token not in part for part in (ocr_source, workflow_source, local_source) for token in ("UreqFetcher", "fetch_models("))
    score.check("M7", "ocr", "OCR/profile/workflow source paths do not fetch models", no_transport)
    strace = shutil.which("strace")
    if strace and sys.platform.startswith("linux"):
        with tempfile.TemporaryDirectory(prefix="clearocr-nettrace-") as temp:
            network_commands = [
                ("ocr", [str(input_image), "--json"]),
                ("model", ["model", "status", "--dir", str(Path(temp) / "missing")]),
                ("model", ["model", "license"]),
                ("profile", ["profile", "validate", str(valid_profile), "--json"]),
                ("workflow", ["workflow", "--profile", str(valid_profile), str(input_image), "--json"]),
            ]
            for index, (feature, command) in enumerate(network_commands):
                trace_path = Path(temp) / f"network-{index}.trace"
                traced = subprocess.run(
                    [strace, "-f", "-e", "trace=network", "-o", str(trace_path), str(binary), *command],
                    capture_output=True,
                    timeout=10,
                    check=False,
                )
                trace = trace_path.read_text(encoding="utf-8", errors="replace") if trace_path.exists() else ""
                connected = any(call in trace for call in ("connect(", "sendto(", "sendmsg("))
                score.check("M7", feature, f"local command has no network connection: {command[0]}", traced.returncode == 0 and not connected)
            clear_dir = Path(temp) / "clear-target"
            clear_dir.mkdir()
            trace_path = Path(temp) / "network-clear.trace"
            traced = subprocess.run(
                [strace, "-f", "-e", "trace=network", "-o", str(trace_path), str(binary), "model", "clear", "--dir", str(clear_dir)],
                capture_output=True,
                timeout=10,
                check=False,
            )
            trace = trace_path.read_text(encoding="utf-8", errors="replace") if trace_path.exists() else ""
            connected = any(call in trace for call in ("connect(", "sendto(", "sendmsg("))
            score.check("M7", "model", "model clear has no network connection", traced.returncode == 0 and not connected)
    else:
        score.check("M7", "ocr", "network syscall trace available", False, "strace is required on Linux for this check")

    # Performance/footprint: fixed parity input, repeated process starts and bounded workflow.
    ocr_times: list[float] = []
    startup_times: list[float] = []
    for _ in range(args.runs):
        start = time.perf_counter()
        result = execute(binary, ["--help"])
        startup_times.append(time.perf_counter() - start)
        if result.returncode != 0:
            break
    for _ in range(args.runs):
        start = time.perf_counter()
        result = execute(binary, [str(input_image), "--json"])
        ocr_times.append(time.perf_counter() - start)
        if result.returncode != 0:
            break
    batch_paths: list[Path] = []
    with tempfile.TemporaryDirectory(prefix="clearocr-batch-scorecard-") as temp:
        for index in range(5):
            path = Path(temp) / f"input-{index}.png"
            shutil.copyfile(input_image, path)
            batch_paths.append(path)
        batch_times: list[float] = []
        for _ in range(max(5, args.runs // 3)):
            start = time.perf_counter()
            result = execute(binary, ["workflow", "--profile", str(valid_profile), *map(str, batch_paths), "--json"], timeout=30.0)
            batch_times.append(time.perf_counter() - start)
            if result.returncode != 0:
                break
    ocr_p95 = p95(ocr_times) if len(ocr_times) == args.runs else math.inf
    startup_p95 = p95(startup_times) if len(startup_times) == args.runs else math.inf
    batch_p95 = p95(batch_times) if len(batch_times) >= 5 else math.inf
    peak_rss_mib: float | None = None
    if sys.platform.startswith("linux"):
        try:
            import resource

            peak_rss_mib = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss / 1024
        except (ImportError, AttributeError):
            peak_rss_mib = None
    score.timings = {
        "runs": args.runs,
        "help_p95_seconds": round(startup_p95, 6) if math.isfinite(startup_p95) else None,
        "ocr_p50_seconds": round(statistics.median(ocr_times), 6) if ocr_times else None,
        "ocr_p95_seconds": round(ocr_p95, 6) if math.isfinite(ocr_p95) else None,
        "five_file_workflow_p95_seconds": round(batch_p95, 6) if math.isfinite(batch_p95) else None,
        "peak_child_rss_mib_linux": round(peak_rss_mib, 2) if peak_rss_mib is not None else None,
        "binary_size_mib": round(binary.stat().st_size / (1024 * 1024), 2),
        "budgets": {"help_p95_seconds": 0.25, "ocr_p95_seconds": 1.0, "five_file_workflow_p95_seconds": 5.0, "peak_rss_mib": 256.0, "binary_size_mib": 256.0},
    }
    score.check("M8", "ocr", "help startup P95 budget", startup_p95 <= 0.25)
    score.check("M8", "ocr", "fixed-image OCR P95 budget", ocr_p95 <= 1.0)
    score.check("M8", "workflow", "five-file workflow P95 budget", batch_p95 <= 5.0)
    score.check("M8", "workflow", "peak RSS budget measured and met on Linux", peak_rss_mib is not None and peak_rss_mib <= 256.0)
    score.check("M8", "ocr", "CLI binary artifact size budget", binary.stat().st_size <= 256 * 1024 * 1024)

    # Platform evidence must be tied to this source tree and include the required CI matrix.
    version_ok = version.returncode == 0
    supported_host = sys.platform.startswith("linux") or sys.platform == "win32"
    score.check("M9", "ocr", "current supported native host runs CLI", version_ok and supported_host)
    score.check("M9", "ocr", "CLI binary is an executable regular file", binary.is_file() and (os.name == "nt" or os.access(binary, os.X_OK)))
    evidence_path = args.platform_evidence if args.platform_evidence.is_absolute() else repo / args.platform_evidence
    evidence: dict[str, object] = {}
    try:
        evidence = json.loads(evidence_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        pass
    evidence_commit = str(evidence.get("tested_commit", ""))
    relevant_paths = ["crates/clearocr-cli/", ".github/workflows/ci.yml", "scripts/package-deb.py", "Cargo.toml", "Cargo.lock"]
    changed = subprocess.run(
        ["git", "-C", str(repo), "diff", "--quiet", f"{evidence_commit}..HEAD", "--", *relevant_paths],
        capture_output=True,
        check=False,
    ).returncode == 0 if evidence_commit else False
    matrix = evidence.get("ci", {}) if isinstance(evidence, dict) else {}
    matrix_ok = isinstance(matrix, dict) and all(matrix.get(os_name) == "success" for os_name in ("ubuntu-latest", "windows-latest"))
    score.check("M9", "ocr", "Linux and Windows CI passed for unchanged CLI source", bool(evidence_commit and changed and matrix_ok), f"evidence={evidence_path}")
    package = subprocess.run(["dpkg-deb", "--version"], capture_output=True, check=False) if shutil.which("dpkg-deb") else None
    package_ok = False
    package_detail = "dpkg-deb unavailable"
    if package is not None and package.returncode == 0:
        with tempfile.TemporaryDirectory(prefix="clearocr-package-scorecard-") as temp:
            temp_root = Path(temp) / "repo"
            (temp_root / "scripts").mkdir(parents=True)
            shutil.copyfile(repo / "scripts" / "package-deb.py", temp_root / "scripts" / "package-deb.py")
            for filename in ("LICENSE", "README.md"):
                shutil.copyfile(repo / filename, temp_root / filename)
            output_dir = temp_root / "out"
            build = subprocess.run(
                [sys.executable, str(temp_root / "scripts" / "package-deb.py"), "--version", "0.0.0-scorecard", "--binary", str(binary), "--output-dir", str(output_dir)],
                cwd=temp_root,
                capture_output=True,
                timeout=60,
                check=False,
            )
            debs = list(output_dir.glob("*.deb")) if output_dir.exists() else []
            if build.returncode == 0 and len(debs) == 1:
                extract = Path(temp) / "extract"
                unpack = subprocess.run(["dpkg-deb", "--extract", str(debs[0]), str(extract)], capture_output=True, check=False)
                packaged = extract / "usr" / "bin" / "clearocr"
                smoke = subprocess.run([str(packaged), "--version"], capture_output=True, check=False) if packaged.is_file() else None
                package_ok = unpack.returncode == 0 and smoke is not None and smoke.returncode == 0
                package_detail = "built, extracted, and --version passed" if package_ok else "package extraction or executable smoke failed"
            else:
                package_detail = build.stderr.decode(errors="replace")[-500:]
    score.check("M9", "model", "Debian package builds and installed binary starts", package_ok, package_detail)

    # Documentation is checked against the command tree and examples surfaced by help.
    readme_path = args.readme or (repo / "crates" / "clearocr-cli" / "README.md")
    readme = readme_path.read_text(encoding="utf-8").lower()
    for feature in FEATURES:
        feature_present = feature in readme or (feature == "routing" and "engine" in readme)
        score.check("M10", feature, f"CLI README covers {feature}", feature_present)
    documented_options = (
        "--min-score",
        "--json",
        "--engine",
        "--router-fallback",
        "--model-dir",
        "--ort-lib",
        "--dir",
        "--retries",
        "--timeout-secs",
        "--max-bytes",
        "--profile",
        "--help",
        "--version",
    )
    for option in documented_options:
        score.check("M10", "ocr", f"CLI README documents {option}", option in readme)
    for label, _command, help_bytes in help_results:
        feature = "ocr" if label == "root" else label.split()[0]
        text = help_bytes.decode(errors="replace")
        has_example = "Example:" in text or "Examples:" in text
        copyable = has_example and "clearocr " in text.split("Example", 1)[-1]
        score.check("M10", feature, f"help example documented for {label}", copyable)

    result = score.score()
    output.update(result)
    print(f"ClearOCR CLI scorecard: minimum {result['minimum_score']:.1f}/10 (target 8.0)")
    for metric, value in result["metrics"].items():
        print(f"{metric} {value['score']:.1f}/10 — {value['name']} ({value['passed']}/{value['total']})")
    print("Feature groups:")
    for feature, value in result["features"].items():
        print(f"  {feature}: {value['score']:.1f}/10 ({value['passed']}/{value['total']})")
    if args.report:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(json.dumps(output, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"report: {args.report}")
    for check in result["checks"]:
        if not check["passed"]:
            print(f"FAIL {check['metric']} {check['feature']}: {check['name']} {check['detail']}")
    return 0 if result["all_at_target"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
