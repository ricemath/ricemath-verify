#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the documented Python example and the complete public API table."""

import re
import subprocess
import sys
from pathlib import Path

import ricemath_verify as verify

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Extract the nonempty text block after the example's expected-output marker."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1
    rest = document.split(marker, 1)[1]
    block = rest.split("```text\n", 1)[1].split("```", 1)[0]
    assert block.strip()
    return block


def test_example_output() -> None:
    """Given the example, when run, then its output equals both documents' expected blocks."""
    example = ROOT / "python/examples/example.py"
    result = subprocess.run(  # noqa-free: a fixed repository example, never shell input.
        [sys.executable, str(example)],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    expected = output_block((ROOT / "docs/python.md").read_text(), "python/examples/example.py")
    assert result.stdout == expected
    assert not result.stderr
    assert expected == output_block(
        (ROOT / "docs/c-api.md").read_text(), "capi/examples/example.c"
    )


def test_documented_public_api() -> None:
    """Given the Python guide, when read, then its sections and API table cover every export."""
    document = (ROOT / "docs/python.md").read_text()
    for heading in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {heading}\n" in document
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    public = {
        name
        for line in api.splitlines()
        if line.startswith("| `")
        for name in re.findall(r"`([A-Za-z_][A-Za-z_0-9]*)`", line.split("|", 2)[1])
    }
    assert public == set(verify.__all__)
