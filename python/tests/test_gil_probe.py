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

ROOT = Path(__file__).resolve().parents[2]
MODE = "free" if sysconfig.get_config_var("Py_GIL_DISABLED") else "lock"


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
    assert done.returncode == 0, f"probe failed: {done.stderr}"
    state = json.loads(done.stdout)
    assert compare((state["before"], state["after"]), MODE) == ""
    if MODE == "free":
        assert state == {"before": False, "after": False}


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then a fault is named."""
    assert compare((False, True), "lock") != ""
    assert compare((True, False), "lock") != ""
    assert compare((True, True), "free") != ""
    assert compare((False, True), "free") != ""
    assert compare((False, False), "free") == ""
    assert compare((True, True), "lock") == ""
