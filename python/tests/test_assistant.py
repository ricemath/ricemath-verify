#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the package, the assistant file is in it and equals docs/assistant/functions.json."""

import json
from importlib import resources
from pathlib import Path

import pyrmathverify as verify
import pytest

ROOT = Path(__file__).resolve().parents[2]


def packaged() -> bytes:
    """Return the bytes of assistant.json from the package, opened as a resource."""
    return resources.files("pyrmathverify").joinpath("assistant.json").read_bytes()


def test_package_has_assistant_json_equal_to_the_docs() -> None:
    """Given the package, when the file opens, then it equals docs/assistant/functions.json."""
    if packaged() != (ROOT / "docs/assistant/functions.json").read_bytes():
        pytest.fail("assistant.json differs from docs/assistant/functions.json")


def test_every_entry_names_a_function_of_the_package() -> None:
    """Given the file, when each entry is read, then the package has that function."""
    data = json.loads(packaged())
    names = [e["function"] for e in data["functions"]]
    if data["library"] != "pyrmathverify" or not names:
        pytest.fail("the library name or the entries are wrong")
    missing = [n for n in names if not callable(getattr(verify, n, None))]
    if missing:
        pytest.fail(f"the package lacks {missing}")
