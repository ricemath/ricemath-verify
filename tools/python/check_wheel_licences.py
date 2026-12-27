#!/usr/bin/env python3
"""Check that each wheel carries the repository's licence files."""

import sys
import zipfile
from pathlib import Path

REQUIRED = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized_bytes(content: bytes) -> bytes:
    """Normalize line endings in archive bytes."""
    return content.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def normalized(path: Path) -> bytes:
    """Read file with normalized line endings."""
    return normalized_bytes(path.read_bytes())


def check(folder: Path) -> list[str]:
    """Return wheel licence errors for all archives in folder."""
    errors: list[str] = []
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        return [f"{folder}: no wheel files found"]
    expected = {name: normalized(Path(name)) for name in REQUIRED}
    for wheel in wheels:
        try:
            with zipfile.ZipFile(wheel) as archive:
                names = archive.namelist()
                license_dirs = {
                    name.rsplit("/", 1)[0]
                    for name in names
                    if name.endswith(".dist-info/licenses/")
                }
                if not license_dirs:
                    license_dirs = {
                        name.rsplit("/", 1)[0]
                        for name in names
                        if ".dist-info/licenses/" in name
                    }
                if not license_dirs:
                    errors.append(f"{wheel}: missing *.dist-info/licenses/ directory")
                    continue
                for directory in license_dirs:
                    for filename, content in expected.items():
                        member = f"{directory}/{filename}"
                        if member not in names:
                            errors.append(f"{wheel}: missing {member}")
                        elif normalized_bytes(archive.read(member)) != content:
                            errors.append(f"{wheel}: {member} differs from repository {filename}")
        except (OSError, zipfile.BadZipFile) as error:
            errors.append(f"{wheel}: cannot read wheel: {error}")
    return errors


def main() -> int:
    """Check command-line folder and report errors."""
    if len(sys.argv) != 2:
        print(f"usage: {Path(sys.argv[0]).name} FOLDER", file=sys.stderr)
        return 2
    errors = check(Path(sys.argv[1]))
    for error in errors:
        print(f"wheel licences: {error}", file=sys.stderr)
    if errors:
        return 1
    print(f"wheel licences: checked wheels in {sys.argv[1]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
