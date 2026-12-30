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
from gil_probe import compare

PROBE = Path(__file__).with_name("gil_probe.py")
FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_fresh_process_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is the same."""
    folder = str(Path(pyrmathverify.__file__).resolve().parent.parent)
    env = {**os.environ, "PYTHONPATH": folder}
    done = subprocess.run(
        [sys.executable, str(PROBE)], capture_output=True, text=True, env=env, check=False
    )
    assert done.returncode == 0, f"probe failed: {done.stderr}"
    state = json.loads(done.stdout)
    assert compare(state["before"], state["after"], FREE_THREADED) == ""
    if FREE_THREADED:
        assert state == {"before": False, "after": False}


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then a fault is named."""
    assert compare(False, True, False) != ""
    assert compare(True, False, False) != ""
    assert compare(True, True, True) != ""
    assert compare(False, False, True) == ""
    assert compare(True, True, False) == ""
