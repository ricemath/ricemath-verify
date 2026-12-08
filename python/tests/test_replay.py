#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the Rust core transcript, every fixture row replays with equal bits.

The replay runs twice: through the pyo3 module pyrmathverify._native_pyo3 and through the ctypes
layer. Set RICEMATH_VERIFY_REQUIRE_PYO3=1 to fail, not skip, when the pyo3 module is missing.
"""

import importlib
import os
import re
import struct
from collections.abc import Callable
from functools import cache
from pathlib import Path
from types import SimpleNamespace
from typing import Any, TypeAlias

import pyrmathverify as verify
import pytest

Dyn: TypeAlias = Any

ROOT = Path(__file__).resolve().parents[2]
VARIABLE = "RICEMATH_VERIFY_RESULTS"
REQUIRE_PYO3 = "RICEMATH_VERIFY_REQUIRE_PYO3"
BACKENDS = ("pyo3", "ctypes")
# Functions with no C export: their rows are counted and skipped (owner answer 2026-12-03).
UNBOUND = (
    "parse_expect",
    "list",
    "write_repr_f64",
    "write_repr_f32",
    "x_bin",
    "error_bin",
    "merge_histograms",
    "histogram_total",
    "error_quantile",
)
SKIPPED_ROWS = 1115
TRANSLATED_ROWS = 167


def real(slot: int) -> float:
    """Reinterpret a 64 bit slot as a binary64 value."""
    return struct.unpack("<d", struct.pack("<Q", slot))[0]


def slot_of(value: float) -> int:
    """Return the 64 bit pattern of a binary64 value."""
    return struct.unpack("<Q", struct.pack("<d", value))[0]


def count(slot: int) -> int:
    """Read an integer count carried as a float slot."""
    return int(real(slot))


def text(slots: list[int]) -> str:
    """Decode a list of byte-valued slots as UTF-8."""
    return bytes(count(s) for s in slots).decode("utf-8")


def floats(slots: list[int]) -> list[float]:
    """Decode slots as binary64 values."""
    return [real(s) for s in slots]


def pair(a: list[int]) -> tuple[list[float], list[float]]:
    """Split a length prefix, the first list and the rest."""
    n = count(a[0])
    return floats(a[1 : 1 + n]), floats(a[1 + n :])


def tiers(a: list[int]) -> list[Dyn]:
    """Decode tolerance records of four slots: kind, abs, rel, ulps bits."""
    return [
        verify.Tolerance(count(k), real(x), real(r), u)
        for k, x, r, u in (a[i : i + 4] for i in range(0, len(a), 4))
    ]


def score(a: list[int]) -> Dyn:
    """Decode three tiers, the axis and the cases."""
    cases = tuple(
        verify.Case(count(i), real(x), real(e), real(g))
        for i, x, e, g in (a[j : j + 4] for j in range(15, len(a), 4))
    )
    return verify.Score(tuple(tiers(a[:12])), count(a[12]), real(a[13]), real(a[14]), cases)


def markdown(a: list[int]) -> tuple[str, Dyn]:
    """Decode the title and the score of a markdown report."""
    n = count(a[0])
    return text(a[1 : 1 + n]), score(a[1 + n :])


# Argument layout of each bound function: name -> decoder of the slots to a call argument tuple.
ARGUMENTS: dict[str, Callable[[list[int]], tuple[Dyn, ...]]] = {
    **dict.fromkeys(
        (
            "class",
            "class_match",
            "abs_error",
            "rel_error",
            "ulp_distance",
            "ulp_size",
            "ulp_error",
            "signed_ulp_error",
            "min_abs",
            "min_rel",
        ),
        lambda a: tuple(floats(a)),
    ),
    **dict.fromkeys(("parse_f64", "parse_f32", "parse_table"), lambda a: (text(a),)),
    **dict.fromkeys(("l2_norm", "l1_norm"), lambda a: (floats(a),)),
    **dict.fromkeys(
        (
            "max_ulp_error",
            "growth_fit",
            "rel_l2_error",
            "rel_max_error",
            "max_abs_error",
            "rel_l1_error",
            "max_ulp_distance",
        ),
        pair,
    ),
    "read_file": lambda a: (text(a),),
    "check": lambda a: (tiers(a[:4])[0], real(a[4]), real(a[5])),
    "first_passing": lambda a: (tiers(a[2:]), real(a[0]), real(a[1])),
    "write_summary": lambda a: (score(a),),
    "write_markdown": markdown,
}


def number(value: float) -> int:
    """Return the slot of an integer or flag carried as a float."""
    return slot_of(float(value))


# Result slots of each function whose package result is not a plain float or a text.
RESULTS: dict[str, Callable[[Dyn], list[int]]] = {
    "class": lambda v: [number(int(v))],
    "class_match": lambda v: [number(v)],
    "check": lambda v: [number(v)],
    "ulp_distance": lambda v: [v or 0, number(v is not None)],
    "first_passing": lambda v: [number(v or 0), number(v is not None)],
    "max_ulp_distance": lambda v: [v.value, number(v.index)],
    "parse_table": lambda v: [number(n) for n in (v.columns, v.header, v.records)],
    "growth_fit": lambda v: [slot_of(v.exponent), slot_of(v.intercept)],
}


# C parameter order, including lengths and the aliases from the C export macros.
C_PARAMETERS = {
    "check": ("tolerance abs rel", "expected", "got"),
    "first_passing": ("tiers abs rel", "len", "expected", "got"),
    "growth_fit": ("sizes", "sizes_len", "errors", "errors_len"),
    "max_ulp_error": ("oracle", "oracle_len", "got", "got_len"),
    **dict.fromkeys(
        ("rel_l2_error", "rel_max_error", "max_abs_error", "rel_l1_error", "max_ulp_distance"),
        ("expected", "expected_len", "got", "got_len"),
    ),
    "write_summary": ("w", "ctx", "score tiers axis lo hi"),
    "write_markdown": ("w", "ctx", "title", "title_len", "score tiers axis lo hi"),
}


def c_status(function: str, status: int, field: str) -> int:
    """Translate logical reference positions to C positions, preserving the error kind."""
    if status & 255 != 1 or function not in C_PARAMETERS:
        return status
    position = next(
        (i + 1 for i, aliases in enumerate(C_PARAMETERS[function]) if field in aliases.split()),
        0,
    )
    return (position << 8) | (status & 255)


def encoded(function: str, value: Dyn) -> list[int]:
    """Turn a package result into the result slots of the transcript."""
    if function in RESULTS:
        return RESULTS[function](value)
    if isinstance(value, float):
        return [slot_of(value)]
    if isinstance(value, str):
        return [number(b) for b in value.encode("utf-8")]
    return [slot_of(value.value), number(value.index)]


def package_name(function: str, kind: str) -> str:
    """Name the package function: `class_` for class, the `_f32` twin for f32 lines."""
    name = "class_" if function == "class" else function
    if kind != "f32" or function == "parse_f32":
        return name
    return "parse_f32" if function == "parse_f64" else name.rstrip("_") + "_f32"


@cache
def backend(layer: str) -> Dyn:
    """Return the pyo3 module, or a namespace of the ctypes layer functions and VerifyError."""
    if layer == "ctypes":
        functions = importlib.import_module("pyrmathverify._functions")
        errors = importlib.import_module("pyrmathverify._errors")
        calls = {n: functions.factory(n, p) for n, p in functions.FUNCTIONS.items()}
        return SimpleNamespace(**calls, VerifyError=errors.VerifyError)
    try:
        return importlib.import_module("pyrmathverify._native_pyo3")
    except ImportError:
        if os.environ.get(REQUIRE_PYO3):
            pytest.fail(f"{REQUIRE_PYO3} is set and pyrmathverify._native_pyo3 does not import")
        pytest.skip("pyrmathverify._native_pyo3 is not built")


@cache
def names() -> list[str]:
    """Read the function names, in number order, from the Rust core declaration."""
    source = (ROOT / "wasm/src/lib.rs").read_text()
    block = source.split("FUNCTION_NAMES", 1)[1].split("];", 1)[0]
    return re.findall(r'c"([a-z0-9_]+)"', block)


@cache
def transcript() -> tuple[list[list[str]], int]:
    """Return the `R` lines and the `END` count; fail when the variable is unset."""
    path = os.environ.get(VARIABLE)
    if not path:
        pytest.fail(f"{VARIABLE} is unset: set it to the fixture_results.tsv of the Rust core")
    lines = Path(path).read_text().splitlines()
    rows = [line.split("\t") for line in lines if line.startswith("R\t")]
    ends = [int(line.split()[1]) for line in lines if line.startswith("END ")]
    if len(ends) != 1:
        pytest.fail(f"{VARIABLE} file has {len(ends)} END lines")
    return rows, ends[0]


def differences(row: list[str], api: Dyn) -> str | None:
    """Replay one `R` line through the package; return a description of a difference."""
    _, kind, number, case, arguments, results, status, field = row
    function = names()[int(number)]
    slots = [int(s, 16) for s in arguments.split(",")] if arguments != "-" else []
    expected = [int(s, 16) for s in results.split(",")] if results != "-" else []
    call = getattr(api, package_name(function, kind))
    args = ARGUMENTS[function](slots)
    if function == "read_file":
        args = (str(ROOT / args[0]) if not Path(args[0]).is_absolute() else args[0],)
    chunks: list[bytes] = []
    if function in {"write_summary", "write_markdown"}:
        args = (chunks.append, *args)
    try:
        value = call(*args)
        if function in {"write_summary", "write_markdown"}:
            value = b"".join(chunks).decode("utf-8")
        got, code, error_kind, name = encoded(function, value), 0, 0, "-"
    except api.VerifyError as error:
        got, code, error_kind, name = [], error.status, error.kind, error.name or "-"
    expected_status = c_status(function, int(status), field)
    if (code, error_kind, name, got) == (expected_status, expected_status & 255, field, expected):
        return None
    return (
        f"{case} {kind} {function}: got {code} kind={error_kind} {name} {got}, "
        f"line {expected_status} {field} {expected}"
    )


@pytest.mark.parametrize("layer", BACKENDS)
def test_fixture_rows_replay(layer: str) -> None:
    """Given the transcript, when each row is replayed, then status, bits and detail agree."""
    api = backend(layer)
    rows, _ = transcript()
    found = [
        d for row in rows if names()[int(row[2])] not in UNBOUND for d in [differences(row, api)]
    ]
    bad = [d for d in found if d]
    if bad:
        pytest.fail(f"{len(bad)} differences; first ten:\n" + "\n".join(bad[:10]))


@pytest.mark.parametrize("layer", BACKENDS)
def test_f64_and_f32_lines_replay(layer: str) -> None:
    """Given the transcript, when the layer replays it, then both f64 and f32 lines pass."""
    api = backend(layer)
    rows = [row for row in transcript()[0] if names()[int(row[2])] not in UNBOUND]
    for kind in ("f64", "f32"):
        lines = [row for row in rows if row[1] == kind]
        if not lines:
            pytest.fail(f"the transcript has no {kind} lines")
        bad = [d for row in lines if (d := differences(row, api))]
        if bad:
            pytest.fail(f"{kind}: {len(bad)} differences; first: {bad[0]}")


def test_every_function_covered() -> None:
    """Given the file, then every function is bound or listed, and the R count equals END."""
    rows, end = transcript()
    missing = [n for n in names() if n not in ARGUMENTS and n not in UNBOUND]
    if missing:
        pytest.fail(f"functions without a table entry: {missing}")
    if len(rows) != end:
        pytest.fail(f"R count {len(rows)} != END {end}")
    skipped = sum(names()[int(row[2])] in UNBOUND for row in rows)
    if skipped != SKIPPED_ROWS:
        pytest.fail(f"skipped rows {skipped} != {SKIPPED_ROWS}")
    translated = sum(
        c_status(names()[int(row[2])], int(row[6]), row[7]) != int(row[6])
        for row in rows
        if names()[int(row[2])] not in UNBOUND
    )
    if translated != TRANSLATED_ROWS:
        pytest.fail(f"translated rows {translated} != {TRANSLATED_ROWS}")


@pytest.mark.parametrize(
    ("function", "status", "field", "expected"),
    [
        ("check", 1, "abs", 257),
        ("first_passing", 513, "expected", 769),
        ("growth_fit", 513, "errors", 769),
        ("write_summary", 1, "axis", 769),
        ("write_markdown", 1, "lo", 1281),
        ("check", 1, "unknown", 1),
        ("growth_fit", 2, "-", 2),
        ("parse_table", 3, "-", 3),
        ("read_file", 4, "-", 4),
        ("check", 0, "-", 0),
    ],
)
def test_c_status_translation(function: str, status: int, field: str, expected: int) -> None:
    """Given logical status, when translated, then C aliases, lengths and kinds are kept."""
    actual = c_status(function, status, field)
    if actual != expected:
        pytest.fail(f"C status {actual} != {expected}")
