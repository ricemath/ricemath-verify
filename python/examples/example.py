#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the C example's results through the Python bindings."""

import sys

import ricemath_verify as verify

sys.stdout.write(f"abs_error(1, 1.25) = {verify.abs_error(1.0, 1.25):.15g}\n")
distance = verify.ulp_distance(1.0, 1.0000000000000002)
sys.stdout.write(f"ulp_distance(1, 1 + eps) = {distance} present {int(distance is not None)}\n")
sys.stdout.write(f"l2_norm({{3, 4}}) = {verify.l2_norm([3.0, 4.0]):.15g}\n")
sys.stdout.write(f'parse_f64("2.5") = {verify.parse_f64("2.5"):.15g}\n')
sys.stdout.write(f"rel_error_f32(1, 1.1) = {verify.rel_error_f32(1.0, 1.1):.6g}\n")
try:
    verify.parse_f64("2.5x")
except verify.InvalidInputError as error:
    sys.stdout.write(
        f'parse_f64("2.5x") code {error.status} kind {error.kind} ({error.kind_name})\n',
    )
    sys.stdout.write(f'position {error.position} field "{error.name}" reason "{error.reason}"\n')
try:
    verify.max_abs_error([3.0, 4.0], [3.0, 4.0, 5.0])
except verify.InvalidInputError as error:
    sys.stdout.write(
        f"max_abs_error with 2 and 3 values: code {error.status} kind {error.kind_name} "
        f'position {error.position} field "{error.name}"\n',
    )
