#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given a fresh process, the import of the package does not change the GIL state."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

import pyrmathverify
import pytest
from gil_probe import compare

ROOT = Path(__file__).resolve().parents[2]
MODE = "free" if sysconfig.get_config_var("Py_GIL_DISABLED") else "lock"


def equal(got: object, expected: object) -> None:
    """Fail with both values."""
    if got != expected:
        pytest.fail(f"{got!r} != {expected!r}")


def fault(text: str) -> None:
    """Fail when a comparison names no fault."""
    if not text:
        pytest.fail("a wrong pair was not found")


def test_fresh_process_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is the same."""
    folder = str(Path(pyrmathverify.__file__).resolve().parent.parent)
    env = {**os.environ, "PYTHONPATH": folder}
    done = subprocess.run(
        [sys.executable, "python/tests/gil_probe.py"],
        cwd=ROOT,
        env=env,
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )
    if done.returncode != 0:
        pytest.fail(f"probe failed: {done.stderr}")
    state = json.loads(done.stdout)
    equal(compare((state["before"], state["after"]), MODE), "")
    if MODE == "free":
        equal(state, {"before": False, "after": False})


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then a fault is named."""
    fault(compare((False, True), "lock"))
    fault(compare((True, False), "lock"))
    fault(compare((True, True), "free"))
    fault(compare((False, True), "free"))
    equal(compare((False, False), "free"), "")
    equal(compare((True, True), "lock"), "")
