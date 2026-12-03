#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the C library, the table, tolerance, score, report and vector bindings keep core bits."""

import hashlib
import struct
from pathlib import Path

import pytest
import ricemath_verify as verify

NAN = float("nan")
# Expected values are bit patterns (hex) from one run of the Rust core functions on the same
# inputs; f32 values are the single precision bit patterns. Floats are compared by bits.
EXP, GOT = [3.0, 4.0], [3.0, 4.5]
EXP3, GOT3 = [1.0, 2.0, 2.0], [1.5, 2.0, 2.5]
TIERS = [verify.Tolerance(1), verify.Tolerance(0, abs=0.25), verify.Tolerance(0, abs=1.0)]
CASES = tuple(
    verify.Case(i, x, 1.0, g) for i, (x, g) in enumerate([(0.1, 1.0), (0.5, 1.2), (0.9, 1.9)])
)
SCORE = verify.Score(tuple(TIERS), 0, 0.0, 1.0, CASES)

# (function, arguments, f64 expected, f32 expected); a float is a bit pattern as an integer.
ROWS = [
    ("min_abs", (1.0, 1.5), 0x3FE0000000000000, 0x3F000000),
    ("min_abs", (3.0, 2.9), 0x3FB99999999999A0, 0x3DCCCCC0),
    ("min_rel", (1.0, 1.5), 0x3FE0000000000000, 0x3F000000),
    ("min_rel", (3.0, 2.9), 0x3FA1111111111115, 0x3D088880),
    ("check", (TIERS[1], 1.0, 1.2), True, True),
    ("check", (TIERS[1], 1.0, 1.9), False, False),
    ("first_passing", (TIERS, 1.0, 1.2), 1, 1),
    ("first_passing", (TIERS, 1.0, 1.9), 2, 2),
    ("first_passing", (TIERS, 1.0, 9.0), None, None),
    (
        "growth_fit",
        ([1.0, 2.0, 4.0, 8.0], [1.0, 2.0, 4.0, 8.0]),
        (0x3FF0000000000000, 0),
        (0x3F800000, 0),
    ),
    (
        "growth_fit",
        ([1.0, 2.0, 4.0, 8.0], [1.0, 4.0, 16.0, 64.0]),
        (0x4000000000000000, 0),
        (0x40000000, 0),
    ),
    ("l2_norm", (EXP,), 0x4014000000000000, 0x40A00000),
    ("l2_norm", (EXP3,), 0x4008000000000000, 0x40400000),
    ("l1_norm", (EXP,), 0x401C000000000000, 0x40E00000),
    ("l1_norm", (EXP3,), 0x4014000000000000, 0x40A00000),
    ("rel_l2_error", (EXP, GOT), 0x3FB999999999999A, 0x3DCCCCCD),
    ("rel_l2_error", (EXP3, GOT3), 0x3FCE2B7DDDFEFA67, 0x3E715BEF),
    ("rel_max_error", (EXP, GOT), 0x3FC0000000000000, 0x3E000000),
    ("rel_max_error", (EXP3, GOT3), 0x3FD0000000000000, 0x3E800000),
    ("rel_l1_error", (EXP, GOT), 0x3FB2492492492492, 0x3D924925),
    ("rel_l1_error", (EXP3, GOT3), 0x3FC999999999999A, 0x3E4CCCCD),
    ("max_abs_error", (EXP, GOT), (0x3FE0000000000000, 1), (0x3F000000, 1)),
    ("max_abs_error", (EXP3, GOT3), (0x3FE0000000000000, 0), (0x3F000000, 0)),
    ("max_ulp_distance", (EXP, GOT), (562949953421312, 1), (1048576, 1)),
    ("max_ulp_distance", (EXP3, GOT3), (2251799813685248, 0), (4194304, 0)),
    ("parse_table", ("a\tb\n1\t2\n3\t4\n",), (2, 2), (2, 2)),
    ("parse_table", ("a\n1\n2\n",), (1, 2), (1, 2)),
    ("parse_table", ("x\ty\tz\n1\t2\t3\n",), (3, 1), (3, 1)),
]
# Rust core output of the summary and the markdown report for SCORE: (length, sha256 prefix).
TEXTS = [
    ("write_summary", (), (150, "29c4c9a65c94dd2f"), (133, "e43b56a9610f816d")),
    ("write_markdown", ("T",), (602, "03982a44db621742"), (593, "bc00c3bdd8fcf4d3")),
]


