#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Make python/pyo3/src/keep.rs from the C header, or check that the file is current.

Usage: gen_keep.py [--check]. The list holds a pointer to each exported C function, so the linker
keeps the exports in the pyo3 module file.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADER = ROOT / "capi/include/ricemath_verify.h"
TARGET = ROOT / "python/pyo3/src/keep.rs"


def exports() -> list[str]:
    """Return the exported function names in header order."""
    names = re.findall(r"\b(rm_verify_\w+)\s*\(", HEADER.read_text(encoding="utf-8"))
    return list(dict.fromkeys(names))


def render(names: list[str]) -> str:
    """Return the text of keep.rs."""
    items = "".join(f"    AtomicPtr::new(capi::{name} as *mut ()),\n" for name in names)
    return (
        "// Copyright (c) 2026 Kevin J. Rice\n"
        "//! Pointers to every exported C function, so the linker keeps them in the module file.\n"
        "//!\n"
        "//! Made by `tools/gen_keep.py` from the C header. Do not edit by hand.\n\n"
        "use core::sync::atomic::AtomicPtr;\n\n"
        "use ricemath_verify_capi as capi;\n\n"
        "/// One pointer for each exported C function.\n"
        "#[used]\n"
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(names)}] = [\n{items}];\n"
    )


def main() -> int:
    """Write the file, or with --check compare it."""
    text = render(exports())
    if "--check" in sys.argv[1:]:
        if not TARGET.is_file() or TARGET.read_text(encoding="utf-8") != text:
            print("gen_keep: python/pyo3/src/keep.rs is not current: run tools/gen_keep.py", file=sys.stderr)
            return 1
        return 0
    TARGET.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
