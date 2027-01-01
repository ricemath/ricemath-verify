#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the maturin build settings, the workflow, the docs and the wheel, the pyo3 module is used.

The wheel checks need RICEMATH_VERIFY_WHEEL (the built wheel file) and an installed wheel; without
it they skip, unless RICEMATH_VERIFY_REQUIRE_PYO3 is set (the gate wheel step sets both).
"""

import importlib
import os
import re
import tomllib
import zipfile
from itertools import chain
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
WHEEL = "RICEMATH_VERIFY_WHEEL"
REQUIRE_PYO3 = "RICEMATH_VERIFY_REQUIRE_PYO3"
PLATFORMS = (
    ("ubuntu-24.04", "linux-x86_64"),
    ("ubuntu-24.04-arm", "linux-aarch64"),
    ("macos-15-intel", "macos-x86_64"),
    ("macos-15", "macos-arm64"),
    ("windows-2025", "windows-x64"),
    ("windows-11-arm", "windows-arm64"),
)


def wheel_names() -> list[str]:
    """Return the file list of the built wheel; skip or fail when no wheel is named."""
    path = os.environ.get(WHEEL)
    if not path:
        if os.environ.get(REQUIRE_PYO3):
            pytest.fail(f"{REQUIRE_PYO3} is set and {WHEEL} is unset")
        pytest.skip(f"{WHEEL} is unset: no built wheel to read")
    with zipfile.ZipFile(path) as wheel:
        return wheel.namelist()


def test_installed_wheel_uses_compiled_module() -> None:
    """Given the installed wheel, when pyrmathverify imports, then _native_pyo3 is in use."""
    wheel_names()
    package = importlib.import_module("pyrmathverify")
    native = importlib.import_module("pyrmathverify._native_pyo3")
    backend = vars(package)["_backend"]
    if backend is not native:
        pytest.fail(f"pyrmathverify uses {backend!r}, not the pyo3 module")
    location = Path(str(native.__file__))
    from_source = ROOT / "python" in location.parents
    if (
        location.suffix not in {".so", ".pyd"}
        or from_source
        or "site-packages" not in location.parts
    ):
        pytest.fail(f"pyrmathverify._native_pyo3 is not the installed compiled module: {location}")
    for name in ("check", "check_f32"):
        public = getattr(package, name)
        if getattr(public, "__wrapped__", public) is not getattr(native, name):
            pytest.fail(f"pyrmathverify.{name} is not the pyo3 function")


def test_wheel_holds_both_layers() -> None:
    """Given the built wheel, when its file list is read, then both layers are in it."""
    names = wheel_names()
    compiled = [n for n in names if re.fullmatch(r"pyrmathverify/_native_pyo3\..*(so|pyd)", n)]
    if len(compiled) != 1:
        pytest.fail(f"wheel holds {len(compiled)} pyo3 modules: {compiled}")
    layer = ("pyrmathverify/_native.py", "pyrmathverify/_functions.py", "pyrmathverify/_errors.py")
    for name in layer:
        if name not in names:
            pytest.fail(f"wheel has no ctypes layer file {name}")
    if not any(n.startswith("pyrmathverify/_lib/") and "ricemath_verify_capi" in n for n in names):
        pytest.fail("wheel has no C library in pyrmathverify/_lib/")


def test_maturin_build_settings() -> None:
    """Given python/pyproject.toml, when parsed, then maturin builds pyo3 abi3 _native_pyo3."""
    project = tomllib.loads((ROOT / "python/pyproject.toml").read_text())
    if project["build-system"]["build-backend"] != "maturin":
        pytest.fail(f"build backend {project['build-system']['build-backend']}")
    maturin = project["tool"]["maturin"]
    if maturin["bindings"] != "pyo3" or maturin["module-name"] != "pyrmathverify._native_pyo3":
        pytest.fail(f"maturin settings {maturin}")
    crate = tomllib.loads((ROOT / "python" / maturin["manifest-path"]).read_text())
    features = [*maturin.get("features", []), *crate["dependencies"]["pyo3"]["features"]]
    features += chain.from_iterable(crate.get("features", {}).values())
    if not any(f.removeprefix("pyo3/").startswith("abi3") for f in features):
        pytest.fail(f"no abi3 feature in {features}")


def test_wheel_workflow_builds_and_publishes_by_trusted_publishing() -> None:
    """Given wheels.yml, when read, then it builds every platform and publishes without a token."""
    text = (ROOT / ".github/workflows/wheels.yml").read_text()
    if "-m maturin build" not in text or "cibuildwheel" in text:
        pytest.fail("wheels.yml does not build with maturin")
    for os_name, name in PLATFORMS:
        if not re.search(rf"name: {re.escape(name)}, os: {re.escape(os_name)},", text):
            pytest.fail(f"wheels.yml has no {name} entry on {os_name}")
    for forbidden in (
        "secrets.",
        "command: publish",
        "command: upload",
        "twine",
        "password:",
    ):
        if forbidden in text:
            pytest.fail(f"wheels.yml holds {forbidden!r}")
    if "pypa/gh-action-pypi-publish@" not in text or "id-token: write" not in text:
        pytest.fail("wheels.yml has no trusted-publishing publish job")


def test_docs_name_the_compiled_module() -> None:
    """Given docs/python.md, when read, then it states the wheel uses the compiled pyo3 module."""
    text = " ".join((ROOT / "docs/python.md").read_text().split())
    if "The wheel uses the compiled pyo3 module `pyrmathverify._native_pyo3`" not in text:
        pytest.fail("docs/python.md does not state that the wheel uses the compiled module")
