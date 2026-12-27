# Copyright (c) 2026 Kevin J. Rice
"""Result and input classes shared by the ctypes layer and the pyo3 module; no library load."""

from dataclasses import make_dataclass
from enum import IntEnum


class LibraryNotFoundError(OSError):
    """Neither the explicit library path nor the repository build is available."""


class Class(IntEnum):
    """Floating-point class of a value: the same members and values as before, now written out."""

    Nan = 0
    NegInfinite = 1
    NegNormal = 2
    NegSubnormal = 3
    NegZero = 4
    PosZero = 5
    PosSubnormal = 6
    PosNormal = 7
    PosInfinite = 8


UlpMaximum = make_dataclass("UlpMaximum", [("value", float), ("index", int)], frozen=True)
AbsMaximum = make_dataclass("AbsMaximum", [("value", float), ("index", int)], frozen=True)
Growth = make_dataclass("Growth", [("exponent", float), ("intercept", float)], frozen=True)
Table = make_dataclass("Table", [("columns", int), ("header", int), ("records", int)], frozen=True)
Tolerance = make_dataclass(
    "Tolerance",
    [("kind", int), ("abs", float, 0.0), ("rel", float, 0.0), ("ulps", int, 0)],
    frozen=True,
)
Case = make_dataclass(
    "Case",
    [("index", int), ("input", float), ("expected", float), ("got", float)],
    frozen=True,
)
Score = make_dataclass(
    "Score",
    [("tiers", tuple), ("axis", int), ("lo", float), ("hi", float), ("cases", tuple, ())],
    frozen=True,
)
