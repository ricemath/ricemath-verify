#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON."""

import json
import sys


def compare(before: bool, after: bool, free_threaded: bool) -> str:
    """Return the fault in a pair of GIL states, or an empty text."""
    if free_threaded and (before or after):
        return f"free-threaded Python: the GIL is on (before {before}, after {after})"
    if before != after:
        return f"the import changed the GIL (before {before}, after {after})"
    return ""


def main() -> None:
    """Read the GIL state, import the package, read it again."""
    before = sys._is_gil_enabled()  # noqa: SLF001
    import pyrmathverify  # noqa: F401, PLC0415

    after = sys._is_gil_enabled()  # noqa: SLF001
    print(json.dumps({"before": before, "after": after}))


if __name__ == "__main__":
    main()
