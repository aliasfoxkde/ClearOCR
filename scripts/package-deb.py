#!/usr/bin/env python3
"""Package the ClearOCR CLI as a Debian .deb (APP-017, Linux x64).

Builds a minimal, policy-conformant .deb containing the `clearocr` CLI binary,
a man page, and a shell completion-free `/usr/bin` install. The desktop GUI
.deb is intentionally NOT produced here: it depends on the Tauri host passing
its clean-VM validation gates (APP-016), which are still open.

The .deb is assembled with `dpkg-deb --build` (present on Debian/Ubuntu and in
the release CI runner). Control metadata follows Debian policy; the binary is
installed to `/usr/bin/clearocr` and the man page to `/usr/share/man/man1`.

Usage:
  python3 scripts/package-deb.py --version 0.3.0 --binary target/release/clearocr
  python3 scripts/package-deb.py --version 0.3.0+abc1234 --binary ... --output-dir dist

The package name is `clearocr`; the architecture is taken from the binary
(`dpkg --print-architecture` on the build host, defaulting to amd64).
"""

from __future__ import annotations

import argparse
import os
import shutil
import stat
import subprocess
import sys
import tarfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parent

# Debian control fields. Maintainer is a project placeholder; replace with a
# real contact before publishing to a distribution.
PACKAGE = "clearocr"
SUMMARY = "Local deterministic OCR for clean printed Latin text"
DESC = (
    "ClearOCR is a local-first, deterministic-first OCR tool. The CLI runs the\n"
    " classical template engine over clean printed Latin images and optionally\n"
    " routes to the PP-OCRv6 neural engine when explicitly acquired model assets\n"
    " are present. No network access, no telemetry, local-only by default."
)
HOMEPAGE = "https://github.com/aliasfoxkde/ClearOCR"
LICENSE = "MIT"


def detect_arch() -> str:
    """Return the Debian architecture of the build host."""
    try:
        out = subprocess.run(
            ["dpkg", "--print-architecture"],
            capture_output=True,
            text=True,
            check=True,
        )
        return out.stdout.strip()
    except (FileNotFoundError, subprocess.CalledProcessError):
        # Fall back to uname mapping for non-Debian build hosts.
        import platform

        machine = platform.machine()
        return {"x86_64": "amd64", "aarch64": "arm64"}.get(machine, machine)


def debian_version(version: str) -> str:
    """Normalise a version string for the Debian `Version` field.

    Debian versions allow alphanumerics, `.`, `+`, `~`. A `v` prefix and any
    `+<sha>` suffix are preserved; the epoch is omitted (defaults to none).
    """
    v = version.strip()
    if v.startswith("v"):
        v = v[1:]
    # Replace characters Debian disallows in the upstream version with `~`.
    for ch in ("-", ":"):
        v = v.replace(ch, "~")
    return v


