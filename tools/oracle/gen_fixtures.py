"""Write tests/fixtures/exact.tsv, values.tsv, fft.tsv and MANIFEST of ricemath-verify.

Run from the repository root: nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date D.
Route O and route S come from formulas.py (exact integers and fractions) and fft.py (mpmath);
the generator stops when they differ. Route X: the Python standard library (math.ulp,
math.nextafter, float, repr) and numpy (spacing, nextafter, float32 and float64 arithmetic,
linalg.norm), called for values. The FFT fixtures are input data of the report harness
tools/verify/harness.py.
"""

from __future__ import annotations

import argparse
import hashlib
import math
import pathlib
import platform
import random
import re
import sys
import warnings
from fractions import Fraction
from importlib.metadata import version

import mpmath
import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import fft as ff
import formulas as fo
import solar

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
F64, F32 = fo.F64, fo.F32
NP = {"f64": np.float64, "f32": np.float32}


class FixtureRandom(random.Random):
    """The fixed-seed Mersenne Twister of the fixtures (not for secrets)."""


RNG = FixtureRandom(20261201)
K_MIN = 4


def esc(s: str) -> str:
    """Escape a text for one fixture field."""
    return s.replace("\\", "\\\\").replace("\t", "\\t").replace("\n", "\\n").replace("\r", "\\r")


def hb(v: fo.Val, t: fo.Kind) -> str:
    """Return the fixture text of a value: its bit pattern."""
    return fo.hexbits(fo.to_bits(v, t), t)


def val(bits: int, t: fo.Kind) -> fo.Val:
    """Return the exact value of a bit pattern."""
    return fo.from_bits(bits, t)


def of_float(x: float, t: fo.Kind) -> int:
    """Return the bit pattern of a Python float that is a value of the type."""
    return fo.bits_of_float(x, t)


def special_bits(t: fo.Kind) -> list[int]:
    """Return the bit patterns of the hard cases of the type."""
    sign = 1 << (t.bits - 1)
    fb = t.p - 1
    ones = ((1 << (t.bits - 1 - fb)) - 1) << fb
    one = of_float(1.0, t)
    pos = [
        0,
        1,
        2,
        (1 << fb) - 1,
        1 << fb,
        (1 << fb) + 1,
        one,
        one + 1,
        one - 1,
        ones - 1,
        ones,
        ones | 1 << (fb - 1),
        ones | 1,
        ones | 0xDEAD,
    ]
    return pos + [b | sign for b in pos]


def near_pairs(t: fo.Kind, count: int) -> list[tuple[int, int]]:
    """Return pairs of nearby values (a random value and a few steps away)."""
    fb = t.p - 1
    top = ((1 << (t.bits - 1 - fb)) - 1) << fb
    pairs = []
    for _ in range(count):
        a = RNG.randrange(0, top)
        b = min(max(a + RNG.randint(-40, 40), 0), top - 1)
        sa = RNG.random() < 0.3
        sb = sa if RNG.random() < 0.8 else not sa
        sign = 1 << (t.bits - 1)
        pairs.append((a | (sign if sa else 0), b | (sign if sb else 0)))
    return pairs


def wide_pairs(t: fo.Kind, count: int) -> list[tuple[int, int]]:
    """Return pairs of random finite values of any size and sign."""
    fb = t.p - 1
    top = ((1 << (t.bits - 1 - fb)) - 1) << fb
    sign = 1 << (t.bits - 1)
    return [
        (
            RNG.randrange(0, top) | (sign if RNG.random() < 0.5 else 0),
            RNG.randrange(0, top) | (sign if RNG.random() < 0.5 else 0),
        )
        for _ in range(count)
    ]


def close_pairs(t: fo.Kind, count: int) -> list[tuple[int, int]]:
    """Return pairs of moderate values that are close in value (relative 1e-3 to 1e-12)."""
    out = []
    np_t = NP[t.name]
    for _ in range(count):
        e = float(np_t(RNG.uniform(-1, 1) * 10.0 ** RNG.randint(-30, 30)))
        if e == 0.0:
            continue
        g = float(np_t(e * (1 + RNG.uniform(-1, 1) * 10.0 ** -RNG.randint(3, 12))))
        out.append((of_float(e, t), of_float(g, t)))
    return out


# ---------------------------------------------------------------------------------------------
# Route X helpers (numpy and the standard library)
# ---------------------------------------------------------------------------------------------


def np_value(bits: int, t: fo.Kind) -> np.floating:
    """Return the numpy scalar of a bit pattern."""
    if t is F64:
        return np.array([bits], dtype=np.uint64).view(np.float64)[0]
    return np.array([bits], dtype=np.uint32).view(np.float32)[0]


