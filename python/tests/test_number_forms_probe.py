#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Assertions driven by the Rust number-form integration test."""

import ast
import csv
import ctypes as c
import importlib
import inspect
import math
import re
import sys
from array import array
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path
from types import ModuleType

import pyrmathverify as v
from pyrmathverify._batch import CALLS
from pyrmathverify._functions import FUNCTIONS, factory
from pyrmathverify._native import LIB, TYPES
from pyrmathverify._number_forms import FORMS
from pyrmathverify._numbers import _Ratio as Ratio

ROOT = Path(__file__).resolve().parents[2]


def _require(condition: object) -> None:
    """Fail the Rust-driven check when an observable condition is false."""
    if not condition:
        message = "number-form criterion failed"
        raise AssertionError(message)


def _refused(function: Callable[..., object], *args: object) -> None:
    """Require a Python conversion or arithmetic error for an invalid input."""
    try:
        function(*args)
    except (TypeError, ValueError, ArithmeticError):
        return
    message = "invalid input accepted"
    raise AssertionError(message)


def _examples(name: str, text: str) -> tuple:
    """Translate the inventory's limited Rust example syntax without evaluating code."""
    text = re.sub(r"_f(?:32|64)\b", "", text).replace("&", "")
    text = re.sub(r"Axis::Linear \{ lo: (.*?), hi: (.*?) \}", r"(0, \1, \2)", text)
    text = re.sub(r"Tolerance::AbsRel \{ abs: (.*?), rel: (.*?) \}", r"(0, \1, \2)", text)
    values = ast.literal_eval("(" + text + ",)")
    if name == "check":
        return (v.Tolerance(*values[0]), *values[1:])
    if name == "first_passing":
        return ([v.Tolerance(*x) for x in values[0]], *values[1:])
    return values


def _map(value: object, convert: Callable[[float], float]) -> object:
    """Convert only real leaves, preserving structural indices and record layout."""
    if isinstance(value, list):
        return [_map(x, convert) for x in value]
    if isinstance(value, v.Tolerance):
        return v.Tolerance(value.kind, convert(value.abs), convert(value.rel), value.ulps)
    return convert(value) if isinstance(value, float) else value


def _narrow_example(name: str, args: tuple, numpy: ModuleType | None, *, has_f32: bool) -> None:
    """Compare explicit and automatic binary32 calls to the existing binding."""
    plain = getattr(v, name)
    if has_f32:
        narrow = getattr(v, name.rstrip("_") + "_f32")
        narrow_name = name.rstrip("_") + "_f32"
        direct = factory(narrow_name, FUNCTIONS[narrow_name])
        _require(narrow(*args) == direct(*args))
        if numpy is not None:
            converted = tuple(_map(x, numpy.float32) for x in args)
            _require(plain(*converted) == direct(*converted))


def _coverage() -> None:
    """Every listed form has a callable example or a documented ABI exclusion."""
    page = (ROOT / "python/README.md").read_text()
    with (ROOT / "docs/number-forms.tsv").open() as source:
        rows = list(csv.DictReader(source, delimiter="\t"))
    try:
        numpy = importlib.import_module("numpy")
    except ModuleNotFoundError:
        numpy = None
    for row in rows:
        name = "class_" if row["function"] == "class" else row["function"]
        _require(callable(getattr(v, name)))
        if row["f64"] != "yes" or name in {"parse_f64", "write_repr_f64"}:
            continue
        _require(name in FORMS)
        has_f32, ratio, integer, composite = FORMS[name]
        _require(has_f32 == (row["f32"] != "-"))
        if row["ratio"] != "-" and not ratio:
            _require(composite)
            _require(f"`{name}`" in page)
        if row["integer"] != "-" and not integer:
            _require(composite)
            _require(f"`{name}`" in page)
        if not row["example"]:
            continue  # Record writers are covered by the existing fixture replay.
        args = _examples(name, row["example"])
        plain = getattr(v, name)
        expected = plain(*args)
        _narrow_example(name, args, numpy, has_f32=has_f32)
        if ratio:
            fractions = tuple(Fraction(x) for x in args)
            _require(plain(*fractions) == expected)
            _require(getattr(v, name + "_ratio")(*fractions) == expected)
            _require(inspect.signature(getattr(v, name + "_ratio")) == inspect.signature(plain))
            big = (2**53 + 1, *fractions[1:])
            _refused(getattr(v, name + "_ratio"), *big)
            _refused(plain, *big)
        if integer:
            integers = tuple(int(x) for x in args)
            wanted = plain(*(float(x) for x in integers))
            _require(plain(*integers) == wanted)
            _require(getattr(v, name + "_i64")(*integers) == wanted)


def _edges() -> None:
    """Conversion boundaries reject loss, zero denominators, booleans, and overflow."""
    quarter, half = 1 / 4, 1 / 2
    _require(v.abs_error(Fraction(1, 2), Fraction(3, 4)) == quarter)
    _require(v.abs_error(1, 1.5) == half)
    _require(v.abs_error(Fraction(1, 2), 0.75) == quarter)
    _require(v.abs_error(2**53, 0) == float(2**53))
    for name in ("abs_error", "abs_error_ratio", "abs_error_i64"):
        function = getattr(v, name)
        _refused(function, 2**53 + 1, 0)
        _refused(function, bool(1), 0.0)
    _refused(v.abs_error, 2**53 + 1, 0.0)
    _refused(Fraction, 1, 0)
    _refused(v.abs_error_f32, 0.0, sys.float_info.max)
    _refused(v.ulp_size_f32, 2**128)
    raw = Ratio(1, 0)
    result = c.c_double()
    detail = TYPES["Detail"]()
    native = LIB.rm_verify_ulp_size_ratio
    native.argtypes = [Ratio, c.POINTER(c.c_double), c.POINTER(type(detail))]
    _require(native(raw, c.byref(result), c.byref(detail)) != 0)
    _require(math.copysign(1, v.abs_error(-0.0, -0.0)) == 1)


def _batch_forms() -> None:
    """Inventory updates preserve buffer calls, scalar bits, and public type hints."""
    hints = ast.parse((ROOT / "python/pyrmathverify/__init__.pyi").read_text())
    exports = {
        alias.asname or alias.name
        for node in hints.body
        if isinstance(node, ast.ImportFrom) and node.module == "_batch"
        for alias in node.names
    }
    for original in CALLS:
        name = original.__name__
        _require(name in exports)
        _require(FORMS[name] == (False, False, False, False))
        _require(name in v.__all__)
        function = getattr(v, name)
        _require(inspect.signature(function) == inspect.signature(original))
        for suffix in ("_f32", "_ratio", "_i64"):
            _require(not hasattr(v, name + suffix))
        inputs = [array("d", [1, 2])]
        if name != "ulp_size_batch":
            inputs.append(array("d", [1.5, 2.5]))
        output = array("d", [0, 0])
        _require(function(*inputs, output) is None)
        scalar = getattr(v, name.removesuffix("_batch"))
        _require(
            [x.hex() for x in output]
            == [scalar(*values).hex() for values in zip(*inputs, strict=True)],
        )
        _refused(function, [Fraction(1, 2)], *inputs[1:], output)
        _refused(function, array("f", [1, 2]), *inputs[1:], output)


if __name__ == "__main__":
    _require("numpy" not in sys.modules)
    _coverage()
    _edges()
    _batch_forms()
