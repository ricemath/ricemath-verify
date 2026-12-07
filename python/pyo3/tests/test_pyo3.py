#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the built pyo3 module, it imports and its error classes equal the ctypes classes."""

import re
import tomllib
from pathlib import Path

from pyrmverify import _errors, _native_pyo3

PACKAGE = Path(__file__).resolve().parents[1]
ROOT = PACKAGE.parents[1]
FIELDS = ("status", "kind", "kind_name", "name", "reason", "position")


def test_package_is_outside_the_workspace() -> None:
    """Given the manifests, the root excludes python/pyo3 and the package has the pinned pyo3."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert "python/pyo3" in root["workspace"]["exclude"]
    assert "python/pyo3" not in root["workspace"]["members"]
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    assert manifest["dependencies"]["ricemath-verify"]["path"] == "../.."
    pyo3 = manifest["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("=")
    assert set(pyo3["features"]) == {"abi3-py311", "extension-module"}
    assert manifest["lints"] == {
        "rust": root["workspace"]["lints"]["rust"],
        "clippy": root["workspace"]["lints"]["clippy"],
    }


def test_compiled_module_imports() -> None:
    """Given the module built in development mode, the import gives the full module name."""
    assert _native_pyo3.__name__ == "pyrmverify._native_pyo3"
    assert Path(_native_pyo3.__file__).suffix == ".so"


def test_error_classes_match_the_ctypes_layer() -> None:
    """Given both layers, each class has the same name, bases and status number."""
    native = _native_pyo3.ERRORS
    assert len(native) == len(_errors.ERRORS)
    assert _native_pyo3.VerifyError.__bases__ == _errors.VerifyError.__bases__
    for status, (mine, theirs) in enumerate(zip(native, _errors.ERRORS, strict=True), start=1):
        assert mine.__name__ == theirs.__name__
        assert getattr(_native_pyo3, mine.__name__) is mine
        assert mine.__bases__[0] is _native_pyo3.VerifyError
        assert mine.__bases__[1:] == theirs.__bases__[1:]
        assert mine.__doc__ == theirs.__doc__
        assert native.index(mine) + 1 == status == _errors.ERRORS.index(theirs) + 1


def test_error_field_names_match_the_ctypes_layer() -> None:
    """Given the ctypes __init__, it sets the same instance fields that the Rust map sets."""
    source = Path(_errors.__file__).read_text(encoding="utf-8")
    for field in FIELDS:
        assert re.search(rf"self\.{field}\b|\b{field}\b", source), field
    rust = (PACKAGE / "src" / "errors.rs").read_text(encoding="utf-8")
    for field in (*FIELDS, "index"):
        assert f'setattr("{field}"' in rust, field
        assert field in source, field


def test_no_unsafe_and_no_numpy_crate() -> None:
    """Given python/pyo3, the source has no unsafe keyword and the lock has no numpy crate."""
    for path in sorted((PACKAGE / "src").rglob("*.rs")):
        assert not re.search(r"\bunsafe\b", path.read_text(encoding="utf-8")), path
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text(encoding="utf-8"))
    assert not [p for p in lock["package"] if p["name"] == "numpy"]