def np_bits(x: np.floating, t: fo.Kind) -> int:
    """Return the bit pattern of a numpy scalar."""
    if t is F64:
        return int(np.array([x], dtype=np.float64).view(np.uint64)[0])
    return int(np.array([x], dtype=np.float32).view(np.uint32)[0])


def x_steps(ab: int, bb: int, t: fo.Kind, limit: int = 64) -> str:
    """Route X of ulp_distance: the count of nextafter steps (math or numpy), up to limit."""
    a, b = np_value(ab, t), np_value(bb, t)
    if not (np.isfinite(a) and np.isfinite(b)):
        return "-"
    if t is F64:
        x, y = float(a), float(b)
        steps = 0
        while x != y and steps <= limit:
            x = math.nextafter(x, y)
            steps += 1
    else:
        x32, y32 = a, b
        steps = 0
        while x32 != y32 and steps <= limit:
            x32 = np.nextafter(x32, y32)
            steps += 1
    return str(steps) if steps <= limit else "-"


def x_class(bits: int, t: fo.Kind) -> str:
    """Route X of class: numpy isnan, isinf, signbit and finfo."""
    x = np_value(bits, t)
    if np.isnan(x):
        return "nan"
    s = "-" if np.signbit(x) else "+"
    if np.isinf(x):
        return s + "inf"
    if x == 0:
        return s + "zero"
    if abs(x) < np.finfo(NP[t.name]).smallest_normal:
        return s + "subnormal"
    return s + "normal"


# ---------------------------------------------------------------------------------------------
# The exact file
# ---------------------------------------------------------------------------------------------

ORDER = [
    "ulp_distance",
    "ulp_size",
    "class",
    "class_match",
    "abs_error",
    "check",
    "first_passing",
    "x_bin",
    "error_bin",
    "parse_table",
    "read_file",
    "parse_f64",
    "parse_f32",
    "parse_expect",
    "list",
    "write_repr_f64",
    "max_abs_error",
    "write_summary",
    "write_markdown",
]
ROWS_EXACT: list[tuple[str, str, str, str, str, str]] = []
ROWS_VALUES: list[tuple[str, str, str, str, str, str, str]] = []


def add_exact(fn: str, ty: str, args: str, *outcome: str) -> None:
    """Add one row to exact.tsv; outcome is the three texts err, value and x."""
    err, value, x = outcome
    ROWS_EXACT.append(
        (fn, ty, args, err or "-", esc(value) if not err else "-", esc(x) if not err else "-")
    )


def seed_exact(t: fo.Kind) -> None:
    """Add the rows of ulp_distance, ulp_size, class, class_match and abs_error."""
    sp = special_bits(t)
    seed_ulp_distance(t, sp)
    singles = sorted(
        set(sp + [a for a, _ in wide_pairs(t, 30)] + [a for a, _ in near_pairs(t, 10)])
    )
    seed_ulp_size(t, singles)
    seed_class(t, singles)
    seed_class_match(t, sp)
    seed_abs_error(t, sp)


def seed_ulp_distance(t: fo.Kind, sp: list[int]) -> None:
    """Add the rows of ulp_distance."""
    pairs = [(a, b) for a in sp for b in sp]
    pairs += near_pairs(t, 40) + wide_pairs(t, 20) + close_pairs(t, 20)
    for ab, bb in pairs:
        a, b = val(ab, t), val(bb, t)
        o = fo.ulp_distance_typed(a, b, t)
        s = fo.ulp_distance_s(ab, bb, t)
        if o != s:
            msg = f"ulp_distance O {o} != S {s}"
            raise SystemExit(msg)
        args = f"{fo.hexbits(ab, t)},{fo.hexbits(bb, t)}"
        x = x_steps(ab, bb, t) if o is not None and o <= 64 else "-"
        if x not in ("-", str(o)):
            msg = f"ulp_distance X {x} != {o}"
            raise SystemExit(msg)
        add_exact("ulp_distance", t.name, args, "", "none" if o is None else str(o), x)


