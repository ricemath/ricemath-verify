# Copyright (c) 2026 Kevin J. Rice
"""Given the ctypes layer and the pyo3 module, their functions, forms and errors match."""

import ast
import importlib
import importlib.util
import inspect
import math
import struct
import sys
from array import array
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest
from pyrmathverify import _errors, _functions
from pyrmathverify._types import Case, Score, Tolerance

_native_pyo3 = importlib.import_module("pyrmathverify._native_pyo3")

PACKAGE = Path(__file__).resolve().parents[1]
STUB = PACKAGE.parent / "pyrmathverify" / "__init__.pyi"
F32_FORMS = 34
FIELDS = ("status", "kind", "kind_name", "name", "reason", "position", "index")
CTYPES = {name: _functions.factory(name, params) for name, params in _functions.FUNCTIONS.items()}
TIERS = (Tolerance(1, ulps=0), Tolerance(1, ulps=4), Tolerance(0, abs=1e-3, rel=1e-3))
SCORE = Score(TIERS, 0, 0.0, 4.0, (Case(0, 1.0, 1.0, 1.0), Case(1, 2.0, 2.0, 2.5)))


def check(condition: object, detail: object = "") -> None:
    """Fail the test with the detail when the condition is false."""
    if not condition:
        pytest.fail(f"check failed: {detail!r}")


def shape(params: inspect.Signature) -> list[tuple[str, object, object]]:
    """Return name, kind and default of each parameter."""
    return [(p.name, p.kind, p.default) for p in params.parameters.values()]


def outcome(function: Callable[..., Any], *args: object) -> object:
    """Return the result, or the error class name, message and fields."""
    try:
        result = function(*args)
    except (ArithmeticError, OSError, RuntimeError, TypeError, ValueError) as error:
        fields = tuple(getattr(error, field, "absent") for field in FIELDS)
        return type(error).__name__, str(error), fields
    if isinstance(result, float) and math.isnan(result):
        return "nan"
    return result


def test_public_names_and_signatures_match() -> None:
    """Given both layers, each name exists in both with the same signature and errors."""
    native = {n for n, v in vars(_native_pyo3).items() if type(v) is type(len)}
    check(native == set(CTYPES), native ^ set(CTYPES))
    for name, function in CTYPES.items():
        mine = inspect.signature(getattr(_native_pyo3, name))
        check(shape(mine) == shape(inspect.signature(function)), name)
    check([e.__name__ for e in _native_pyo3.ERRORS] == [e.__name__ for e in _errors.ERRORS])


def test_f64_and_f32_forms_match() -> None:
    """Given each ctypes function with an f32 form, the pyo3 module has both forms."""
    pairs = [n for n in CTYPES if n.endswith("_f32")]
    check(len(pairs) == F32_FORMS, pairs)
    for name in pairs:
        base = {"parse_f32": "parse_f64", "write_repr_f32": "write_repr_f64"}.get(
            name,
            name.removesuffix("_f32"),
        )
        base = "class_" if base == "class" else base
        check(hasattr(_native_pyo3, name) and hasattr(_native_pyo3, base), name)
        check(getattr(_native_pyo3, name) is not getattr(_native_pyo3, base), name)


VECTORS = ("l2_norm", "l1_norm")
PAIRS = ("rel_l2_error", "rel_l1_error", "rel_max_error", "max_abs_error", "max_ulp_distance")


def test_buffer_protocol_inputs() -> None:
    """Given array.array and bytes inputs, pyo3 results equal the ctypes list results."""
    expected, got = [1.0, 2.0, 4.0, -3.5], [1.0, 2.5, 4.0, -3.0]
    for suffix, code in (("", "d"), ("_f32", "f")):
        for name in VECTORS:
            native = getattr(_native_pyo3, name + suffix)
            want = CTYPES[name + suffix](got)
            check(native(array(code, got)) == want == native(got), name + suffix)
            check(native(b"\x01\x02\x07") == CTYPES[name + suffix](b"\x01\x02\x07"), name)
        for name in (*PAIRS, "growth_fit"):
            native = getattr(_native_pyo3, name + suffix)
            a, b = ([2.0, 4.0, 8.0], [0.5, 1.0, 2.0]) if name == "growth_fit" else (expected, got)
            want = outcome(CTYPES[name + suffix], a, b)
            check(outcome(native, array(code, a), array(code, b)) == want, name + suffix)
            check(outcome(native, a, b) == want, name + suffix)
        name = "max_ulp_error" + suffix
        want = CTYPES[name](expected, got)
        check(getattr(_native_pyo3, name)(array("d", expected), array(code, got)) == want, name)


