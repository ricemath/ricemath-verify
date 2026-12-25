# Copyright (c) 2026 Kevin J. Rice
"""Given the built pyo3 module, it imports and its error classes equal the ctypes classes."""

import re
import tomllib
from pathlib import Path

import pytest
from pyrmathverify import _errors, _native_pyo3

PACKAGE = Path(__file__).resolve().parents[1]
ROOT = PACKAGE.parents[1]
FIELDS = ("status", "kind", "kind_name", "name", "reason", "position")


def check(condition: object, detail: object = "") -> None:
    """Fail the test with the detail when the condition is false."""
    if not condition:
        pytest.fail(f"check failed: {detail!r}")


def test_package_is_outside_the_workspace() -> None:
    """Given the manifests, the root excludes python/pyo3 and the package has the pinned pyo3."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    check("python/pyo3" in root["workspace"]["exclude"])
    check("python/pyo3" not in root["workspace"]["members"])
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    check(manifest["lib"]["crate-type"] == ["cdylib"])
    check(manifest["dependencies"]["ricemath-verify"]["path"] == "../..")
    pyo3 = manifest["dependencies"]["pyo3"]
    check(pyo3["version"].startswith("="), pyo3)
    check(set(pyo3["features"]) == {"extension-module"}, pyo3)
    want = {"default": ["abi3"], "abi3": ["pyo3/abi3-py311"], "free-threaded": []}
    check(manifest["features"] == want)
    check(manifest["lints"] == {"workspace": True}, manifest["lints"])
    check(manifest["workspace"]["lints"] == root["workspace"]["lints"])


def test_compiled_module_imports() -> None:
    """Given the module built in development mode, the import gives the full module name."""
    check(_native_pyo3.__name__ == "pyrmathverify._native_pyo3", _native_pyo3.__name__)
    check(Path(_native_pyo3.__file__).suffix == ".so", _native_pyo3.__file__)


def test_error_classes_match_the_ctypes_layer() -> None:
    """Given both layers, each class has the same name, bases and status number."""
    native = _native_pyo3.ERRORS
    check(len(native) == len(_errors.ERRORS))
    check(_native_pyo3.VerifyError.__bases__ == _errors.VerifyError.__bases__)
    for status, (mine, theirs) in enumerate(zip(native, _errors.ERRORS, strict=True), start=1):
        check(mine.__name__ == theirs.__name__, mine)
        check(getattr(_native_pyo3, mine.__name__) is mine, mine)
        check(mine.__bases__[0] is _native_pyo3.VerifyError, mine)
        check(mine.__bases__[1:] == theirs.__bases__[1:], mine)
        check(mine.__doc__ == theirs.__doc__, mine)
        check(native.index(mine) + 1 == status == _errors.ERRORS.index(theirs) + 1, mine)


def test_error_field_names_match_the_ctypes_layer() -> None:
    """Given the ctypes __init__, it sets the same instance fields that the Rust map sets."""
    source = Path(_errors.__file__).read_text(encoding="utf-8")
    for field in FIELDS:
        check(re.search(rf"self\.{field}\b|\b{field}\b", source), field)
    rust = (PACKAGE / "src" / "errors.rs").read_text(encoding="utf-8")
    for field in (*FIELDS, "index"):
        check(f'setattr("{field}"' in rust, field)
        check(field in source, field)


def test_no_unsafe_and_no_numpy_crate() -> None:
    """Given python/pyo3, the source has no unsafe keyword and the lock has no numpy crate."""
    for path in sorted((PACKAGE / "src").rglob("*.rs")):
        check(not re.search(r"\bunsafe\b", path.read_text(encoding="utf-8")), path)
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text(encoding="utf-8"))
    check(not [p for p in lock["package"] if p["name"] == "numpy"])
