"""Check the final names and fields of the Go module and the Ada package.

Standard library only, no network. Usage: check_package_fields.py
A folder that is not in this copy of the repository is reported and passes.
"""

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ADA_AUTHORS = ["Kevin J. Rice"]
ADA_MAINTAINERS = ["Kevin J. Rice <info@ricemath.com>"]
GO_MODULE = "module ricemath.com/verify"


def check(root: Path) -> list[str]:
    """Return the problems of the Ada manifest and the Go module file."""
    problems = []
    if (root / "ada").is_dir():
        manifest = root / "ada/alire.toml"
        if not manifest.is_file():
            problems.append("ada/alire.toml: missing")
        else:
            data = tomllib.loads(manifest.read_text(encoding="utf-8"))
            if data.get("authors") != ADA_AUTHORS:
                problems.append(f"ada/alire.toml: authors is {data.get('authors')!r}")
            if data.get("maintainers") != ADA_MAINTAINERS:
                problems.append(f"ada/alire.toml: maintainers is {data.get('maintainers')!r}")
    else:
        print("package fields: ada/ is not in this copy; Ada part skipped")
    if (root / "go").is_dir():
        go_mod = root / "go/go.mod"
        if not go_mod.is_file():
            problems.append("go/go.mod: missing")
        elif go_mod.read_text(encoding="utf-8").splitlines()[:1] != [GO_MODULE]:
            problems.append(f"go/go.mod: first line is not `{GO_MODULE}`")
    else:
        print("package fields: go/ is not in this copy; Go part skipped")
    return problems


def main() -> int:
    """Print each problem and return 1 when there is one."""
    problems = check(ROOT)
    for problem in problems:
        print(f"package fields: {problem}", file=sys.stderr)
    if not problems:
        print("package fields: ok")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
