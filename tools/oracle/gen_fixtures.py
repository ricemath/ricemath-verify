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
            mirror = fo.rel_error_method(e, g, t)
            if not mirror.is_finite:
                err = "NoValue"
            elif exact > t.max:
                msg = "rel_error: exact above MAX but the method is finite"
                raise SystemExit(msg)
        if err:
            add_value("rel_error", t, args, err, None, 0, "-")
            continue
        o = float(exact)
        units = abs(mirror.mag - Fraction(o)) / (t.eps * Fraction(o)) if o else Fraction(0)
        if units > Fraction(K_MIN, 2):
            msg = f"rel_error mirror {float(units)} eps"
            raise SystemExit(msg)
        with np.errstate(all="ignore"):
            ev, gv = np.float64(np_value(ab, t)), np.float64(np_value(bb, t))
            xv = float(np.abs((gv - ev) / ev))
        x = repr(xv) if math.isfinite(xv) else "-"
        add_value("rel_error", t, args, "", o, K_MIN, x)


def add_value(fn: str, t: fo.Kind, args: str, err: str, *stat: float | str | None) -> None:
    """Add one row to values.tsv; stat is the three values o, k and x."""
    o, k, x = stat
    if err:
        ROWS_VALUES.append((fn, t.name, args, err, "-", "-", "-"))
    else:
        ROWS_VALUES.append((fn, t.name, args, "-", repr(o), str(k), str(x)))


# ---------------------------------------------------------------------------------------------
# Stub functions
# ---------------------------------------------------------------------------------------------


def tier_token(tier: tuple, t: fo.Kind) -> str:
    """Return the fixture token of a tolerance tier."""
    if tier[0] == "ulps":
        return f"ulps:{tier[1]}"
    return f"absrel:{hb(tier[1], t)}:{hb(tier[2], t)}"


def fv(x: float, t: fo.Kind) -> fo.Val:
    """Return the exact value of a Python float rounded to the type."""
    return val(of_float(float(NP[t.name](x)), t), t)


VERDICT_DIFF = {"f64": 0, "f32": 0}


def np_verdict(tier: tuple, e: fo.Val, g: fo.Val, t: fo.Kind) -> str:
    """Route X of tolerance::check: the stated float formula in numpy scalars."""
    nt = NP[t.name]
    with np.errstate(all="ignore"):
        ev, gv = nt(fo.native(e)), nt(fo.native(g))
        if not (np.isfinite(ev) and np.isfinite(gv)):
            return "-"
        if tier[0] == "ulps":
            return "-"
        ab, rl = nt(fo.native(tier[1])), nt(fo.native(tier[2]))
        bound = ab + rl * np.abs(ev)
        d = np.abs(gv - ev)
        return str(bool(d <= bound)).lower()


def tolerance_rows(t: fo.Kind) -> None:
    """Add the rows of tolerance::check and tolerance::first_passing."""
    z = fo.ZERO
    nz, nan, inf = fo.NEG_ZERO, fo.NAN, fo.INF
    eps = fv(float(np.finfo(NP[t.name]).eps), t)
    tiers = [
        ("absrel", fv(1e-12, t), fv(0.0, t)),
        ("absrel", z, fv(1e-6, t)),
        ("absrel", fv(1e-30, t), eps),
        ("absrel", z, z),
        ("absrel", fv(1e30, t), fv(1e30, t)),
        ("ulps", 0),
        ("ulps", 1),
        ("ulps", 4),
        ("ulps", 2**63),
    ]
    bad = [
        ("absrel", fv(-1e-9, t), z),
        ("absrel", nan, z),
        ("absrel", inf, z),
        ("absrel", z, fv(-1.0, t)),
        ("absrel", z, nan),
    ]
    cases: list[tuple[fo.Val, fo.Val]] = []
    for e_f in [1.0, -3.5, 1e-20, 2.5e10, 1e-310 if t is F64 else 1e-40]:
        e = fv(e_f, t)
        if e.mag == 0:
            continue
        for rel in [0.0, 1e-13, 1e-7, 1e-6, 1.1e-6, 1e-3]:
            g = fv(e_f * (1 + rel), t)
            cases.append((e, g))
        cases.append((e, fo.negate(e)))
        u = fo.ulp_of(e.mag, t)
        cases.extend((e, fo.Val(kind="num", neg=e.neg, mag=e.mag + k * u)) for k in [1, 2, 4, 5])
    # Borderline: got exactly at the bound of the relative tier 1e-6 (rounded).
    for e_f in [1.0, 3.0, 7.0e5]:
        e = fv(e_f, t)
        r = fv(1e-6, t).mag
        g = fo.round_to(e.mag + fo.round_to(r * e.mag, t).mag, t)
        cases.append((e, g))
        cases.append((e, fo.num(g.mag + fo.ulp_of(g.mag, t))))
    cases += [(z, z), (z, nz), (z, fv(1e-13, t)), (z, fv(1e-40 if t is F32 else 1e-300, t))]
    cases += [(nan, nan), (nan, z), (inf, inf), (inf, fv(1.0, t)), (fv(1.0, t), inf)]
    big = fv(float(np.finfo(NP[t.name]).max), t)
    cases += [(big, fo.negate(big)), (big, big)]
    for tier in tiers:
        for e, g in cases:
            emit_check(tier, e, g, t)
    for tier in bad:
        emit_check(tier, fv(1.0, t), fv(1.0, t), t)
    lists = [
        [("ulps", 0), ("ulps", 4), ("absrel", fv(1e-12, t), fv(1e-6, t))],
        [("absrel", z, fv(1e-6, t)), ("ulps", 1)],
        [("ulps", 1), ("absrel", z, fv(1e-6, t))],
        [("absrel", z, z)],
        [("absrel", fv(-1.0, t), z), ("ulps", 1)],
    ]
    for tl in lists:
        for e, g in cases[::3]:
            err, idx = fo.tolerance_tier(tl, e, g, t)
            args = ",".join([tier_token(x, t) for x in tl] + [hb(e, t), hb(g, t)])
            add_exact("first_passing", t.name, args, err, "none" if idx is None else str(idx), "-")


def emit_check(tier: tuple, e: fo.Val, g: fo.Val, t: fo.Kind) -> None:
    """Add one row of tolerance::check."""
    err, ok, exact = fo.tolerance_check(tier, e, g, t)
    args = f"{tier_token(tier, t)},{hb(e, t)},{hb(g, t)}"
    if err:
        add_exact("check", t.name, args, err, "", "")
        return
    if ok != exact:
        VERDICT_DIFF[t.name] += 1
    x = np_verdict(tier, e, g, t)
    if x not in ("-", str(ok).lower()):
        msg = f"check X {x} != {ok} for {args}"
        raise SystemExit(msg)
    add_exact("check", t.name, args, "", str(ok).lower(), x)


LOG_SKIPPED = [0]