def _calls(suffix: str) -> list[tuple[str, tuple[object, ...]]]:
    """Return calls that succeed and calls that make the C library return an error status."""
    nan, inf = math.nan, math.inf
    return [
        ("class_", (-0.0,)),
        ("class_match", (nan, nan)),
        ("abs_error", (nan, 1.0)),
        ("abs_error", (1.0, 3.0)),
        ("rel_error", (0.0, 1.0)),
        ("rel_error", (inf, 1.0)),
        ("ulp_distance", (nan, 1.0)),
        ("ulp_distance", (1.0, 2.0)),
        ("ulp_size", (inf,)),
        ("ulp_error", (1.0, nan)),
        ("signed_ulp_error", (inf, 1.0)),
        ("max_ulp_error", ([1.0, 2.0], [1.0])),
        ("max_ulp_error", ([], [])),
        ("parse_table", ("",)),
        ("parse_table", ("a\tb\n1\n",)),
        ("parse_table", ("# h\na\tb\n1\t2\n",)),
        ("read_file", ("/nonexistent/pyrmathverify",)),
        ("check", (Tolerance(5), 1.0, 1.0)),
        ("check", (Tolerance(0, abs=-1.0), 1.0, 1.0)),
        ("check", (Tolerance(1, ulps=2), 1.0, 1.0)),
        ("first_passing", ([], 1.0, 1.0)),
        ("first_passing", (list(TIERS), 1.0, 1.5)),
        ("first_passing", ([Tolerance(9)], 1.0, 1.0)),
        ("min_abs", (nan, 1.0)),
        ("min_rel", (0.0, 1.0)),
        ("growth_fit", ([1.0], [1.0])),
        ("growth_fit", ([1.0, -2.0], [1.0, 1.0])),
        ("l2_norm", ([],)),
        ("l1_norm", ([nan],)),
        ("rel_l2_error", ([1.0, 2.0], [1.0])),
        ("rel_l1_error", ([0.0], [1.0])),
        ("rel_max_error", ([inf], [1.0])),
        ("max_abs_error", ([], [])),
        ("max_ulp_distance", ([1.0], [nan])),
        *(("parse_f64" if not suffix else "parse_f32", (t,)) for t in ("1.5", "x", "", "1e999")),
    ]


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors_match_the_ctypes_layer(suffix: str) -> None:
    """Given inputs that the C library rejects, pyo3 raises the same class, fields and text."""
    for base, args in _calls(suffix):
        name = base if base.startswith("parse_f") else base.rstrip("_") + suffix
        name = "class_" if name == "class" else name
        mine, theirs = outcome(getattr(_native_pyo3, name), *args), outcome(CTYPES[name], *args)
        check(mine == theirs, (name, args, mine, theirs))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_reports_match_the_ctypes_layer(suffix: str) -> None:
    """Given a score, the summary and markdown bytes and errors match the ctypes layer."""
    for title in (None, "T"):
        name = ("write_summary" if title is None else "write_markdown") + suffix
        extra = () if title is None else (title,)
        outputs: list[list[bytes]] = [[], []]
        for sink, function in zip(
            outputs,
            (getattr(_native_pyo3, name), CTYPES[name]),
            strict=True,
        ):
            sink.append(str(outcome(function, sink.append, *extra, SCORE)).encode())
        check(outputs[0] == outputs[1], (name, outputs))
        bad = Score(TIERS, 7, 0.0, 1.0)

        def boom(_data: bytes) -> None:
            raise ValueError

        mine = outcome(getattr(_native_pyo3, name), boom, *extra, SCORE)
        check(mine == outcome(CTYPES[name], boom, *extra, SCORE), (name, mine))
        mine = outcome(getattr(_native_pyo3, name), boom, *extra, bad)
        check(mine == outcome(CTYPES[name], boom, *extra, bad), (name, mine))


