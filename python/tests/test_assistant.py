# Copyright (c) 2026 Kevin J. Rice
"""Given the package, the assistant file is in it and equals docs/assistant/functions.json."""

import json
from importlib import resources
from pathlib import Path

import pyrmathverify as verify

ROOT = Path(__file__).resolve().parents[2]


def test_package_has_assistant_json_equal_to_the_docs() -> None:
    """Given the package, when the file opens, then it equals docs/assistant/functions.json."""
    packaged = resources.files("pyrmathverify").joinpath("assistant.json").read_bytes()
    assert packaged == (ROOT / "docs/assistant/functions.json").read_bytes()


def test_every_entry_names_a_function_of_the_package() -> None:
    """Given the file, when each entry is read, then the package has that function."""
    data = json.loads(
        resources.files("pyrmathverify").joinpath("assistant.json").read_text("utf-8")
    )
    assert data["library"] == "pyrmathverify"
    assert data["functions"]
    assert all(callable(getattr(verify, e["function"], None)) for e in data["functions"])