def x_bin_model(kind: str, lo: fo.Val, hi: fo.Val, bins: int, x: fo.Val) -> tuple[str, str]:
    """Route O of histogram::x_bin: the stated float formula (linear) or 50 digits (log10)."""
    err = x_bin_invalid(kind, lo, hi, bins)
    if err:
        return err, ""
    outside = x_bin_outside(lo, hi, x)
    if outside:
        return "", outside
    i = x_bin_index(kind, lo, hi, bins, x)
    if i is None:
        return "skip", ""
    return "", f"bin:{min(max(i, 0), bins - 1)}"


def x_bin_invalid(kind: str, lo: fo.Val, hi: fo.Val, bins: int) -> str:
    """Return the InvalidInput text of a bad axis of x_bin, or an empty text."""
    if not lo.is_finite or (kind == "log10" and (lo.neg or lo.mag == 0)):
        return "InvalidInput:lo"
    if not hi.is_finite or hi.value() <= lo.value():
        return "InvalidInput:hi"
    if kind == "linear" and not fo.round_to(hi.value() - lo.value(), F64).is_finite:
        return "InvalidInput:hi"
    if bins < 1 or bins > 65536:
        return "InvalidInput:bins"
    return ""


def x_bin_outside(lo: fo.Val, hi: fo.Val, x: fo.Val) -> str:
    """Return nan, under or over for a value outside the bins, or an empty text."""
    if x.kind == "nan":
        return "nan"
    if x.kind == "inf":
        return "under" if x.neg else "over"
    if x.value() < lo.value():
        return "under"
    if x.value() > hi.value():
        return "over"
    return ""


def x_bin_index(kind: str, lo: fo.Val, hi: fo.Val, bins: int, x: fo.Val) -> int | None:
    """Return the unclamped bin index, or None for a log10 value too near a bin edge."""
    t = F64
    if kind == "linear":
        num = fo.round_to(x.value() - lo.value(), t).mag
        den = fo.round_to(hi.value() - lo.value(), t).mag
        tt = fo.round_to(num / den, t).mag
        i = math.floor(fo.round_to(tt * bins, t).mag)
    else:
        with mpmath.workdps(50):
            tt = (mpmath.log10(mpmath.mpf(x.mag)) - mpmath.log10(mpmath.mpf(lo.mag))) / (
                mpmath.log10(mpmath.mpf(hi.mag)) - mpmath.log10(mpmath.mpf(lo.mag))
            )
            y = tt * bins
            near = abs(y - mpmath.nint(y)) < mpmath.mpf(10) ** -9 and 0 < y < bins
            if near:
                return None
            i = int(mpmath.floor(y))
    return i


def histogram_rows() -> None:
    """Add the rows of histogram::x_bin and histogram::error_bin."""
    t = F64
    axes = [
        ("linear", 0.0, 1.0),
        ("linear", -1.0, 3.0),
        ("linear", -1e300, 1e300),
        ("linear", 0.1, 0.7),
        ("log10", 1e-3, 1e3),
        ("log10", 1.0, 2.0),
        ("log10", 5e-324, 1e308),
    ]
    xs = [
        0.0,
        -0.0,
        0.25,
        0.5,
        0.75,
        1.0,
        0.999999,
        1e-300,
        -1e-300,
        2.0,
        3.0,
        0.1,
        0.7,
        0.4,
        1e-3,
        1e3,
        31.6,
        0.0316,
        999.9,
        1.5,
        1.999,
        1e300,
        -1e300,
        5e-324,
        1e308,
    ]
    for _ in range(6):
        xs.append(RNG.uniform(-2, 3))
        xs.append(10.0 ** RNG.uniform(-4, 4))
    xs += [math.nan, math.inf, -math.inf]
    for kind, lo_f, hi_f in axes:
        for bins in [1, 4, 10]:
            for x_f in xs:
                emit_x_bin(kind, lo_f, hi_f, bins, x_f)
    for kind, lo_f, hi_f, bins in [
        ("linear", 1.0, 1.0, 4),
        ("linear", 2.0, 1.0, 4),
        ("linear", math.nan, 1.0, 4),
        ("linear", 0.0, math.inf, 4),
        ("linear", -1.7e308, 1.7e308, 4),
        ("log10", 0.0, 1.0, 4),
        ("log10", -1.0, 1.0, 4),
        ("linear", 0.0, 1.0, 0),
        ("linear", 0.0, 1.0, 65537),
        ("log10", 1.0, 10.0, 65536),
    ]:
        emit_x_bin(kind, lo_f, hi_f, bins, 0.5)
    with np.errstate(all="ignore"):
        for bins in [2, 3, 8, 16, 34, 66, 67]:
            for d in [None, 0, 1, 2, 3, 4, 7, 8, 1000, 2**31, 2**52 - 1, 2**52, 2**63, 2**64 - 1]:
                err, b = fo.error_bin(bins, d)
                args = f"{bins},{'none' if d is None else d}"
                if err:
                    add_exact("error_bin", "-", args, err, "", "")
                    continue
                x = "-"
                if d is not None and d < 2**53:
                    x = str(0 if d == 0 else min(math.frexp(float(d))[1], bins - 2))
                add_exact("error_bin", "-", args, "", str(b), x)
    _ = t


def emit_x_bin(kind: str, lo_f: float, hi_f: float, bins: int, x_f: float) -> None:
    """Add one row of histogram::x_bin."""
    t = F64
    lo, hi, x = fv(lo_f, t), fv(hi_f, t), fv(x_f, t)
    err, value = x_bin_model(kind, lo, hi, bins, x)
    if err == "skip":
        LOG_SKIPPED[0] += 1
        return
    args = f"{kind},{hb(lo, t)},{hb(hi, t)},{bins},{hb(x, t)}"
    if err:
        add_exact("x_bin", "-", args, err, "", "")
        return
    xx = "-"
    if value.startswith("bin:"):
        with np.errstate(all="ignore"):
            if kind == "linear":
                tt = (np.float64(x_f) - np.float64(lo_f)) / (np.float64(hi_f) - np.float64(lo_f))
            else:
                tt = (np.log10(x_f) - np.log10(lo_f)) / (np.log10(hi_f) - np.log10(lo_f))
            i = int(np.floor(tt * np.float64(bins)))
        xx = f"bin:{min(max(i, 0), bins - 1)}"
        if xx != value:
            msg = f"x_bin X {xx} != {value} ({args})"
            raise SystemExit(msg)
    add_exact("x_bin", "-", args, "", value, xx)


