# Copyright (c) 2026 Kevin J. Rice
"""Assertions driven by the Rust number-form integration test."""

from fractions import Fraction

import pyrmathverify as v

assert v.abs_error(Fraction(1, 2), Fraction(3, 4)) == 0.25
assert v.abs_error_ratio(Fraction(1, 2), Fraction(3, 4)) == 0.25
for call in (
    lambda: v.abs_error(2**53 + 1, 0),
    lambda: v.abs_error(2**53 + 1, 0.0),
    lambda: v.abs_error(True, 0.0),
):
    try:
        call()
    except (TypeError, ValueError, ArithmeticError):
        pass
    else:
        raise AssertionError("lossy or boolean input accepted")
print("Python number forms: edges pass")
