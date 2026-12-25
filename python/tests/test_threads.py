#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given fixture arguments, eight threads return the same bits and errors as serial calls."""

from concurrent.futures import ThreadPoolExecutor
from itertools import chain
from pathlib import Path
from time import monotonic

import pytest

# Fixture replay helpers.
from tests.test_replay import (
    ARGUMENTS,
    ROOT,
    UNBOUND,
    encoded,
    names,
    package_name,
    transcript,
    verify,
)

LIMIT_SECONDS = 20.0


def outcome(row: list[str]) -> tuple:
    """Call one bound transcript row and capture its value bits or exception identity."""
    function = names()[int(row[2])]
    slots = [int(s, 16) for s in row[4].split(",")] if row[4] != "-" else []
    args = ARGUMENTS[function](slots)
    if function == "read_file":
        args = (str(ROOT / args[0]) if not Path(args[0]).is_absolute() else args[0],)
    chunks: list[bytes] = []
    writer = function in {"write_summary", "write_markdown"}
    if writer:
        args = (chunks.append, *args)
    try:
        value = getattr(verify, package_name(function, row[1]))(*args)
    except verify.VerifyError as error:
        return type(error), error.status, error.name
    if writer:
        return value, b"".join(chunks)
    return (encoded(function, value),)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when every bound row runs four times, then serial bits match in 20 s."""
    start = monotonic()
    rows = [row for row in transcript()[0] if names()[int(row[2])] not in UNBOUND]
    if not rows:
        pytest.fail("no bound transcript rows")
    serial = [outcome(row) for row in rows]
    # The C library has no state; each call owns its detail struct, and ctypes releases the GIL.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for index, actual in enumerate(pool.map(outcome, chain.from_iterable([rows] * 4))):
            if actual != serial[index % len(rows)]:
                pytest.fail(f"concurrent result differs: {rows[index % len(rows)]}")
    elapsed = monotonic() - start
    if elapsed >= LIMIT_SECONDS:
        pytest.fail(f"thread test took {elapsed:.3f} s; limit {LIMIT_SECONDS} s")