def fractional_rows(t: fo.Kind) -> None:
    """Add the rows of fractional::ulp_error to values.tsv."""
    pairs: list[tuple[fo.Val, fo.Val]] = []
    for _ in range(40):
        o = mpmath.mpf(RNG.uniform(-1, 1)) * mpmath.mpf(10) ** RNG.randint(-30, 30)
        ov = fo.round_to(ff.to_fraction(o), F64)
        gv = fo.round_to(ov.value() * (1 + Fraction(RNG.randint(-20, 20), 2 ** (t.p - 1))), t)
        pairs.append((ov, gv))
    tiny, top = fo.num(t.tiny), fo.num(t.max)
    pairs += [
        (fo.ZERO, fo.ZERO),
        (fo.ZERO, tiny),
        (tiny, fo.ZERO),
        (top, top),
        (top, fo.negate(top)),
        (fo.num(F64.max), fo.ZERO),
        (fo.NAN, fo.ZERO),
        (fo.ZERO, fo.INF),
        (fo.num(1 + Fraction(1, 2**52)), fo.num(Fraction(1))),
        (fo.ZERO, fo.num(Fraction(1))),
        (fo.num(t.tiny), fo.num(Fraction(2) ** -60)),
    ]
    for o, g in pairs:
        if g.is_finite and g.mag > t.max:
            continue
        args = f"{hb(o, F64)},{hb(g, t)}"
        err, exact = fo.ulp_error_exact(o, g, t)
        if not err and not fo.ulp_error_method(o, g).is_finite:
            err = "NoValue"
        if not err and fo.ulp_error_method(o, g).mag / fo.ulp_of(o.mag, t) > F64.max:
            err = "NoValue"
        if err:
            add_value("ulp_error", t, args, err, None, 0, "-")
            continue
        ov = float(exact)
        mirror = fo.ulp_error_method(o, g).mag / fo.ulp_of(o.mag, t)
        if ov and abs(mirror - Fraction(ov)) > Fraction(K_MIN, 2) * F64.eps * Fraction(ov):
            msg = "ulp_error mirror off"
            raise SystemExit(msg)
        x = "-"
        on, gn = fo.native(o), fo.native(g)
        if t is F64 and math.isfinite(gn - on):
            x = repr(abs(gn - on) / math.ulp(on))
        else:
            with np.errstate(all="ignore"):
                sp = float(np.spacing(np.float32(abs(on))))
            same = abs(on) == 0 or math.frexp(float(np.float32(abs(on))))[1] == math.frexp(on)[1]
            if math.isfinite(sp) and same and abs(on) >= 2.0**-126:
                x = repr(abs(gn - on) / sp)
        add_value("ulp_error", t, args, "", ov, K_MIN, x)


def vec_text(v: list[fo.Val], t: fo.Kind) -> str:
    """Return the fixture text of a vector: comma-separated bit patterns, '-' when empty."""
    return ",".join(hb(x, t) for x in v) if v else "-"


def random_vec(n: int, scale: float, t: fo.Kind) -> list[fo.Val]:
    """Return a random vector of the type."""
    return [fv(RNG.uniform(-1, 1) * scale, t) for _ in range(n)]


def vector_rows(t: fo.Kind) -> None:
    """Add the rows of l2_norm, rel_l2_error, rel_max_error and max_abs_error."""
    big = 1e300 if t is F64 else 1e36
    small = 1e-300 if t is F64 else 1e-36
    sub = 1e-310 if t is F64 else 1e-41
    vecs = [random_vec(n, s, t) for n in [1, 2, 3, 7, 64] for s in [1.0, big, small, sub]]
    vecs += [
        [fo.ZERO] * 3,
        [fv(3.0, t), fv(4.0, t)],
        [fv(big, t), fv(small, t)],
        [fo.num(t.max)] * 2,
        [],
    ]
    vecs += [[fv(1.0, t), fo.NAN]]
    for v in vecs:
        emit_l2(v, t)
    pairs: list[tuple[list[fo.Val], list[fo.Val]]] = []
    for v in vecs[:20]:
        g = [fo.round_to(x.value() * (1 + Fraction(RNG.randint(-99, 99), 10**9)), t) for x in v]
        pairs.append((v, g))
        g2 = [
            fo.round_to(x.value() + Fraction(RNG.randint(-5, 5)) * fo.ulp_of(x.mag, t), t)
            for x in v
        ]
        pairs.append((v, g2))
    mx = fo.num(t.max)
    pairs += [
        ([fo.ZERO, fo.ZERO], [fv(1.0, t), fo.ZERO]),
        ([fv(1.0, t)], [fv(1.0, t), fv(2.0, t)]),
        ([], []),
        ([mx], [fo.negate(mx)]),
        ([fv(1.0, t), fv(2.0, t)], [fv(1.0, t), fo.INF]),
        ([fv(small, t)], [fv(big, t)]),
        ([fv(1.0, t), fv(-1.0, t), fv(1.0, t)], [fv(1.5, t), fv(-1.5, t), fv(1.0, t)]),
    ]
    for e, g in pairs:
        emit_rel(e, g, t)


def emit_l2(v: list[fo.Val], t: fo.Kind) -> None:
    """Add one row of l2_norm."""
    args = vec_text(v, t)
    err = fo.vector_checks(v, None, ("x", "x"))
    m = None
    if not err:
        m = fo.l2_method(v, t)
        if not m.is_finite:
            err = "NoValue"
    if err:
        add_value("l2_norm", t, args, err, None, 0, "-")
        return
    exact = fo.l2_exact([x.value() for x in v])
    o = float(fo.sqrt_round(exact, F64)) if exact <= F64.max**2 else math.inf
    if not math.isfinite(o):
        add_value("l2_norm", t, args, "NoValue", None, 0, "-")
        return
    k = k_of(m.mag, o, t)
    with np.errstate(all="ignore"):
        xv = float(np.linalg.norm(np.array([fo.native(x) for x in v], dtype=np.float64)))
    add_value("l2_norm", t, args, "", o, k, repr(xv) if math.isfinite(xv) else "-")


def k_of(mirror: Fraction, o: float, t: fo.Kind) -> int:
    """Return the tolerance factor: a power of two >= 4 times the mirror error, at least 4."""
    scale = t.eps * abs(Fraction(o)) + Fraction(2) ** t.emin
    units = abs(mirror - Fraction(o)) / scale
    k = K_MIN
    while k < 4 * units:
        k *= 2
    return k