def _origin(*, hide: bool) -> list[str]:
    """Import pyrmathverify afresh, with the pyo3 module present or hidden, then restore."""
    saved = {k: v for k, v in sys.modules.items() if k.startswith("pyrmathverify")}
    for key in saved:
        del sys.modules[key]
    if hide:
        sys.modules["pyrmathverify._native_pyo3"] = None  # type: ignore[assignment]
    try:
        fresh = importlib.import_module("pyrmathverify")
        source = getattr(fresh.l2_norm, "__module__", None)
        native = sys.modules.get("pyrmathverify._native_pyo3")
        same = native is not None and fresh.l2_norm is native.l2_norm
        return [str(source), str(same), fresh.InvalidInputError.__module__]
    finally:
        for key in [k for k in sys.modules if k.startswith("pyrmathverify")]:
            del sys.modules[key]
        sys.modules.update(saved)


def test_import_switch() -> None:
    """Given the pyo3 module present or hidden, import pyrmathverify picks pyo3 or ctypes."""
    present = _origin(hide=False)
    check(present[1:] == ["True", "pyrmathverify._native_pyo3"], present)
    hidden = _origin(hide=True)
    check(hidden[0] == "pyrmathverify._functions" and hidden[2] == "pyrmathverify._errors", hidden)


def test_stubs_match() -> None:
    """Given the .pyi stubs, the function names and parameter names equal the pyo3 module."""
    tree = ast.parse(STUB.read_text(encoding="utf-8"))
    stubs = {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef) and not node.name.startswith("_")
    }
    # The dynamically generated list export is typed by its callable protocol.
    protocol = next(
        n for n in tree.body if isinstance(n, ast.ClassDef) and n.name == "_ListFunction"
    )
    call = next(n for n in protocol.body if isinstance(n, ast.FunctionDef))
    stubs["list"] = [a.arg for a in call.args.args[1:]]
    native = {n for n, v in vars(_native_pyo3).items() if type(v) is type(len)}
    check(set(stubs) == native, set(stubs) ^ native)
    for name, params in stubs.items():
        mine = [p.name for p in inspect.signature(getattr(_native_pyo3, name)).parameters.values()]
        check(params == mine, name)


def test_field_and_bin_fixture_parity() -> None:
    """Given field and bin fixtures, both backends return equal values and named errors."""
    path = PACKAGE.parent / "tests" / "test_missing_functions.py"
    spec = importlib.util.spec_from_file_location("field_replay", path)
    if spec is None or spec.loader is None:
        pytest.fail(f"cannot load fixture replay module: {path}")
    replay = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(replay)
    for row in (replay.ROOT / "tests/fixtures/exact.tsv").read_text().splitlines():
        fields = row.split("\t")
        if fields[0] not in replay.NAMES:
            continue
        name, _, args, _, _, _ = fields
        for suffix in ("", "_f32"):
            export = name + suffix if name != "write_repr_f64" else name
            try:
                value = replay.invoke(getattr(_native_pyo3, export), name, args)
                got = ("-", value)
            except _native_pyo3.ERRORS[0] as error:
                got = ("InvalidInput:" + error.name, "-")
            check(got == replay.replay(name, args, suffix), row)
    for name in ("write_repr_f64", "write_repr_f32"):

        def fail(_chunk: bytes) -> None:
            raise OSError

        check(outcome(getattr(_native_pyo3, name), fail, 1.25) == outcome(CTYPES[name], fail, 1.25))


def test_binary32_writer_fixture_parity() -> None:
    """Given binary32 representation fixtures, both backends stream the same shortest text."""
    path = PACKAGE.parents[1] / "tests/data/repr_f32.tsv"
    for row in path.read_text().splitlines():
        if not row.startswith("write_repr_f32\t"):
            continue
        _, _, bits, _, expected, _ = row.split("\t")
        x = struct.unpack(">f", bytes.fromhex(bits.removeprefix("0x")))[0]
        for call in (_native_pyo3.write_repr_f32, CTYPES["write_repr_f32"]):
            chunks = []
            count = call(chunks.append, x)
            written = b"".join(chunks)
            check(count == len(written), row)
            check(written.decode("utf-8") == expected, row)
