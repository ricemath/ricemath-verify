#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the fixture rows, the ctypes bin, expectation, list and writer calls agree with them."""

import struct
from pathlib import Path

import pyrmathverify as verify
import pytest

FIXTURE = Path(__file__).resolve().parents[2] / "tests" / "fixtures" / "exact.tsv"
NAMES = ("bin", "under", "over", "nan")
X_BIN_ROWS = 848
ERROR_BIN_ROWS = 98


def check(condition: object, message: str) -> None:
    """Fail the test with the message when the condition is false."""
    if not condition:
        pytest.fail(message)


def rows(function: str) -> list[list[str]]:
    """Return the fixture rows of one function, split into columns."""
    lines = FIXTURE.read_text(encoding="utf-8").splitlines()
    return [line.split("\t") for line in lines if line.startswith(function + "\t")]


def bits(text: str) -> float:
    """Read a float from its f64 bit pattern."""
    return struct.unpack(">d", int(text, 16).to_bytes(8, "big"))[0]


def test_x_bin_fixture_rows() -> None:
    """Given every x_bin fixture row, the call returns the fixture bin or error."""
    table = rows("x_bin")
    check(len(table) == X_BIN_ROWS, "row count")
    for row in table:
        kind, lo, hi, bins, x = row[2].split(",")
        axis = (int(kind == "log10"), bits(lo), bits(hi))
        if row[3] != "-":
            with pytest.raises(verify.VerifyError):
                verify.x_bin(axis, int(bins), bits(x))
            continue
        want = row[4]
        got = verify.x_bin(axis, int(bins), bits(x))
        text = f"bin:{got[1]}" if got[0] == 0 else NAMES[got[0]]
        check(text == want, f"differs: {row}")


def test_error_bin_fixture_rows() -> None:
    """Given every error_bin fixture row, the call returns the fixture bin or error."""
    table = rows("error_bin")
    check(len(table) == ERROR_BIN_ROWS, "row count")
    for row in table:
        bins, ulps = row[2].split(",")
        value = None if ulps == "none" else int(ulps)
        if row[3] != "-":
            with pytest.raises(verify.InvalidInputError):
                verify.error_bin(int(bins), value)
            continue
        check(str(verify.error_bin(int(bins), value)) == row[4], f"differs: {row}")


def test_write_repr_fixture_rows() -> None:
    """Given the write_repr_f64 rows, the bytes written are the fixture text."""
    for row in rows("write_repr_f64"):
        out: list[bytes] = []
        count = verify.write_repr_f64(out.append, bits(row[2]))
        check(b"".join(out).decode() == row[4], f"differs: {row}")
        check(count == len(row[4]), f"count differs: {row}")


def test_failing_writer_raises_io_error() -> None:
    """Given a failing writer callback, write_repr_f64 raises the Io error."""

    def fail(_data: bytes) -> None:
        raise OSError

    with pytest.raises(verify.IoError):
        verify.write_repr_f64(fail, 1.5)
    with pytest.raises(verify.IoError):
        verify.write_repr_f32(fail, 1.5)


def test_list_and_parse_expect() -> None:
    """Given a list text and expectation tokens, the calls return the pieces."""
    check(verify.list("a,b,c", ",") == ["a", "b", "c"], "list")
    with pytest.raises(verify.InvalidInputError):
        verify.list("a,,c", ",")
    check(verify.parse_expect("NoValue")[0] == 1, "NoValue")
    check(verify.parse_expect("InvalidInput:x")[:2] == (2, "x"), "InvalidInput")