def emit_rel(e: list[fo.Val], g: list[fo.Val], t: fo.Kind) -> None:
    """Add the rows of rel_l2_error, rel_max_error and max_abs_error for one pair."""
    args = f"{vec_text(e, t)}|{vec_text(g, t)}"
    err = fo.vector_checks(e, g, ("expected", "got"))
    d: list[fo.Val] = []
    if not err:
        d = fo.differences(e, g, t)
        if any(not x.is_finite for x in d):
            err = "NoValue"
    if err:
        for fn in ("rel_l2_error", "rel_max_error"):
            add_value(fn, t, args, err, None, 0, "-")
        add_exact("max_abs_error", t.name, args, err, "", "")
        return
    mi = max(range(len(d)), key=lambda i: (d[i].mag, -i))
    add_exact("max_abs_error", t.name, args, "", f"{hb(fo.fabs(d[mi]), t)}@{mi}", "-")
    ex = [x.value() for x in e]
    dx = [x.value() for x in d]
    ea = np.array([fo.native(x) for x in e], dtype=np.float64)
    ga = np.array([fo.native(x) for x in g], dtype=np.float64)
    ee = fo.l2_exact(ex)
    if ee == 0:
        for fn in ("rel_l2_error", "rel_max_error"):
            add_value(fn, t, args, "InvalidInput:expected", None, 0, "-")
        return
    # rel_l2: l2(d) / l2(e) of the rounded differences of the stated method.
    m_num = fo.l2_method(d, t)
    m_den = fo.l2_method(e, t)
    q = fo.round_to(m_num.mag / m_den.mag, t) if m_num.is_finite else m_num
    if not q.is_finite:
        add_value("rel_l2_error", t, args, "NoValue", None, 0, "-")
    else:
        o = float(fo.sqrt_round(fo.l2_exact(dx) / ee, F64))
        with np.errstate(all="ignore"):
            xv = float(np.linalg.norm(ga - ea) / np.linalg.norm(ea))
        x = repr(xv) if math.isfinite(xv) else "-"
        add_value("rel_l2_error", t, args, "", o, k_of(q.mag, o, t), x)
    md = max(x.mag for x in d)
    me = max(x.mag for x in e)
    q = fo.round_to(md / me, t)
    if not q.is_finite:
        add_value("rel_max_error", t, args, "NoValue", None, 0, "-")
        return
    o = float(md / me)
    with np.errstate(all="ignore"):
        xv = float(np.max(np.abs(ga - ea)) / np.max(np.abs(ea)))
    add_value(
        "rel_max_error", t, args, "", o, k_of(q.mag, o, t), repr(xv) if math.isfinite(xv) else "-"
    )


# ---------------------------------------------------------------------------------------------
# Text functions: parse_table, read_file, parse_f64, parse_f32, parse_expect, list, write_repr_f64
# ---------------------------------------------------------------------------------------------

GRAMMAR = re.compile(
    r"[+-]?(inf|infinity|nan|([0-9]+|[0-9]+\.[0-9]*|[0-9]*\.[0-9]+)(e[+-]?[0-9]+)?)",
    re.IGNORECASE | re.ASCII,
)


def parse_model(text: str, t: fo.Kind) -> tuple[str, str]:
    """Route O of parse_f64 / parse_f32: the core grammar and exact rounding of the decimal."""
    if not GRAMMAR.fullmatch(text):
        return "InvalidInput:text", ""
    low = text.lower().lstrip("+-")
    neg = text.startswith("-")
    if low == "nan":
        return "", "nan"
    if low in ("inf", "infinity"):
        return "", hb(fo.NEG_INF if neg else fo.INF, t)
    v = fo.round_to(Fraction(low), t)
    return "", hb(fo.negate(v) if neg else v, t)


def table_summary(text: str) -> tuple[str, str]:
    """Route O of parse_table (design point G7): the summary text or Format:<line>."""
    lines = text.split("\n")
    if text.endswith("\n"):
        lines = lines[:-1]
    if text == "":
        lines = []
    lines = [ln.removesuffix("\r") for ln in lines]
    col = next((i for i, ln in enumerate(lines) if not ln.startswith("#")), None)
    if col is None:
        return f"Format:{len(lines) + 1}", ""
    names = lines[col].split("\t")
    if any(n == "" for n in names) or len(set(names)) != len(names):
        return f"Format:{col + 1}", ""
    recs = []
    for i in range(col + 1, len(lines)):
        ln = lines[i]
        if ln.startswith("#"):
            continue
        if ln == "" or len(ln.split("\t")) != len(names):
            return f"Format:{i + 1}", ""
        recs.append((i + 1, ln.split("\t")))
    span = f"{recs[0][0]},{recs[-1][0]}" if recs else "-"
    first = "|".join(recs[0][1]) if recs else "-"
    return "", f"columns={len(names)};header={col};records={len(recs)};lines={span};first={first}"


TABLES = [
    (
        "# generator: x\n# columns: a b\nfunction\ttype\targs\nulp_size\tf64\t0x1\n"
        "ulp_size\tf32\t0x2\n"
    ),
    "function\ttype\targs\nulp_size\tf64\t0x1",
    "a\r\nb1\r\n",
    "# h1\r\n# h2\r\nx\ty\r\n1\t2\r\n# comment\r\n3\t4\r\n",
    "a\tb\n1\t\n\t2\n",
    "",
    "# only\n# header\n",
    "a\t\tb\n1\t2\t3\n",
    "a\tb\ta\n1\t2\t3\n",
    "a\tb\n1\t2\n1\n",
    "a\tb\n1\t2\n\n3\t4\n",
    "a\tb\n1\t2\n\n",
    "a\n\n",
    "\n",
    "a\tb\n1\t2\t3\n",
    "#\nc\n#\n",
    "#x\n#y\nk\nv1\nv2\nv3\nv4\nv5\n",
    "one column\nwith space\n",
    "\ta\n1\t2\n",
    "a\tb\n1\t2\r\r\n",
]


def text_rows() -> None:
    """Add the rows of the text functions."""
    for text in TABLES:
        err, value = table_summary(text)
        add_exact("parse_table", "-", esc(text), err, value, "-")
    for rel in ["tests/fixtures/values.tsv", "tests/fixtures/fft.tsv"]:
        data = (ROOT / rel).read_bytes()
        add_exact("read_file", "-", rel, "", f"bytes={len(data)};lines={data.count(b'\n')}", "-")
    add_exact("read_file", "-", "tests/fixtures/missing.tsv", "Io", "", "")
    add_exact("read_file", "-", "tests/fixtures", "Io", "", "")
    numbers = [
        "0",
        "-0",
        "0.0",
        "-0.0",
        "1",
        "+1",
        "1.",
        ".5",
        "+.5",
        "-.5e-3",
        "5e-324",
        "2.4703282292062327e-324",
        "2.4703282292062328e-324",
        "1e-400",
        "1.7976931348623157e308",
        "1.7976931348623158e308",
        "1.7976931348623159e308",
        "1e309",
        "-1e309",
        "inf",
        "-inf",
        "+inf",
        "infinity",
        "Infinity",
        "INF",
        "-INFINITY",
        "nan",
        "NaN",
        "-nan",
        "+NAN",
        "1e+300",
        "1E5",
        "1e-5",
        "0.1",
        "0.30000000000000004",
        "123456789012345678901234567890",
        "9007199254740993",
        "9007199254740993.000000000000000000001",
        "3.4028235e38",
        "3.4028236e38",
        "1e-45",
        "7e-46",
        "7.1e-46",
        "16777217",
        "16777217.0001",
        "1.17549435e-38",
        "1.1754942e-38",
        "0." + "0" * 300 + "1",
        "4" + "0" * 400,
        "00000.00001e00005",
        "1e0",
        "1e-0",
        "1e+0",
        "",
        " 1",
        "1 ",
        "1_0",
        "0x10",
        "1e",
        "e5",
        ".",
        "-",
        "+",
        "1.2.3",
        "1e5.5",
        "nan(1)",
        "infinit",
        "--1",
        "1d5",
        "\u0661",
        "1,5",
        "+-1",
        "inf1",
        "1e+-5",
        "..5",
        "5..",
        "1.e5",
        ".e5",
        "1e5e5",
        "NaN0",
        "in",
        "0x1p3",
    ]
    for text in numbers:
        for fn, t in (("parse_f64", F64), ("parse_f32", F32)):
            err, value = parse_model(text, t)
            x = "-" if err else parse_x(fn, text, t, value)
            add_exact(fn, t.name, esc(text), err, value, x)
    parse_misc_rows()
    repr_rows()


