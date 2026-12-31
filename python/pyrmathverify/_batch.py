# Copyright (c) 2026 Kevin J. Rice
"""Table calls over caller-owned double buffers, shared by both Python backends."""

from __future__ import annotations

import ctypes as c
import sys
from typing import TYPE_CHECKING

from ._errors import ERRORS
from ._native import LIB, TYPES

if TYPE_CHECKING:
    from ._functions import Dyn

ERROR_TYPES = ERRORS


def _view(value: Dyn, *, writable: bool = False) -> memoryview[Dyn]:
    """Validate a one-dimensional native-double buffer before calling C."""
    view = memoryview(value)
    endian = "<" if sys.byteorder == "little" else ">"
    if (
        view.ndim != 1
        or view.itemsize != c.sizeof(c.c_double)
        or view.format
        not in {
            "d",
            "@d",
            "=d",
            endian + "d",
        }
    ):
        msg = "expected a one-dimensional native-double buffer"
        raise TypeError(msg)
    if writable and view.readonly:
        msg = "output buffer must be writable"
        raise TypeError(msg)
    if writable and view.c_contiguous:
        return view.cast("B").cast("d")
    if writable and view.format != "d":
        msg = "strided output must use native d format"
        raise TypeError(msg)
    return view


def _run(name: str, inputs: tuple[Dyn, ...], output: Dyn) -> None:
    """Copy buffers once, invoke one C batch call, then write all results back."""
    views = [_view(value) for value in inputs]
    target = _view(output, writable=True)
    # Copies permit read-only, strided and unaligned inputs and overlapping Python buffers.
    arguments = []
    for view in views:
        storage = (c.c_double * max(1, len(view)))()
        if view.nbytes:
            c.memmove(storage, view.tobytes(), view.nbytes)
        arguments.extend((storage, len(view)))
    result = (c.c_double * max(1, len(target)))()
    detail = TYPES["Detail"]()
    code = getattr(LIB, "rm_verify_" + name)(*arguments, result, len(target), c.byref(detail))
    # Length errors make no writes, including when Python input and output overlap.
    if not code or detail.set & 4:
        for index, value in enumerate(result[: len(target)]):
            target[index] = value
    if code:
        original = ERRORS[min((code & 255) - 1, len(ERRORS) - 1)](code, detail)
        if ERROR_TYPES is ERRORS:
            raise original
        error = ERROR_TYPES[min((code & 255) - 1, len(ERROR_TYPES) - 1)](str(original))
        for field, value in vars(original).items():
            setattr(error, field, value)
        raise error


def abs_error_batch(expected: Dyn, got: Dyn, output: Dyn) -> None:
    """Call C abs_error_batch; raise VerifyError on failure."""
    _run("abs_error_batch", (expected, got), output)


def rel_error_batch(expected: Dyn, got: Dyn, output: Dyn) -> None:
    """Call C rel_error_batch; raise VerifyError on failure."""
    _run("rel_error_batch", (expected, got), output)


def ulp_size_batch(x: Dyn, output: Dyn) -> None:
    """Call C ulp_size_batch; raise VerifyError on failure."""
    _run("ulp_size_batch", (x,), output)


def ulp_error_batch(oracle: Dyn, got: Dyn, output: Dyn) -> None:
    """Call C ulp_error_batch; raise VerifyError on failure."""
    _run("ulp_error_batch", (oracle, got), output)


def signed_ulp_error_batch(oracle: Dyn, got: Dyn, output: Dyn) -> None:
    """Call C signed_ulp_error_batch; raise VerifyError on failure."""
    _run("signed_ulp_error_batch", (oracle, got), output)


CALLS = (abs_error_batch, rel_error_batch, ulp_size_batch, ulp_error_batch, signed_ulp_error_batch)
