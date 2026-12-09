#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI documents: install guide, wheel notes and Python notes."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
DOCS = ("python-install.md", "python-wheels.md", "python-notes.md")
URL_KEYS = {
    "Install": "python-install.md",
    "Wheels": "python-wheels.md",
    "Python notes": "python-notes.md",
}
BASE = "https://github.com/ricemath/ricemath-verify/blob/main/"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def text_of(name: str) -> str:
    """Return the text of one document in docs/."""
    return (ROOT / "docs" / name).read_text()


def test_documents_exist_and_start_with_heading() -> None:
    """Given docs/, when the three files are read, then each starts with a heading."""
    for name in DOCS:
        if not text_of(name).startswith("# "):
            pytest.fail(f"{name} does not start with '# '")


def test_relative_links_exist() -> None:
    """Given the three documents, when their links are read, then relative ones exist."""
    for name in DOCS:
        for target in re.findall(r"\]\(([^)\s]*)\)", text_of(name)):
            if target.startswith(("https://", "#")):
                continue
            if not (ROOT / "docs" / target.split("#")[0]).exists():
                pytest.fail(f"{name}: link target is missing: {target}")


def test_pyproject_urls() -> None:
    """Given pyproject.toml, when parsed, then the URL keys are absolute main-branch URLs."""
    urls = tomllib.loads((ROOT / "python/pyproject.toml").read_text())["project"]["urls"]
    for key, document in URL_KEYS.items():
        if urls.get(key) != BASE + "docs/" + document:
            pytest.fail(f"project.urls {key} is {urls.get(key)!r}")
    if (ROOT / "CHANGELOG.md").exists() and urls.get("Changelog") != BASE + "CHANGELOG.md":
        pytest.fail("project.urls has no Changelog")


def test_readme_links_documents() -> None:
    """Given python/README.md, when read, then it links the three documents."""
    readme = (ROOT / "python/README.md").read_text()
    for document in URL_KEYS.values():
        if BASE + "docs/" + document not in readme:
            pytest.fail(f"README.md does not link {document}")


def test_forbidden_strings_absent() -> None:
    """Given the three documents, when searched, then no forbidden string occurs."""
    for name in DOCS:
        text = text_of(name)
        for word in FORBIDDEN:
            if word in text:
                pytest.fail(f"{name} contains {word!r}")


def test_python_blocks_run(tmp_path: Path) -> None:
    """Given the install guide and the notes, when their Python blocks run, then none fails."""
    count = 0
    for name in ("python-install.md", "python-notes.md"):
        for block in re.findall(r"```python\n(.*?)```", text_of(name), re.DOTALL):
            if block.startswith("# not run"):
                continue
            count += 1
            script = tmp_path / f"block_{count}.py"
            script.write_text(block)
            runpy.run_path(str(script), run_name="doc_block")
    if count == 0:
        pytest.fail("no Python block found")
