#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the C library, Python calls preserve core results and caller-owned errors."""

import ast
import ctypes as c
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pyrmathverify as verify
import pytest
from pyrmathverify._functions import FUNCTIONS
from pyrmathverify._native import LIB, TYPES

ROOT = Path(__file__).resolve().parents[2]
RESULTS = os.environ.get("RICEMATH_VERIFY_RESULTS", ROOT / "target/python/fixture_results.tsv")
# Hex bit patterns below come from one run of the Rust core transcript, not typed fixtures.
ROWS = [row.split("\t") for row in Path(RESULTS).read_text().splitlines() if row.startswith("R\t")]
ROWS = [row for row in ROWS if row[2] in {str(i) for i in range(10)} or row[2] == "28"]


def number(bits: str) -> float:
    """Decode the Rust transcript's binary64 transport."""
    return struct.unpack("<d", bytes.fromhex(bits)[::-1])[0]


def equal(got: object, expected: object) -> None:
    """Fail with both values, including exact float bit strings."""
    if got != expected:
        pytest.fail(f"{got!r} != {expected!r}")


@pytest.mark.parametrize("row", ROWS)
def test_core_bits(row: list[str]) -> None:
    """Given core inputs, when Python calls C, then bits and error positions match."""
    _, ty, index, _, arguments, expected, status, field = row
    names = [name for name in FUNCTIONS if name != "parse_f32"]
    name = "parse_f32" if index == "28" else names[int(index)]
    if ty == "f32" and name != "parse_f32":
        name = "parse_f32" if name == "parse_f64" else name.rstrip("_") + "_f32"
    args = [number(s) for s in arguments.split(",")] if arguments != "-" else []
    if name.startswith("parse_"):
        args = [bytes(map(int, args)).decode()]
    if name.startswith("max_ulp_error"):
        length = int(args[0])
        args = [args[1 : 1 + length], args[1 + length :]]
    function = getattr(verify, name)
    if int(status):
        with pytest.raises(verify.VerifyError) as caught:
            function(*args)
        code = int(status) + (256 if name.startswith("max_ulp_error") and field == "got" else 0)
        equal((caught.value.status, caught.value.name), (code, field.replace("-", "")))
        return
    result = function(*args)
    values = [number(s) for s in expected.split(",")]
    if name.startswith("ulp_distance"):
        equal(result, struct.unpack("<Q", struct.pack("<d", values[0]))[0] if values[1] else None)
    elif name.startswith("max_ulp_error"):
        wanted = struct.pack("<dQ", values[0], int(values[1]))
        equal(struct.pack("<dQ", result.value, result.index), wanted)
    else:
        narrow = ty == "f32" and name.startswith(("abs_", "rel_", "ulp_size", "parse_"))
        fmt = "<f" if narrow else "<d"
        equal(struct.pack(fmt, result).hex(), struct.pack(fmt, values[0]).hex())


def test_package() -> None:
    """Given exports, when inspected, then stubs, signatures, and core version agree."""
    tree = ast.parse((ROOT / "python/pyrmathverify/__init__.pyi").read_text())
    nodes = (n for n in tree.body if isinstance(n, (ast.ClassDef, ast.FunctionDef)))
    declarations = {node.name: node for node in nodes}
    imported = {a.asname for n in tree.body if isinstance(n, ast.ImportFrom) for a in n.names}
    dynamic = {"list"} if declarations.pop("__getattr__", None) is not None else set()
    exported = set(vars(verify)["__all__"]) - set(declarations) - imported - dynamic
    equal(exported - {"__version__"}, set())
    equal(list(verify.list.__signature__.parameters), ["text", "separator"])
    for name, node in declarations.items():
        if isinstance(node, ast.FunctionDef):
            function = getattr(verify, name)
            signature = inspect.signature(function)
            equal(signature, getattr(function, "__signature__", signature))
            expected_doc = (
                f"Call `{name}`; raise `VerifyError` on failure."
                if inspect.isbuiltin(function)
                else f"Call C {name}; raise VerifyError on failure."
            )
            equal(function.__doc__, expected_doc)
            equal(list(signature.parameters), [a.arg for a in node.args.args])
    version = (ROOT / "Cargo.toml").read_text().split('version = "')[1].split('"')[0]
    equal(verify.__version__, version)


def test_missing_library(tmp_path: Path) -> None:
    """Given an absent explicit path, when importing, then both lookup places are named."""
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathverify"],
        check=False,
        capture_output=True,
        text=True,
        timeout=10,
        env=os.environ | {"RICEMATH_VERIFY_LIB": str(tmp_path / "missing")},
    )
    equal(result.returncode, 1)
    for text in ("LibraryNotFoundError", str(tmp_path / "missing"), "target/release"):
        if text not in result.stderr:
            pytest.fail(result.stderr)


ERROR_INPUTS = [
    ("abs_error", (float("nan"), 1.0)),
    ("ulp_size", (float("inf"),)),
    ("parse_f64", ("bad",)),
    ("ulp_error", (float("inf"), 1.0)),
]


@pytest.mark.parametrize(("name", "args"), ERROR_INPUTS)
def test_error_detail(name: str, args: tuple[object, ...]) -> None:
    """Given invalid module input, when called, then every error field matches C."""
    detail, output = TYPES["Detail"](), c.c_double()
    text = args[0]
    inputs = (text.encode(), len(text)) if isinstance(text, str) else args
    equal(getattr(LIB, "rm_verify_" + name).restype, c.c_int32)
    code = getattr(LIB, "rm_verify_" + name)(*inputs, c.byref(output), c.byref(detail))
    with pytest.raises(verify.InvalidInputError) as caught:
        getattr(verify, name)(*args)
    error = caught.value
    equal((error.status, error.kind), (code, code & 255))
    equal(error.kind_name, LIB.rm_verify_error_kind_name(code).decode())
    equal((error.name, error.reason), (detail.field.decode(), detail.reason.decode()))
    equal(error.position, (code >> 8) - 1)
