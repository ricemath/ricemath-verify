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


def test_example_runs_and_output_matches(
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    """Given the README, when its first Python block runs, then it prints the output block."""
    code = README.split("```python\n", 1)[1].split("```", 1)[0]
    expected = README.split("```python\n", 1)[1].split("```text\n", 1)[1].split("```", 1)[0]
    script = tmp_path / "readme_example.py"
    script.write_text(code)
    runpy.run_path(str(script), run_name="readme_example")
    equal(capsys.readouterr().out, expected)


def test_pyproject_readme() -> None:
    """Given pyproject.toml, when read, then it names README.md as the readme."""
    text = (ROOT / "python/pyproject.toml").read_text()
    if 'readme = "README.md"' not in text.splitlines():
        pytest.fail("pyproject.toml has no readme = README.md line")


def test_links_are_absolute() -> None:
    """Given the README, when its links are read, then each one starts with https://."""
    targets = re.findall(r"\]\(([^)\s]*)\)", README)
    if not targets:
        pytest.fail("no links found")
    for target in targets:
        if not target.startswith("https://"):
            pytest.fail(f"link is not absolute: {target}")


@pytest.mark.parametrize("text", ["factory-progress", "dev-0", "owner", "path/to/"])
def test_forbidden_text(text: str) -> None:
    """Given the README, when searched, then work-text strings do not occur."""
    if text in README:
        pytest.fail(f"README has forbidden text: {text}")