def seed_ulp_size(t: fo.Kind, singles: list[int]) -> None:
    """Add the rows of ulp_size."""
    for xb in singles:
        v = val(xb, t)
        if not v.is_finite:
            add_exact("ulp_size", t.name, fo.hexbits(xb, t), "InvalidInput:x", "", "")
            continue
        o = fo.ulp_size_o(v, t)
        # Route S: the bit method of the crate stated in the stub doc, in Python integers.
        fb = t.p - 1
        field = (xb & ~(1 << (t.bits - 1))) >> fb
        sbits = 1 if field <= 1 else ((field - fb) << fb if field > fb else 1 << (field - 1))
        if fo.to_bits(o, t) != sbits:
            msg = "ulp_size O != S"
            raise SystemExit(msg)
        if t is F64:
            x = fo.hexbits(fo.bits_of_float(math.ulp(fo.native(v)), t), t)
        else:
            with np.errstate(all="ignore"):
                sp32 = np.spacing(np.float32(abs(np_value(xb, t))))
            x = fo.hexbits(np_bits(sp32, t), t) if np.isfinite(sp32) else "-"
        if x not in ("-", hb(o, t)):
            msg = f"ulp_size X {x} != {hb(o, t)}"
            raise SystemExit(msg)
        add_exact("ulp_size", t.name, fo.hexbits(xb, t), "", hb(o, t), x)


def seed_class(t: fo.Kind, singles: list[int]) -> None:
    """Add the rows of class."""
    for xb in singles:
        c = fo.class_of(val(xb, t), t)
        x = x_class(xb, t)
        if x != c:
            msg = f"class X {x} != {c}"
            raise SystemExit(msg)
        add_exact("class", t.name, fo.hexbits(xb, t), "", c, x)


def seed_class_match(t: fo.Kind, sp: list[int]) -> None:
    """Add the rows of class_match."""
    for ab, bb in [(a, b) for a in sp for b in sp] + close_pairs(t, 10):
        m = fo.class_match_o(val(ab, t), val(bb, t))
        ca, cb = x_class(ab, t), x_class(bb, t)
        if ca == "nan":
            xm = cb == "nan"
        elif ca.endswith(("inf", "zero")):
            xm = ca == cb
        else:
            xm = not (cb == "nan" or cb.endswith("inf"))
        if xm != m:
            msg = "class_match X differs"
            raise SystemExit(msg)
        args = f"{fo.hexbits(ab, t)},{fo.hexbits(bb, t)}"
        add_exact("class_match", t.name, args, "", str(m).lower(), str(xm).lower())


def seed_abs_error(t: fo.Kind, sp: list[int]) -> None:
    """Add the rows of abs_error."""
    abs_pairs = [(a, b) for a in sp[::2] for b in sp[::3]] + close_pairs(t, 20) + wide_pairs(t, 10)
    big = of_float(float(np.finfo(NP[t.name]).max), t)
    abs_pairs += [(big, big | 1 << (t.bits - 1)), (big, big - 7), (1, (1 << (t.bits - 1)) | 1)]
    for ab, bb in abs_pairs:
        e, g = val(ab, t), val(bb, t)
        err, o = fo.abs_error_o(e, g, t)
        args = f"{fo.hexbits(ab, t)},{fo.hexbits(bb, t)}"
        if err:
            add_exact("abs_error", t.name, args, err, "", "")
            continue
        with np.errstate(all="ignore"):
            xv = np.abs(np_value(bb, t) - np_value(ab, t))
        x = fo.hexbits(np_bits(xv, t), t)
        if x != hb(o, t):
            msg = "abs_error X differs"
            raise SystemExit(msg)
        # Route S: mpmath at the precision of the type (no exponent limit; checked range).
        with mpmath.workprec(t.p):
            sv = abs(mpmath.mpf(e.value()) - mpmath.mpf(g.value()))
        sv = ff.to_fraction(sv) if sv != 0 else Fraction(0)
        if sv >= Fraction(2) ** t.emin and sv != o.mag:
            msg = "abs_error S differs"
            raise SystemExit(msg)
        add_exact("abs_error", t.name, args, "", hb(o, t), x)


def rel_rows(t: fo.Kind) -> None:
    """Add the rows of rel_error to values.tsv."""
    sp = special_bits(t)
    big = of_float(float(np.finfo(NP[t.name]).max), t)
    sign = 1 << (t.bits - 1)
    pairs = close_pairs(t, 40) + wide_pairs(t, 15)
    pairs += [(a, b) for a in sp[::3] for b in sp[::4]]
    pairs += [(big, big | sign), (big, big - 3), (big | sign, big), (big, of_float(-1e30, t))]
    pairs += [(of_float(1e-30, t), of_float(1e30, t)), (1, 5), (5, 1), (of_float(4.0, t), 0)]
    for ab, bb in pairs:
        e, g = val(ab, t), val(bb, t)
        args = f"{fo.hexbits(ab, t)},{fo.hexbits(bb, t)}"
        err, exact = fo.rel_error_exact(e, g)
        if not err:
            mirror = f
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 48635 bytes)