def parse_x(fn: str, text: str, t: fo.Kind, value: str) -> str:
    """Route X of parse_f64 and parse_f32: the Python float() of the text, or '-'."""
    try:
        pv = float(text)
    except ValueError:
        return "-"
    if math.isnan(pv):
        x = "nan"
    elif t is F64:
        x = fo.hexbits(fo.bits_of_float(pv, t), t)
    else:
        with np.errstate(all="ignore"):
            x32 = fo.hexbits(np_bits(np.float32(pv), t), t)
        x = x32 if x32 == value else "-"
    if x not in ("-", value):
        msg = f"{fn} X {x} != {value} for {text!r}"
        raise SystemExit(msg)
    return x


def parse_misc_rows() -> None:
    """Add the rows of parse_expect and list."""
    expects = [
        "-",
        "NoValue",
        "InvalidInput:x",
        "InvalidInput:out_len2",
        "Format:12",
        "Io",
        "InvalidInput:",
        "Format:",
        "Format:x",
        "Format:-1",
        "novalue",
        "Value",
        "",
        "InvalidInput:a b",
        "Io:",
        "Format:007",
        "InvalidInput:é",
    ]
    for text in expects:
        err, value = expect_model(text)
        add_exact("parse_expect", "-", esc(text), err, value, "-")
    lists = [
        (",", "a,b,c"),
        (";", "1.0;2.5;-3"),
        (",", "-"),
        (";", "x"),
        (",", "a,,b"),
        (",", ""),
        (",", "a,"),
        (";", "a,b;c"),
        (":", "a:b"),
        (",", ",a"),
        (";", "-;-"),
    ]
    for sep, text in lists:
        err, value = list_model(sep, text)
        add_exact("list", "-", esc(f"{sep}|{text}"), err, value, "-")


def repr_rows() -> None:
    """Add the rows of write_repr_f64."""
    reprs = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.1,
        1 / 3,
        100.0,
        1e16,
        1e15,
        1234567890123456.0,
        12345678901234567.0,
        1e22,
        1e23,
        0.0001,
        1e-05,
        0.00012345,
        1.5e-07,
        5e-324,
        2.2250738585072014e-308,
        1.7976931348623157e308,
        math.inf,
        -math.inf,
        math.nan,
        123.456,
        -9.999999999999999e-5,
        9.999999999999999e15,
        2.0**52,
        2.0**53,
        2.0**63,
        0.5,
        1e100,
        1e-100,
        6.02214076e23,
    ]
    reprs += [RNG.uniform(-1, 1) * 10.0 ** RNG.randint(-320, 300) for _ in range(30)]
    for x in reprs:
        bits = fo.bits_of_float(x, F64)
        r = repr(x)
        xs = str(np.float64(x))
        if xs != r:
            msg = f"write_repr_f64 X {xs} != {r}"
            raise SystemExit(msg)
        if not math.isnan(x) and float(r) != x:
            msg = "repr does not round trip"
            raise SystemExit(msg)
        add_exact("write_repr_f64", "-", fo.hexbits(bits, F64), "", r, xs)


def expect_model(text: str) -> tuple[str, str]:
    """Route O of parse_expect."""
    if text in ("-", "NoValue", "Io"):
        return "", {"-": "value", "NoValue": "NoValue", "Io": "Io"}[text]
    m = re.fullmatch(r"InvalidInput:([A-Za-z0-9_]+)", text)
    if m:
        return "", text
    m = re.fullmatch(r"Format:([1-9][0-9]*)", text)
    if m:
        return "", text
    return "InvalidInput:text", ""


def list_model(sep: str, text: str) -> tuple[str, str]:
    """Route O of list."""
    if sep not in (",", ";"):
        return "InvalidInput:separator", ""
    if text == "-":
        return "", "0:"
    items = text.split(sep)
    if any(i == "" for i in items):
        return "InvalidInput:text", ""
    return "", f"{len(items)}:" + "|".join(items)


# ---------------------------------------------------------------------------------------------
# Score summary and markdown report
# ---------------------------------------------------------------------------------------------


def score_model(tiers: list[tuple], axis: tuple, cases: list[tuple], t: fo.Kind) -> dict:
    """Route O of Score::add over the cases (design point G9)."""
    st: dict = {
        "cases": 0,
        "passed": [0] * len(tiers),
        "failed": 0,
        "class": 0,
        "unscored": 0,
        "max_ulps": None,
        "max_abs": None,
        "cells": {},
        "under": 0,
        "over": 0,
        "nan": 0,
    }
    kind, lo, hi = axis
    for idx, inp, e, g in cases:
        st["cases"] += 1
        if not fo.class_match_o(e, g):
            st["class"] += 1
        err, tier = fo.tolerance_tier(tiers, e, g, t)
        if err:
            st["unscored"] += 1
        elif tier is None:
            st["failed"] += 1
        else:
            st["passed"][tier] += 1
        d = fo.ulp_distance_typed(e, g, t)
        if d is not None and (st["max_ulps"] is None or d > st["max_ulps"][0]):
            st["max_ulps"] = (d, idx)
        aerr, a = fo.abs_error_o(e, g, t)
        if not aerr and (st["max_abs"] is None or a.mag > st["max_abs"][0].mag):
            st["max_abs"] = (a, idx)
        xerr, xb = x_bin_model(kind, lo, hi, 4, inp)
        if xerr:
            msg = f"score input on a bin edge or bad axis: {xerr}"
            raise SystemExit(msg)
        _, eb = fo.error_bin(8, d)
        if xb.startswith("bin:"):
            key = (int(xb[4:]), eb)
            st["cells"][key] = st["cells"].get(key, 0) + 1
        else:
            st[xb] += 1
    return st


