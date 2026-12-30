#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON."""

import json
import sys
from importlib import import_module


def compare(states: tuple[bool, bool], mode: str) -> str:
    """Return the fault in a (before, after) pair of GIL states, or an empty text.

    The mode is "free" for a free-threaded Python and "lock" for a Python with a lock.
    """
    before, after = states
    if mode == "free" and (before or after):
        return f"free-threaded Python: the GIL is on (before {before}, after {after})"
    if before != after:
        return f"the import changed the GIL (before {before}, after {after})"
    return ""


def main() -> None:
    """Read the GIL state, import the package, read it again."""
    check = getattr(sys, "_is_gil_enabled", lambda: True)
    before = check()
    import_module("pyrmathverify")
    sys.stdout.write(json.dumps({"before": before, "after": check()}) + "\n")


if __name__ == "__main__":
    main()
