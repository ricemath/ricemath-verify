# Copyright (c) 2026 Kevin J. Rice
"""Executable buffer checks invoked by capi/tests/batch.rs, without pytest."""

import ctypes
import math
import struct
from array import array

import pyrmathverify as verify


def check(condition: object) -> None:
    """Raise when a buffer contract fails, including under optimized Python."""
    if not condition:
        msg = "batch buffer contract failed"
        raise AssertionError(msg)


def check_batches() -> None:
    """Compare every call and length against its scalar definition."""
    for name in ("abs_error", "rel_error", "ulp_error", "signed_ulp_error", "ulp_size"):
        batch = getattr(verify, name + "_batch")
        scalar = getattr(verify, name)
        for length in (0, 1, 63, 64, 65, 200):
            expected = array("d", [1.0] * length)
            got = array("d", [1.25] * length)
            output = array("d", [-7.0] * length)
            inputs = (expected,) if name == "ulp_size" else (expected, got)
            batch(*inputs, output)
            want = scalar(1.0) if name == "ulp_size" else scalar(1.0, 1.25)
            check(output.tobytes() == struct.pack("d", want) * length)
        for bad in (math.nan, math.inf, -math.inf):
            output = array("d", [0.0] * 3)
            inputs = (array("d", [1.0, bad, 1.0]),)
            if name != "ulp_size":
                inputs += (array("d", [1.25] * 3),)
            try:
                batch(*inputs, output)
            except verify.InvalidInputError as error:
                failure_index = getattr(error, "index")
            else:
                msg = "expected the scalar input error"
                raise AssertionError(msg)
            check(failure_index == 1)
            check(math.isnan(output[1]))
            check(math.isfinite(output[0]))
            check(math.isfinite(output[2]))
        output = array("d", [-7.0] * 2)
        try:
            inputs = (
                (array("d", [1.0]),)
                if name == "ulp_size"
                else (array("d", [1.0]), array("d", [1.0]))
            )
            batch(*inputs, output)
        except verify.InvalidInputError as error:
            has_index = hasattr(error, "index")
        else:
            msg = "expected a length error"
            raise AssertionError(msg)
        check(not has_index)
        check(output.tobytes() == array("d", [-7.0] * 2).tobytes())


def check_buffer_forms() -> None:
    """Accept read-only, ctypes, strided and overlapping Python double buffers."""
    expected = memoryview(array("d", [1.0, 99.0, 2.0, 99.0]))[::2].toreadonly()
    got = (ctypes.c_double * 2)(2.0, 4.0)
    storage = array("d", [-7.0] * 4)
    output = memoryview(storage)[::2]
    verify.abs_error_batch(expected, got, output)
    check(storage.tobytes() == array("d", [1.0, -7.0, 2.0, -7.0]).tobytes())
    alias = array("d", [1.0, 2.0])
    verify.abs_error_batch(alias, got, alias)
    check(alias.tobytes() == array("d", [1.0, 2.0]).tobytes())
    for invalid in (array("f", [1.0, 2.0]), memoryview(alias).toreadonly()):
        try:
            verify.ulp_size_batch(alias, invalid)
        except TypeError:
            pass
        else:
            msg = "invalid output buffer was accepted"
            raise AssertionError(msg)


if __name__ == "__main__":
    check_batches()
    check_buffer_forms()
