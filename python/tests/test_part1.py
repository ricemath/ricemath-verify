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

import pytest
import ricemath_verify as verify
from ricemath_verify._native import LIB, TYPES

ROOT = Path(__file__).resolve().parents[2]
RESULTS = Path(
    os.environ.get("RICEMATH_VERIFY_RESULTS", ROOT / "target/python/fixture_results.tsv"),
)
# Hex bit patterns below come from one run of the Rust core transcript, not typed fixtures.
ROWS = [line.split("\t") for line in RESULTS.read_text().splitlines() if line.startswith("R\t")]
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
    names = list(verify.FUNCTIONS)
    names.remove("parse_f32")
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
        equal(
            (caught.value.status, caught.value.name, caught.value.position),
            (code, field.replace("-", ""), (code >> 8) - 1 if code >> 8 else None),
        )
        return
    result = function(*args)
    values = [number(s) for s in expected.split(",")]
    if name.startswith("ulp_distance"):
        equal(result, struct.unpack("<Q", struct.pack("<d", values[0]))[0] if values[1] else None)
    elif name.startswith("max_ulp_error"):
        equal(
            (struct.pack("<d", result.value).hex(), result.index),
            (struct.pack("<d", values[0]).hex(), int(values[1])),
        )
    else:
        fmt = (
            "<f"
            if ty == "f32" and name.startswith(("abs_", "rel_", "ulp_size", "parse_"))
            else "<d"
        )
        equal(struct.pack(fmt, result).hex(), struct.pack(fmt, values[0]).hex())


def test_package() -> None:
    """Given exports, when inspected, then stubs, signatures, and core version agree."""
    tree = ast.parse((ROOT / "python/ricemath_verify/__init__.pyi").read_text())
    declarations = {node.name: node for node in tree.body if hasattr(node, "name")}
    for name in verify.__all__:
        if name != "__version__":
            if name not in declarations and not any(
                isinstance(n, ast.ImportFrom) and any(a.asname == name for a in n.names)
                for n in tree.body
            ):
                pytest.fail(f"Missing stub: {name}")
            node = declarations.get(name)
            if isinstance(node, ast.FunctionDef):
                equal(
                    list(inspect.signature(getattr(verify, name)).parameters),
                    [a.arg for a in node.args.args],
                )
    equal(
        verify.__version__,
        (ROOT / "Cargo.toml").read_text().split('version = "')[1].split('"')[0],
    )


def test_missing_library(tmp_path: Path) -> None:
    """Given an absent explicit path, when importing, then both lookup places are named."""
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_verify"],
        check=False,
        capture_output=True,
        text=True,
        timeout=10,
        env={**os.environ, "RICEMATH_VERIFY_LIB": str(tmp_path / "missing")},
    )
    equal(result.returncode, 1)
    for text in ("LibraryNotFoundError", str(tmp_path / "missing"), "target/release"):
        if text not in result.stderr:
            pytest.fail(result.stderr)


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("abs_error", (float("nan"), 1.0)),
        ("ulp_size", (float("inf"),)),
        ("parse_f64", ("bad",)),
        ("ulp_error", (float("inf"), 1.0)),
    ],
)
def test_error_detail(name: str, args: tuple[object, ...]) -> None:
    """Given invalid module input, when called, then every error field matches C."""
    detail, output = TYPES["Detail"](), c.c_double()
    inputs = [args[0].encode(), len(args[0])] if name.startswith("parse") else args
    code = getattr(LIB, "rm_verify_" + name)(*inputs, c.byref(output), c.byref(detail))
    with pytest.raises(verify.InvalidInputError) as caught:
        getattr(verify, name)(*args)
    equal(
        (
            caught.value.status,
            caught.value.kind,
            caught.value.kind_name,
            caught.value.name,
            caught.value.reason,
            caught.value.position,
        ),
        (
            code,
            code & 255,
            LIB.rm_verify_error_kind_name(code).decode(),
            detail.field.decode(),
            detail.reason.decode(),
            (code >> 8) - 1,
        ),
    )
