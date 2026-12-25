#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the histogram reference table, the Python histogram functions agree with it."""

from pathlib import Path

import pyrmathverify as verify
import pytest

TABLE = Path(__file__).resolve().parents[2] / "tests" / "data" / "histogram_merge.tsv"
ERRORS = {"InvalidInput": verify.InvalidInputError}


def cases(text: str) -> list[tuple[float, int | None]]:
    """Read the case list `x:ulps,...`; `-` is empty and `none` is no distance."""
    if text == "-":
        return []
    out = []
    for item in text.split(","):
        x, ulps = item.split(":")
        out.append((float(x), None if ulps == "none" else int(ulps)))
    return out


def rows() -> list[list[str]]:
    """Return the data rows of the table, each split into its six columns."""
    lines = TABLE.read_text(encoding="utf-8").splitlines()
    return [
        line.split("\t") for line in lines if not line.startswith("#") and line[:8] != "function"
    ]


def run(suffix: str, row: list[str]) -> object:
    """Call the function of the row in the f64 or f32 form."""
    function, args, error = row[0], row[2], row[3]
    first, _, second = args.partition("|")
    axis = (0, 0.0, 4.0)
    if function == "merge_histograms":
        other = (0, 0.0, 4.0 if error == "-" else 8.0)
        return getattr(verify, function + suffix)(axis, cases(first), other, cases(second))
    if function == "histogram_total":
        return getattr(verify, function + suffix)(axis, cases(first))
    num, _, den = second.partition("/")
    return getattr(verify, function + suffix)(axis, cases(first), int(num), int(den))


def text(value: object) -> str:
    """Write a result as the table does."""
    if value is None:
        return "none"
    if isinstance(value, tuple):
        return ",".join(str(v) for v in value)
    return str(value)


ROW_COUNT = 38
ERROR_COUNT = 4


def check(condition: object, message: str) -> None:
    """Fail the test with the message when the condition is false."""
    if not condition:
        pytest.fail(message)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_rows_match_reference(suffix: str) -> None:
    """Given each table row, when Python calls the function, then value or error is the same."""
    table = rows()
    check(len(table) == ROW_COUNT, f"row count {len(table)}")
    failures = 0
    for row in table:
        if row[3] == "-":
            check(text(run(suffix, row)) == row[4], f"value differs: {row}")
        else:
            name, _, field = row[3].partition(":")
            with pytest.raises(ERRORS[name]) as caught:
                run(suffix, row)
            check(caught.value.name == field, f"field differs: {row}")
            failures += 1
    check(failures == ERROR_COUNT, f"error count {failures}")


def test_invalid_axis_kind_raises() -> None:
    """Given an unknown axis kind, when a function is called, then it raises InvalidInputError."""
    with pytest.raises(verify.InvalidInputError) as caught:
        verify.histogram_total((9, 0.0, 4.0), [])
    check(caught.value.name == "axis", "wrong field name")
    check(caught.value.position == 0, "wrong position")
