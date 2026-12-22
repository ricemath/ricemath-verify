"""Gate check: the four Fourier transform crates are for test runs only.

No package that is published may name rustfft, oxifft, scirs2-fft or apollo-fft: the root
Cargo.toml, Cargo.lock and the manifests of the language packages must not contain them. The
folders docs/sources/ and tools/ must stay out of every package (the include lists and the
package files of the language packages must not name them). The check does not build a target.

    python3 -I tools/check_fft_targets.py [--self-test]
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
NAMES = ("rustfft", "oxifft", "scirs2-fft", "scirs2_fft", "apollo-fft", "apollo_fft")
MANIFESTS = (
    "Cargo.toml",
    "Cargo.lock",
    "python/pyo3/Cargo.toml",
    "python/pyo3/Cargo.lock",
    "python/pyproject.toml",
    "wasm/Cargo.toml",
    "capi/Cargo.toml",
    "java/pom.xml",
    "go/go.mod",
    "r/DESCRIPTION",
    "perl/Makefile.PL",
)
PACKAGE_FOLDERS = ("docs/sources", "tools")


def named(text: str) -> list[str]:
    """Return the crate names that a manifest text contains."""
    return [
        n for n in NAMES if re.search(rf"(?<![A-Za-z0-9_-]){re.escape(n)}(?![A-Za-z0-9_])", text)
    ]


def include_faults(text: str) -> list[str]:
    """Return the include or package lines of a Cargo.toml that allow docs/sources or tools."""
    faults = []
    for line in text.splitlines():
        stripped = line.strip().strip(",").strip('"')
        faults.extend(
            line.strip()
            for folder in PACKAGE_FOLDERS
            if stripped.startswith((folder, f"/{folder}")) and "=" not in stripped
        )
    return faults


def faults_of(root: pathlib.Path) -> list[str]:
    """Return the faults found under a repository root."""
    faults = []
    for rel in MANIFESTS:
        path = root / rel
        if not path.is_file():
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        faults += [f"{rel}: names {n}" for n in named(text)]
        if rel.endswith("Cargo.toml"):
            faults += [f"{rel}: includes {line}" for line in include_faults(text)]
    return faults


def self_test() -> int:
    """Check that the check finds a named crate and an include of a forbidden folder."""
    assert named('rustfft = "6"') == ["rustfft"]
    assert named('name = "ricemath-fft"') == []
    assert include_faults('include = [\n  "tools/",\n  "src/",\n]') == ['"tools/",']
    assert include_faults('include = ["src/"]') == []
    print("check_fft_targets: self-test ok")
    return 0


def main() -> int:
    """Run the check on this repository."""
    if "--self-test" in sys.argv:
        return self_test()
    faults = faults_of(ROOT)
    for f in faults:
        print(f"check_fft_targets: {f}", file=sys.stderr)
    if faults:
        return 1
    print("check_fft_targets: no manifest names a test-run-only crate")
    return 0


if __name__ == "__main__":
    sys.exit(main())
