#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given fixture rows, four threads return the same bits as one thread, and the import keeps the GIL off."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest

# Fixture replay helpers.
from test_replay import UNBOUND, names, transcript
from test_threads import outcome

THREADS = 4
PROBE = (
    "import sys\n"
    "check = getattr(sys, '_is_gil_enabled', None)\n"
    "before = None if check is None else check()\n"
    "import pyrmathverify\n"
    "after = None if check is None else check()\n"
    "print(before, after)\n"
)


def test_four_threads_equal_one_thread_bits() -> None:
    """Given the bound rows, when four threads run them, then each result equals the serial result."""
    rows = [row for row in transcript()[0] if names()[int(row[2])] not in UNBOUND]
    if not rows:
        pytest.fail("no bound transcript rows")
    serial = [outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        concurrent = list(pool.map(outcome, rows))
    for row, expected, actual in zip(rows, serial, concurrent, strict=True):
        if actual != expected:
            pytest.fail(f"four-thread result differs: {row}")


def test_import_keeps_the_gil_off() -> None:
    """Given a Python with the GIL off, when pyrmathverify is imported, then the GIL stays off."""
    if getattr(sys, "_is_gil_enabled", None) is None:
        pytest.skip("sys._is_gil_enabled does not exist")
    run = subprocess.run(
        [sys.executable, "-X", "gil=0", "-c", PROBE],
        capture_output=True,
        text=True,
        check=False,
        timeout=50,
    )
    if run.returncode != 0:
        pytest.fail(f"probe failed: {run.stderr}")
    before, after = run.stdout.split()
    if before != "False":
        pytest.skip("this Python cannot turn the GIL off")
    if after != "False":
        pytest.fail(f"the GIL was off before the import and on after it: {run.stdout!r}")
