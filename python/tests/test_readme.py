#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check python/README.md, the PyPI page of the package."""

import re
import runpy
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text()


def equal(got: object, expected: object) -> None:
    """Fail with both values."""
    if got != expected:
        pytest.fail(f"{got!r} != {expected!r}")


FENCE = "`" * 3
CODE = FENCE + r"python\n(.*?)" + FENCE
OUTPUT = r"(?:\s*\nOutput:\s*\n\s*" + FENCE + r"text\n(.*?)" + FENCE + ")?"
BLOCK = re.compile(CODE + OUTPUT, re.DOTALL)
MIN_EXAMPLES = 25
EXAMPLES = [(m.group(1), m.group(2)) for m in BLOCK.finditer(README)]
SECTIONS = [
    "## Install",
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Number types",
    "## Accuracy",
    "## Release notes",
    "## Help",
]


def test_section_order() -> None:
    """Given the README, when its sections are listed, then they are in the planned order."""
    found = [line for line in README.splitlines() if line in SECTIONS]
    equal(found, SECTIONS)


def test_examples_exist() -> None:
    """Given the README, when its blocks are read, then there are many examples with output."""
    if sum(1 for _, out in EXAMPLES if out is not None) < MIN_EXAMPLES:
        pytest.fail("too few examples with an output block")


@pytest.mark.parametrize("index", range(len(EXAMPLES)))
def test_example_runs_and_output_matches(
    index: int,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Given a page example, when it runs, then its output is the output block after it."""
    code, expected = EXAMPLES[index]
    script = tmp_path / "readme_example.py"
    script.write_text(code)
    monkeypatch.chdir(tmp_path)
    runpy.run_path(str(script), run_name="readme_example")
    out = capsys.readouterr().out
    if expected is not None:
        equal(out, expected)


def test_pyproject_readme() -> None:
    """Given pyproject.toml, when read, then it names README.md as the readme."""
    text = (ROOT / "python/pyproject.toml").read_text()
    if 'readme = "README.md"' not in text.splitlines():
        pytest.fail("pyproject.toml has no readme = README.md line")


def test_links_are_absolute() -> None:
    """Given the README, when its links are read, then each one is absolute or in-page."""
    targets = re.findall(r"\]\(([^)\s]*)\)", README)
    if not targets:
        pytest.fail("no links found")
    for target in targets:
        if not target.startswith(("https://", "#")):
            pytest.fail(f"link is not absolute: {target}")


@pytest.mark.parametrize("text", ["factory-progress", "dev-0", "owner", "path/to/"])
def test_forbidden_text(text: str) -> None:
    """Given the README, when searched, then work-text strings do not occur."""
    if text in README:
        pytest.fail(f"README has forbidden text: {text}")