def summary_text(st: dict, t: fo.Kind) -> str:
    """Return the summary line of write_summary."""
    mu = f"{st['max_ulps'][0]}@{st['max_ulps'][1]}" if st["max_ulps"] else "-"
    ma = f"{hb(st['max_abs'][0], t)}@{st['max_abs'][1]}" if st["max_abs"] else "-"
    cells = ",".join(f"{i}:{j}:{n}" for (i, j), n in sorted(st["cells"].items())) or "-"
    passed = ",".join(str(p) for p in st["passed"])
    return (
        f"cases={st['cases']};passed={passed};failed={st['failed']};class={st['class']};"
        f"unscored={st['unscored']};max_ulps={mu};max_abs={ma};cells={cells};"
        f"under={st['under']};over={st['over']};nan={st['nan']}"
    )


def tol_text(tier: tuple) -> str:
    """Return the report text of a tier."""
    if tier[0] == "ulps":
        return f"{tier[1]} ULP"
    return f"abs {fo.native(tier[1])!r} + rel {fo.native(tier[2])!r}"


def markdown_text(title: str, tiers: list[tuple], st: dict) -> str:
    """Return the report of write_markdown (design point G10)."""
    out = [f"## {title}", "", "| measure | value |", "|---|---|", f"| cases | {st['cases']} |"]
    out += [
        f"| tier {i + 1}: {tol_text(tr)} | {p} |"
        for i, (tr, p) in enumerate(zip(tiers, st["passed"], strict=True))
    ]
    out += [
        f"| failed | {st['failed']} |",
        f"| class mismatch | {st['class']} |",
        f"| no verdict | {st['unscored']} |",
    ]
    mu = st["max_ulps"]
    out.append(f"| largest ULP distance | {f'{mu[0]} (case {mu[1]})' if mu else '-'} |")
    ma = st["max_abs"]
    out.append(
        f"| largest absolute error | {f'{fo.native(ma[0])!r} (case {ma[1]})' if ma else '-'} |"
    )
    out += ["", "| input bin | " + " | ".join(f"e{j}" for j in range(8)) + " |", "|" + "---|" * 9]
    for i in range(4):
        out.append(
            f"| {i} | " + " | ".join(str(st["cells"].get((i, j), 0)) for j in range(8)) + " |"
        )
    out += ["", f"outside the input range: under {st['under']}, over {st['over']}, NaN {st['nan']}"]
    return "\n".join(out) + "\n"


def score_rows(t: fo.Kind) -> None:
    """Add the rows of write_summary and write_markdown."""
    z = fo.ZERO
    eps = fv(float(np.finfo(NP[t.name]).eps), t)
    tier_sets = [
        [("ulps", 0), ("ulps", 4), ("absrel", fv(1e-12, t), fv(1e-6, t))],
        [("absrel", z, eps), ("absrel", z, fv(1e-6, t)), ("ulps", 1000)],
        [("ulps", 1), ("absrel", fv(1e-30, t), z), ("absrel", z, fv(0.5, t))],
    ]
    axes = [("linear", fv(0.0, F64), fv(1.0, F64)), ("log10", fv(1e-3, F64), fv(1e3, F64))]
    nan, inf = fo.NAN, fo.INF
    for r in range(8):
        tiers = tier_sets[r % 3]
        axis = axes[r % 2]
        cases = []
        n = [0, 1, 6, 20, 30, 12, 25, 40][r]
        for i in range(n):
            inp = (
                RNG.choice([0.03, 0.1, 0.3, 0.4, 0.6, 0.8, 0.9, 0.97])
                if axis[0] == "linear"
                else 10.0 ** RNG.choice([-2.5, -1.2, -0.4, 0.3, 0.9, 1.6, 2.2])
            )
            if i % 9 == 7:
                inp = RNG.choice([-1.0, 1e9, math.nan])
            e = fv(RNG.uniform(-2, 2) * 10.0 ** RNG.randint(-3, 3), t)
            kind = RNG.randrange(10)
            if kind == 0:
                g = e
            elif kind <= 4:
                g = fo.round_to(e.value() + RNG.randint(-6, 6) * fo.ulp_of(e.mag, t), t)
            elif kind == 5:
                g = fv(fo.native(e) * (1 + RNG.uniform(-1e-3, 1e-3)), t)
            elif kind == 6:
                e, g = z, RNG.choice([z, fo.NEG_ZERO, fv(1e-13, t)])
            elif kind == 7:
                e, g = nan, RNG.choice([nan, z])
            elif kind == 8:
                e, g = inf, RNG.choice([inf, fv(1.0, t)])
            else:
                g = fv(-fo.native(e), t)
            cases.append((i * 3 + r, fv(inp, F64), e, g))
        st = score_model(tiers, axis, cases, t)
        tiers_txt = ",".join(tier_token(x, t) for x in tiers)
        axis_txt = f"{axis[0]},{hb(axis[1], F64)},{hb(axis[2], F64)}"
        cases_txt = ",".join(f"{i}:{hb(inp, F64)}:{hb(e, t)}:{hb(g, t)}" for i, inp, e, g in cases)
        cases_txt = cases_txt or "-"
        args = f"{tiers_txt}|{axis_txt}|{cases_txt}"
        add_exact("write_summary", t.name, args, "", summary_text(st, t), "-")
        title = f"Case set {r + 1} ({t.name})"
        add_exact(
            "write_markdown", t.name, f"{title}|{args}", "", markdown_text(title, tiers, st), "-"
        )


# ---------------------------------------------------------------------------------------------
# FFT fixtures for the report harness
# ---------------------------------------------------------------------------------------------


def dyadic() -> Fraction:
    """Return a random dyadic rational k / 2^20 with |k| <= 2^20 (exact in f32 and f64)."""
    return Fraction(RNG.randint(-(2**20), 2**20), 2**20)


def ftxt(v: list[mpmath.mpf]) -> str:
    """Return the ';' list of the nearest float64 values of an output."""
    return ";".join(repr(ff.nearest(x)) for x in v) or "-"


def itxt(v: list[Fraction]) -> str:
    """Return the ';' list of the exact inputs."""
    return ";".join(repr(float(x)) for x in v) or "-"


def fft_rows() -> list[str]:
    """Return the data rows of fft.tsv."""
    rows: list[str] = []
    checked = 0
    for transform in ("dft", "rfft", "dct2"):
        checked += fft_random_rows(transform, rows)
        rows.append(f"{transform}\tempty\t0\tE01\t-\t-")
        fft_impulse_rows(transform, rows)
        fft_special_rows(transform, rows)
    print(f"fft: {len(rows)} rows, route S checked {checked} rows")
    return rows


def fft_random_rows(transform: str, rows: list[str]) -> int:
    """Append the random rows of a transform; return the count of route S checks."""
    checked = 0
    for n in range(1, 65):
        edge = "E02" if n <= 2 else ("E08" if transform == "rfft" and n % 2 else "-")
        x = [dyadic() for _ in range(2 * n if transform == "dft" else n)]
        out = make_out(transform, x)
        if not ff.parseval_ok(transform, n, x, out):
            msg = f"Parseval fails for {transform} {n}"
            raise SystemExit(msg)
        if transform == "dft" and n <= 16:
            chk = ff.dft_check(x[0::2], x[1::2])
            if any(abs(a - b) > mpmath.mpf(10) ** -45 for a, b in zip(out, chk, strict=True)):
                msg = "dft route S differs"
                raise SystemExit(msg)
            checked += 1
        rows.append(f"{transform}\trandom-{n}\t{n}\t{edge}\t{itxt(x)}\t{ftxt(out)}")
    return checked