def build_man_page(version: str) -> str:
    """Render a minimal groff man page for the clearocr CLI."""
    return f""".TH CLEAROCR 1 "{version}" "ClearOCR {version}" "User Commands"
.SH NAME
clearocr \\- local deterministic OCR for clean printed Latin text
.SH SYNOPSIS
.B clearocr
[OPTIONS] [INPUT]
.br
.B clearocr
model \\e| help
.SH DESCRIPTION
ClearOCR runs the classical template engine over clean printed Latin images.
With explicitly acquired, checksum-verified PP-OCRv6 model assets it can route
recognition to the optional neural engine. The tool is local-only: no network
access, no telemetry, no automatic model downloads.
.SH OPTIONS
.TP
.BR \\-\\-json
Emit complete structured output as JSON.
.TP
.BR \\-\\-engine \\ <ID>
Engine id to dispatch recognition to (default: classical-template-baseline).
.TP
.BR \\-\\-min-score \\ <N>
Minimum template similarity in [0, 1]; not a calibrated probability.
.TP
.BR \\-\\-models \\ <DIR>
Directory containing neural model assets (used with \\-\\-engine).
.SH COMMANDS
.TP
.B model
Manage optional neural model artifacts (explicit, checksum-verified).
.TP
.B help
Print this message or the help of the given subcommand(s).
.SH LICENSE
MIT. See the repository LICENSE file.
.SH HOMEPAGE
""" + HOMEPAGE + "\n"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--version", required=True, help="Package version (e.g. 0.3.0 or 0.3.0+abc1234).")
    ap.add_argument("--binary", required=True, help="Path to the built clearocr CLI binary.")
    ap.add_argument("--output-dir", type=Path, default=REPO_ROOT / "dist", help="Where to write the .deb.")
    ap.add_argument("--arch", default=None, help="Debian architecture (default: build host).")
    args = ap.parse_args()

    binary = Path(args.binary)
    if not binary.exists():
        print(f"error: binary not found: {binary}", file=sys.stderr)
        return 1
    if not os.access(binary, os.X_OK):
        print(f"error: binary is not executable: {binary}", file=sys.stderr)
        return 1

    arch = args.arch or detect_arch()
    deb_version = debian_version(args.version)
    arch_dir = REPO_ROOT / "dist" / "deb-root"

    # Clean and lay out the package root.
    if arch_dir.exists():
        shutil.rmtree(arch_dir)
    bindir = arch_dir / "usr" / "bin"
    mandir = arch_dir / "usr" / "share" / "man" / "man1"
    docdir = arch_dir / "usr" / "share" / "doc" / PACKAGE
    bindir.mkdir(parents=True, exist_ok=True)
    mandir.mkdir(parents=True, exist_ok=True)
    docdir.mkdir(parents=True, exist_ok=True)

    # Install binary (mode 0755) and man page (mode 0644).
    shutil.copy2(binary, bindir / "clearocr")
    os.chmod(bindir / "clearocr", 0o755)
    (mandir / "clearocr.1").write_text(build_man_page(args.version))
    os.chmod(mandir / "clearocr.1", 0o644)

    # Install license + readme into the doc dir.
    license_src = REPO_ROOT / "LICENSE"
    if license_src.exists():
        shutil.copy2(license_src, docdir / "LICENSE")
    readme_src = REPO_ROOT / "README.md"
    if readme_src.exists():
        shutil.copy2(readme_src, docdir / "README.md")

    # Compute installed size (KB) for the control file.
    total_bytes = sum(f.stat().st_size for f in arch_dir.rglob("*") if f.is_file())
    installed_size_kb = max(1, total_bytes // 1024)

    # DEBIAN/control
    control_dir = arch_dir / "DEBIAN"
    control_dir.mkdir(parents=True, exist_ok=True)
    control = f"""Package: {PACKAGE}
Version: {deb_version}
Architecture: {arch}
Maintainer: ClearOCR contributors <noreply@clearocr.invalid>
Description: {SUMMARY}
 {DESC}
Homepage: {HOMEPAGE}
License: {LICENSE}
Installed-Size: {installed_size_kb}
Section: utils
Priority: optional
"""
    (control_dir / "control").write_text(control)
    os.chmod(control_dir / "control", 0o644)
    # dpkg-deb requires the control directory to be 0755..0775; the process
    # umask can otherwise leave it group-writable (e.g. 2775).
    os.chmod(control_dir, 0o755)

    # Build the .deb.
    args.output_dir.mkdir(parents=True, exist_ok=True)
    deb_name = f"{PACKAGE}_{deb_version}_{arch}.deb"
    deb_path = args.output_dir / deb_name
    if deb_path.exists():
        deb_path.unlink()

    result = subprocess.run(
        ["dpkg-deb", "--build", "--root-owner-group", str(arch_dir), str(deb_path)],
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        print(f"error: dpkg-deb failed:\n{result.stderr}", file=sys.stderr)
        return 1

    # Verify the package is readable and report its contents.
    info = subprocess.run(
        ["dpkg-deb", "--info", str(deb_path)],
        capture_output=True,
        text=True,
    )
    print(f"built {deb_path}")
    print(info.stdout)

    # Remove the staging directory so it is not picked up by release packaging.
    shutil.rmtree(arch_dir, ignore_errors=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())