"""Check the action pins of every workflow file (standard library only, offline).

Two rules: the commit that pypa/gh-action-pypi-publish was once pinned to does not exist in that
repository, so no workflow may pin it; and every `uses: owner/repo@<sha>` line must carry a sha of
exactly 40 lowercase hex characters. Run with --self-test to check that each rule rejects a bad
text and accepts a correct one. The gate makes no network call.
"""

import pathlib
import re
import sys

WORKFLOWS = pathlib.Path(".github/workflows")
BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES_SHA = re.compile(
    r"^\s*(?:-\s+)?uses:\s+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[-A-Za-z0-9_./]+)?"
    r"@(\S+)"
)
FULL_SHA = re.compile(r"[0-9a-f]{40}")


def problems(name: str, text: str) -> list[str]:
    """Return one message per bad pin line in the workflow text, naming the file and line."""
    found = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            found.append(f"{name}:{number}: pins the nonexistent commit {BAD_PYPI_PIN}")
        match = USES_SHA.match(line)
        if match and not FULL_SHA.fullmatch(match.group(1)):
            found.append(
                f"{name}:{number}: uses: sha must be 40 lowercase hex characters: {line.strip()}"
            )
    return found


def self_test() -> None:
    """Check that the bad pin and the short sha are rejected and a correct file passes."""
    bad_pin = "    steps:\n      - uses: " + BAD_PYPI_PIN + " # v1.14.3\n"
    short_sha = "      - uses: actions/checkout@3d3c42e # v7.0.1\n"
    good = (
        "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n"
        "      - uses: pypa/gh-action-pypi-publish"
        "@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    )
    cases = (
        ("bad pin", bad_pin, True),
        ("short sha", short_sha, True),
        ("correct file", good, False),
    )
    for label, text, expect_fail in cases:
        failed = bool(problems("self-test", text))
        if failed != expect_fail:
            sys.exit(f"check_action_pins self-test: case '{label}' gave the wrong result")
    print("check_action_pins self-test: ok")


def main() -> None:
    """Check every workflow file under .github/workflows, or run the self-test."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    found: list[str] = []
    for path in sorted(WORKFLOWS.glob("*.yml")):
        found.extend(problems(str(path), path.read_text(encoding="utf-8")))
    if found:
        sys.exit("check_action_pins: " + "\n".join(found))
    print("check_action_pins: ok")


if __name__ == "__main__":
    main()