def fft_impulse_rows(transform: str, rows: list[str]) -> None:
    """Append the impulse rows of a transform."""
    for n, edge in ((1031, "E03"), (2062, "E04")):
        m = 1 if edge == "E03" else 7
        x = [Fraction(0)] * (2 * n if transform == "dft" else n)
        x[2 * m if transform == "dft" else m] = Fraction(1)
        if transform == "dct2":
            out = ff.impulse_dct2(n, m)
        else:
            full = ff.impulse_dft(n, m)
            out = full if transform == "dft" else full[: 2 * (n // 2 + 1)]
        if not ff.parseval_ok(transform, n, x, out):
            msg = "Parseval fails for an impulse"
            raise SystemExit(msg)
        rows.append(f"{transform}\timpulse-{m}-{n}\t{n}\t{edge}\t{itxt(x)}\t{ftxt(out)}")


def fft_special_rows(transform: str, rows: list[str]) -> None:
    """Append the non-finite, huge and subnormal rows of a transform."""
    for name, bad in (("nan", "nan"), ("inf", "inf")):
        n = 8
        x = [repr(float(dyadic())) for _ in range(2 * n if transform == "dft" else n)]
        x[0] = bad
        rows.append(f"{transform}\t{name}-{n}\t{n}\tE06\t{';'.join(x)}\t-")
    for name, scale in (("huge", Fraction(2) ** 976), ("subnormal", Fraction(1, 2**1054))):
        n = 16
        x = [dyadic() * scale for _ in range(2 * n if transform == "dft" else n)]
        out = make_out(transform, x)
        rows.append(f"{transform}\t{name}-{n}\t{n}\tE07\t{itxt(x)}\t{ftxt(out)}")


def make_out(transform: str, x: list[Fraction]) -> list[mpmath.mpf]:
    """Return the route O output of a transform."""
    if transform == "dft":
        return ff.dft(x[0::2], x[1::2])
    if transform == "rfft":
        return ff.rfft(x)
    return ff.dct2(x)


# ---------------------------------------------------------------------------------------------
# Writing
# ---------------------------------------------------------------------------------------------


def versions(date: str) -> str:
    """Return the generator header line."""
    return (
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; python "
        f"{platform.python_version()}; mpmath {mpmath.__version__}; numpy {np.__version__}"
    )


def write(name: str, lines: list[str]) -> None:
    """Write one fixture file."""
    (FIX / name).write_text("\n".join(lines) + "\n", encoding="utf-8")



SOLAR_PATHS = ("tests/fixtures/solar.tsv", "tools/oracle/solar.py",
               "tools/oracle/gen_fixtures.py")
SOLAR_SOURCE = "NREL/TP-560-34302; sections 3.1-3.15; Tables A4.2,A4.3; Appendix A.5"


def solar_sites() -> list[tuple[str, solar.Site]]:
    """Return the worked example and polar/date-line cases (UT calendar dates)."""
    cases = [("appendix_a5", solar.example_site())]
    for name, month, latitude, longitude in (
        ("polar_day", 6, "80", "0"),
        ("polar_night", 12, "80", "0"),
        ("south_polar_day", 12, "-80", "0"),
        ("south_polar_night", 6, "-80", "0"),
        ("date_line_east", 3, "0", "180"),
        ("date_line_west", 3, "0", "-180"),
    ):
        cases.append((name, solar.Site(solar.julian_day(2003, month, "21.5"),
                                      "67", longitude, latitude, "0", "1010", "15")))
    return cases


def solar_lines(header: str) -> list[str]:
    """Generate SPA references, checked against A.5 and at 60/80 decimal digits."""
    solar.check_example()
    lines = [header,
             "# SPA: stated uncertainty +/-0.0003 degrees, years -2000..6000; NOAA deferred",
             ("# args: UT Julian day, TT-UT seconds, longitude east degrees, latitude north "
              "degrees, height m, pressure mbar, temperature Celsius; o in degrees"),
             "# azimuth eastward from north; elevation includes Eq.42 refraction above horizon",
             "# oracle: mpmath at 60 digits, checked at 80 digits; outputs rounded to binary64",
             "function\tcase\targs\terror\to\tsource"]
    for name, site in solar_sites():
        values = solar.spa(site)
        higher = solar.spa(site, 80)
        assert all(mpmath.isfinite(v) for v in values), name
        assert tuple(map(ff.nearest, values)) == tuple(map(ff.nearest, higher)), name
        azimuth, elevation = values
        assert 0 <= azimuth < 360, name
        assert -90 <= elevation <= 90, name
        if "polar_day" in name:
            assert elevation > 0, name
        if "polar_night" in name:
            assert elevation < 0, name
        args = (f"{site.jd},{site.delta_t},{site.longitude},{site.latitude},"
                f"{site.height},{site.pressure},{site.temperature}")
        for function, value in zip(("azimuth_spa", "elevation_spa"), values, strict=True):
            lines.append("\t".join((function, name, args, "-", repr(ff.nearest(value)),
                                    SOLAR_SOURCE)))
    return lines


def solar_manifest(*, check: bool) -> None:
    """Update only solar/generator hashes, or check every existing manifest entry."""
    path = FIX / "MANIFEST"
    lines = path.read_text(encoding="utf-8").splitlines()
    seen = set()
    for index, line in enumerate(lines):
        if line.startswith("#"):
            continue
        digest, count, rel = line.split()
        if check or rel in SOLAR_PATHS:
            data = (ROOT / rel).read_bytes()
            actual = hashlib.sha256(data).hexdigest()
            rows = sum(not ln.startswith("#") for ln in data.decode().splitlines()) - 1
            rows = rows if rel.startswith("tests/fixtures/") else 0
            if check:
                assert (digest, int(count)) == (actual, rows), rel
            else:
                lines[index] = f"{actual} {rows} {rel}"
        seen.add(rel)
    for rel in SOLAR_PATHS:
        if rel not in seen:
            assert not check, f"missing manifest entry: {rel}"
            data = (ROOT / rel).read_bytes()
            rows = len(solar_sites()) * 2 if rel.endswith("solar.tsv") else 0
            lines.append(f"{hashlib.sha256(data).hexdigest()} {rows} {rel}")
    if not check:
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def solar_fixture(date: str, *, check: bool) -> int:
    """Write or check solar data without regenerating any unrelated fixture."""
    fixture = FIX / "solar.tsv"
    # A check retains the recorded tool-version provenance, permitting other oracle environments.
    if check:
        committed = fixture.read_text(encoding="utf-8")
        header = committed.splitlines()[0]
        assert header.startswith("# generator: tools/oracle/gen_fixtures.py ")
        assert f"date {date};" in header
    else:
        header = versions(date) + f"; scipy {version('scipy')}"
    rendered = "\n".join(solar_lines(header)) + "\n"
    if check:
        assert rendered.encode() == fixture.read_bytes(), "SPA fixture differs on regeneration"
        assert fixture.read_bytes() == (ROOT / "go/testdata/fixtures/solar.tsv").read_bytes()
        go_manifest = ROOT / "go/testdata/fixtures/MANIFEST"
        assert (FIX / "MANIFEST").read_bytes() == go_manifest.read_bytes()
    else:
        fixture.write_text(rendered, encoding="utf-8")
    solar_manifest(check=check)
    print("SPA checks passed: Appendix A.5, polar/day/night/date-line, regeneration, manifest")
    return 0


def main() -> int:
    """Generate every fixture file and the MANIFEST."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    parser.add_argument("--solar-only", action="store_true")
    parser.add_argument("--check-solar", action="store_true")
    args = parser.parse_args()
    if args.solar_only or args.check_solar:
        return solar_fixture(args.date, check=args.check_solar)
    warnings.simplefilter("error")
    head = versions(args.date)
    fft_lines = [
        head,
        "# FFT reference outputs for the report harness tools/verify/harness.py (not crate input)",
        (
            "# route O: mpmath direct sums at 50 digits (twiddle tables at 60), impulse rows by"
            " the closed"
            " form exp(-2 pi i k m / n); route S: mpmath expjpi sums at 60 digits (dft, n <= 16)"
            " and the"
            " energy identity of every transform to 40 digits"
        ),
        (
            "# dft: forward, sign -, no scaling; rfft: the first n // 2 + 1 outputs of the dft of"
            " a real"
            " input; dct2: y_k = 2 sum_j x_j cos(pi k (2 j + 1) / (2 n)) (no scaling)"
        ),
        (
            "# input and o: ';' lists; a complex value is two entries (re;im); o is the float64"
            " nearest"
            " to the oracle; '-': none (E01: empty input; E06: no oracle, the behaviour is"
            " reported)"
        ),
        (
            "# edge: the edge case of ricemathplan 03-quality-and-testing (E01 empty, E02 n = 1"
            " and 2,"
            " E03 prime n, E04 2 * prime n, E06 NaN or inf, E07 huge or subnormal, E08 odd n real)"
        ),
        "transform\tcase\tn\tedge\tinput\to",
        *fft_rows(),
    ]
    write("fft.tsv", fft_lines)
    for t in (F64, F32):
        rel_rows(t)
        fractional_rows(t)
        vector_rows(t)
    write(
        "values.tsv",
        [
            head,
            (
                "# float results; args: the bit patterns of the arguments (0x and 16 or 8 hex"
                " digits) in"
                " the order of the signature, ',' between them; a vector argument is a ',' list"
                " ('-':"
                " empty); two vector arguments are separated by '|'"
            ),
            (
                "# o: the exact result rounded to float64 (route O: Python Fraction, exact; the"
                " square"
                " roots exactly rounded by integer arithmetic)"
            ),
            (
                "# bound: |y - o| <= k * (eps * |o| + tiny); eps = 2^-52 (f64) or 2^-23 (f32);"
                " tiny = the smallest normal value of the type of the result (ulp_error: the"
                " result is f64 in every row, the type column is the type of got); k: the"
                " smallest power of two at least 4 times the largest error of the float mirror"
                " of the stated method (formulas.py), at least 4"
            ),
            (
                "# x (route X): numpy float64 (abs, division, linalg.norm, spacing) or math.ulp;"
                " check"
                " |y - x| <= bound + |x - o| ('-': none)"
            ),
            "# error: NoValue or InvalidInput:<argument name>",
            "function\ttype\targs\terror\to\tk\tx",
            *["\t".join(r) for r in ROWS_VALUES],
        ],
    )
    for t in (F64, F32):
        seed_exact(t)
        tolerance_rows(t)
    histogram_rows()
    text_rows()
    for t in (F64, F32):
        score_rows(t)
    write(
        "exact.tsv",
        [
            head,
            (
                "# exact results; type: f64, f32 or '-' (no float type); args: the arguments in the"
                " layout of PLAN.md, section 'Fixture layout' (floats as bit patterns, texts"
                " escaped:"
                " \\\\ \\t \\n \\r)"
            ),
            (
                "# value: the exact result as text; route O: Python integers and Fraction"
                " (formulas.py);"
                " route S: a second method (bit patterns, mpmath at the precision of the type)"
                " agrees in"
                " every row where it runs"
            ),
            (
                "# x (route X): math.nextafter, math.ulp, float, repr, numpy (nextafter, spacing,"
                " isnan,"
                " signbit, float32/float64 arithmetic, log10, floor, str); it equals value ('-':"
                " none)"
            ),
            (
                "# check rows where the stated float formula and exact real arithmetic give"
                " different"
                f" verdicts: f64 {VERDICT_DIFF['f64']}, f32 {VERDICT_DIFF['f32']}; x_bin rows left"
                " out"
                f" because the input is within 1e-9 of a log10 bin edge: {LOG_SKIPPED[0]}"
            ),
            "# error: NoValue, InvalidInput:<argument name>, Format:<line> or Io",
            "function\ttype\targs\terror\tvalue\tx",
            *["\t".join(r) for r in sorted(ROWS_EXACT, key=lambda r: ORDER.index(r[0]))],
        ],
    )
    write("solar.tsv", solar_lines(head + f"; scipy {version('scipy')}"))
    manifest = []
    for rel in [
        "tests/fixtures/exact.tsv",
        "tests/fixtures/values.tsv",
        "tests/fixtures/fft.tsv",
        "tests/fixtures/solar.tsv",
        "tools/oracle/solar.py",
        "tools/oracle/formulas.py",
        "tools/oracle/fft.py",
        "tools/oracle/gen_fixtures.py",
    ]:
        data = (ROOT / rel).read_bytes()
        rows = 0
        if rel.startswith("tests/"):
            rows = sum(1 for ln in data.decode().splitlines() if not ln.startswith("#")) - 1
        manifest.append(f"{hashlib.sha256(data).hexdigest()} {rows} {rel}")
    write(
        "MANIFEST", ["# sha256, data rows, path; made by tools/oracle/gen_fixtures.py", *manifest]
    )
    counts: dict[str, int] = {}
    for r in ROWS_EXACT + ROWS_VALUES:
        counts[f"{r[0]} {r[1]}"] = counts.get(f"{r[0]} {r[1]}", 0) + 1
    print(f"exact {len(ROWS_EXACT)} rows, values {len(ROWS_VALUES)} rows")
    print(" ".join(f"{k}={v}" for k, v in sorted(counts.items())))
    return 0


if __name__ == "__main__":
    sys.exit(main())