def bits(value: object, suffix: str) -> object:
    """Turn floats into their bit patterns; keep integers, booleans and None."""
    if isinstance(value, float):
        fmt = "<f" if suffix else "<d"
        return int.from_bytes(struct.pack(fmt, value), "little")
    if hasattr(value, "__dataclass_fields__"):
        return tuple(bits(getattr(value, name), suffix) for name in value.__dataclass_fields__)
    return value


def equal(got: object, expected: object) -> None:
    """Fail with both values."""
    if got != expected:
        pytest.fail(f"{got!r} != {expected!r}")


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(("name", "args", "wide", "narrow"), ROWS)
def test_core_bits(
    name: str,
    args: tuple[object, ...],
    wide: object,
    narrow: object,
    suffix: str,
) -> None:
    """Given core inputs, when Python calls C, then the result has the Rust core bits."""
    got = getattr(verify, name + suffix)(*args)
    expected = narrow if suffix else wide
    if name == "parse_table":
        equal((got.columns, got.records), expected)
    else:
        equal(bits(got, suffix), expected)


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(("name", "extra", "wide", "narrow"), TEXTS)
def test_streamed_text(
    name: str,
    extra: tuple[str, ...],
    wide: tuple,
    narrow: tuple,
    suffix: str,
) -> None:
    """Given a score, when the writer streams text, then bytes and count match the Rust core."""
    chunks: list[bytes] = []
    count = getattr(verify, name + suffix)(chunks.append, *extra, SCORE)
    text = b"".join(chunks)
    expected = narrow if suffix else wide
    equal(
        (count, len(text), hashlib.sha256(text).hexdigest()[:16]),
        (expected[0], expected[0], expected[1]),
    )


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_read_file(tmp_path: Path, suffix: str) -> None:
    """Given two files, when read_file runs, then the text of each comes back."""
    for index, text in enumerate(["a\tb\n1\t2\n", "x\né\n"]):
        path = tmp_path / f"t{index}.tsv"
        path.write_text(text, encoding="utf-8")
        equal(getattr(verify, "read_file" + suffix)(str(path)), text)


BAD = TIERS[:1] * 3
ERRORS = [
    ("parse_table", ("",), verify.FormatError, 3, "", "missing column line", None),
    ("read_file", ("/nonexistent/x",), verify.IoError, 4, "", "the file could not be read", None),
    ("min_abs", (NAN, 1.0), verify.InvalidInputError, 257, "expected", "must be finite", 0),
    (
        "growth_fit",
        ([1.0], [1.0]),
        verify.InvalidInputError,
        257,
        "sizes",
        "need at least two finite positive sizes",
        0,
    ),
    (
        "write_markdown",
        (print, "T", verify.Score(tuple(BAD), 2, 0.0, 1.0)),
        verify.InvalidInputError,
        1281,
        "axis",
        "unknown axis kind",
        4,
    ),
    ("l2_norm", ([NAN],), verify.InvalidInputError, 257, "x", "must be finite", 0),
    (
        "rel_l2_error",
        ([1.0, 2.0], [1.0]),
        verify.InvalidInputError,
        769,
        "got",
        "must have the length of expected",
        2,
    ),
]


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("case", ERRORS)
def test_error_detail(case: tuple, suffix: str) -> None:
    """Given an error input, when a function runs, then the class and C detail come back."""
    name, args, error, status, field, reason, position = case
    with pytest.raises(error) as caught:
        getattr(verify, name + suffix)(*args)
    got = caught.value
    equal((got.status, got.name, got.reason, got.position), (status, field, reason, position))
