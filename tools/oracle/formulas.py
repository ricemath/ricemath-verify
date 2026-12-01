"""The oracle of ricemath-verify: exact rules of every function in Python integers and fractions.

Route O and route S of each function live here. Nothing here calls the crate. The float types
are modelled exactly: a value is a Fraction (or a special: nan, +inf, -inf, and the sign of a
zero), and every rounding of the crate method is modelled by `round_to` (IEEE 754 binary,
round to nearest, ties to even, with subnormals and overflow).
"""

from __future__ import annotations

import math
import struct
from dataclasses import dataclass
from fractions import Fraction


@dataclass(frozen=True)
class Kind:
    """Return a binary float type: name, bits, significand digits p, smallest normal exponent."""

    name: str
    bits: int
    p: int
    emin: int

    @property
    def emax(self) -> int:
        """Return the exponent of the largest binade."""
        return 1 - self.emin

    @property
    def max(self) -> Fraction:
        """Return the largest finite value."""
        return (2 - Fraction(1, 2 ** (self.p - 1))) * Fraction(2) ** self.emax

    @property
    def tiny(self) -> Fraction:
        """Return the smallest positive subnormal value."""
        return Fraction(1, 2 ** (self.p - 1 - self.emin))

    @property
    def eps(self) -> Fraction:
        """Return the machine epsilon 2^(1-p)."""
        return Fraction(1, 2 ** (self.p - 1))

    @property
    def hexwidth(self) -> int:
        """Return the number of hex digits of a bit pattern."""
        return self.bits // 4


F64 = Kind("f64", 64, 53, -1022)
F32 = Kind("f32", 32, 24, -126)
KINDS = {"f64": F64, "f32": F32}


@dataclass(frozen=True)
class Val:
    """Return an exact model of a float value: kind is 'num', 'nan', 'inf'; neg is the sign bit."""

    kind: str
    neg: bool
    mag: Fraction

    @property
    def is_finite(self) -> bool:
        """Return True for a number."""
        return self.kind == "num"

    def value(self) -> Fraction:
        """Return the signed value of a number."""
        return -self.mag if self.neg else self.mag


ZERO = Val(kind="num", neg=False, mag=Fraction(0))
NEG_ZERO = Val(kind="num", neg=True, mag=Fraction(0))
NAN = Val(kind="nan", neg=False, mag=Fraction(0))
INF = Val(kind="inf", neg=False, mag=Fraction(0))
NEG_INF = Val(kind="inf", neg=True, mag=Fraction(0))


def num(x: Fraction) -> Val:
    """Return the value of a signed fraction (0 is +0)."""
    return Val(kind="num", neg=x < 0, mag=abs(x))


def negate(v: Val) -> Val:
    """Return the value with the sign bit flipped."""
    return Val(kind=v.kind, neg=not v.neg, mag=v.mag)


def from_bits(bits: int, t: Kind) -> Val:
    """Decode a bit pattern into an exact value (route S of every decoder)."""
    fb = t.p - 1
    sign = bits >> (t.bits - 1) & 1 == 1
    field = bits >> fb & ((1 << (t.bits - 1 - fb)) - 1)
    frac = bits & ((1 << fb) - 1)
    all_ones = (1 << (t.bits - 1 - fb)) - 1
    if field == all_ones:
        return Val(kind="nan" if frac else "inf", neg=sign, mag=Fraction(0))
    if field == 0:
        return Val(kind="num", neg=sign, mag=frac * t.tiny)
    mag = (Fraction(1) + Fraction(frac, 1 << fb)) * Fraction(2) ** (field - (all_ones >> 1))
    return Val(kind="num", neg=sign, mag=mag)


def floor_log2(x: Fraction) -> int:
    """Return the exponent e with 2^e <= x < 2^(e+1), for x > 0 (exact)."""
    e = x.numerator.bit_length() - x.denominator.bit_length()
    while Fraction(2) ** e > x:
        e -= 1
    while Fraction(2) ** (e + 1) <= x:
        e += 1
    return e


def ulp_of(x: Fraction, t: Kind) -> Fraction:
    """Return the unit in the last place at |x| (as if the exponent range had no upper end)."""
    if x == 0:
        return t.tiny
    e = max(floor_log2(abs(x)), t.emin)
    return Fraction(2) ** (e - t.p + 1)


def round_to(x: Fraction, t: Kind) -> Val:
    """Round x to the type: to nearest, ties to even; overflow gives an infinity."""
    neg = x < 0
    a = abs(x)
    if a == 0:
        return Val(kind="num", neg=neg, mag=Fraction(0))
    u = ulp_of(a, t)
    q, r = divmod(a, u)
    q = int(q)
    if r * 2 > u or (r * 2 == u and q % 2 == 1):
        q += 1
    m = q * u
    if m > t.max:
        return Val(kind="inf", neg=neg, mag=Fraction(0))
    return Val(kind="num", neg=neg, mag=m)


def to_bits(v: Val, t: Kind) -> int:
    """Encode an exact value of the type into its bit pattern (a NaN is the quiet NaN)."""
    sign = (1 << (t.bits - 1)) if v.neg else 0
    fb = t.p - 1
    all_ones = (1 << (t.bits - 1 - fb)) - 1
    if v.kind == "nan":
        return sign | all_ones << fb | 1 << (fb - 1)
    if v.kind == "inf":
        return sign | all_ones << fb
    if v.mag < Fraction(2) ** t.emin:
        q = v.mag / t.tiny
        if q.denominator != 1:
            msg = "not a value of the type"
            raise ValueError(msg)
        return sign | int(q)
    e = floor_log2(v.mag)
    frac = (v.mag / Fraction(2) ** e - 1) * (1 << fb)
    if frac.denominator != 1:
        msg = "not a value of the type"
        raise ValueError(msg)
    return sign | (e + (all_ones >> 1)) << fb | int(frac)


def hexbits(bits: int, t: Kind) -> str:
    """Return the fixture text of a bit pattern: 0x and a fixed number of hex digits."""
    return f"0x{bits:0{t.hexwidth}x}"


def native(v: Val) -> float:
    """Return the Python float of an exact value (exact for every f32 and f64 value)."""
    if v.kind == "nan":
        return math.nan
    if v.kind == "inf":
        return -math.inf if v.neg else math.inf
    f = float(v.mag)
    return -f if v.neg else f


def bits_of_float(x: float, t: Kind) -> int:
    """Return the bit pattern of a Python float that is a value of the type (struct, exact)."""
    if t is F64:
        return struct.unpack("<Q", struct.pack("<d", x))[0]
    return struct.unpack("<I", struct.pack("<f", x))[0]


# ---------------------------------------------------------------------------------------------
# Seed functions: ulp_distance, ulp_size, class, class_match, abs_error, rel_error
# ---------------------------------------------------------------------------------------------


def count_below(v: Val, t: Kind) -> int:
    """Return route O of the ordered line: the signed count of values from 0 to v (by value)."""
    a = v.mag
    if a < Fraction(2) ** t.emin:
        n = a / t.tiny
    else:
        e = floor_log2(a)
        n = (1 << (t.p - 1)) * (e - t.emin + 1) + (a - Fraction(2) ** e) / ulp_of(a, t)
    if n.denominator != 1:
        msg = "not a value of the type"
        raise ValueError(msg)
    return -int(n) if v.neg else int(n)


def ulp_distance_typed(a: Val, b: Val, t: Kind) -> int | None:
    """Return route O of ulp_distance in the type t."""
    if a.kind == "nan" or b.kind == "nan":
        return None
    if a.kind == "inf" or b.kind == "inf":
        return 0 if (a.kind, a.neg) == (b.kind, b.neg) else None
    return abs(count_below(a, t) - count_below(b, t))


def ulp_distance_s(ab: int, bb: int, t: Kind) -> int | None:
    """Return route S of ulp_distance from the bit patterns (sign-magnitude to a signed ordinal)."""
    sign = 1 << (t.bits - 1)
    exp_mask = ((1 << (t.bits - t.p)) - 1) << (t.p - 1)

    def special(x: int) -> str:
        if x & exp_mask == exp_mask:
            return "nan" if x & ((1 << (t.p - 1)) - 1) else "inf"
        return ""

    sa, sb = special(ab), special(bb)
    if "nan" in (sa, sb):
        return None
    if sa or sb:
        return 0 if ab == bb else None

    def ordinal(x: int) -> int:
        return -(x & ~sign) if x & sign else x

    return abs(ordinal(ab) - ordinal(bb))


def ulp_size_o(v: Val, t: Kind) -> Val:
    """Return route O of ulp_size: 2^(max(e, emin) - p + 1) for |x| in [2^e, 2^(e+1))."""
    return Val(kind="num", neg=False, mag=ulp_of(v.mag, t))


def class_of(v: Val, t: Kind) -> str:
    """Return route O of class from the value."""
    if v.kind == "nan":
        return "nan"
    s = "-" if v.neg else "+"
    if v.kind == "inf":
        return s + "inf"
    if v.mag == 0:
        return s + "zero"
    if v.mag < Fraction(2) ** t.emin:
        return s + "subnormal"
    return s + "normal"


def class_match_o(e: Val, g: Val) -> bool:
    """Return route O of class_match (design point G5)."""
    if e.kind == "nan":
        return g.kind == "nan"
    if e.kind == "inf" or e.mag == 0:
        return (g.kind, g.neg, g.mag) == (e.kind, e.neg, e.mag)
    return g.is_finite


def sub(a: Val, b: Val, t: Kind) -> Val:
    """Return the rounded difference a - b of two finite values (an exact 0 is +0)."""
    d = a.value() - b.value()
    r = round_to(d, t)
    if d == 0:
        return Val(kind="num", neg=a.neg and not b.neg, mag=Fraction(0))
    return r


def fabs(v: Val) -> Val:
    """Return the absolute value (sign bit cleared)."""
    return Val(kind=v.kind, neg=False, mag=v.mag)


def abs_error_o(e: Val, g: Val, t: Kind) -> tuple[str, Val | None]:
    """Return route O of abs_error: ('', value), or ('InvalidInput:<name>' / 'NoValue', None)."""
    if not e.is_finite:
        return "InvalidInput:expected", None
    if not g.is_finite:
        return "InvalidInput:got", None
    d = round_to(abs(g.value() - e.value()), t)
    if not d.is_finite:
        return "NoValue", None
    return "", d


def rel_error_exact(e: Val, g: Val) -> tuple[str, Fraction | None]:
    """Return route O of rel_error: the exact value |g - e| / |e| (the error rules of the crate)."""
    if not e.is_finite:
        return "InvalidInput:expected", None
    if not g.is_finite:
        return "InvalidInput:got", None
    if e.mag == 0:
        return "InvalidInput:expected", None
    return "", abs(g.value() - e.value()) / e.mag


def rel_error_method(e: Val, g: Val, t: Kind) -> Val:
    """Return the stated method of rel_error with one rounding per operation (the float mirror)."""
    d = round_to(abs(g.value() - e.value()), t)
    if d.is_finite:
        return round_to(d.mag / e.mag, t)
    h = round_to(abs(g.value() / 2 - e.value() / 2), t)
    q = round_to(h.mag / e.mag, t)
    if not q.is_finite:
        return q
    return round_to(q.mag * 2, t)


# ---------------------------------------------------------------------------------------------
# Stub functions: tolerance, histogram, fractional ULP error, vector norms
# ---------------------------------------------------------------------------------------------


def tolerance_check(tier: tuple, e: Val, g: Val, t: Kind) -> tuple[str, bool | None, bool | None]:
    """Return route O of tolerance::check: (error, stated float verdict, exact verdict).

    tier is ('absrel', abs Val, rel Val) or ('ulps', n).
    """
    if tier[0] == "absrel":
        ab, rl = tier[1], tier[2]
        if not ab.is_finite or (ab.neg and ab.mag != 0):
            return "InvalidInput:abs", None, None
        if not rl.is_finite or (rl.neg and rl.mag != 0):
            return "InvalidInput:rel", None, None
    if not e.is_finite or not g.is_finite:
        m = class_match_o(e, g)
        return "", m, m
    if tier[0] == "ulps":
        d = ulp_distance_typed(e, g, t)
        ok = d is not None and d <= tier[1]
        return "", ok, ok
    ab, rl = tier[1].mag, tier[2].mag
    if e.mag == 0 and ab == 0 and rl > 0:
        return "InvalidInput:expected", None, None
    prod = round_to(rl * e.mag, t)
    bound = round_to(ab + prod.mag, t) if prod.is_finite else prod
    d = round_to(abs(g.value() - e.value()), t)
    ok = not bound.is_finite if not d.is_finite else not bound.is_finite or d.mag <= bound.mag
    exact = abs(g.value() - e.value()) <= ab + rl * e.mag
    return "", ok, exact


def tolerance_tier(tiers: list[tuple], e: Val, g: Val, t: Kind) -> tuple[str, int | None]:
    """Return route O of tolerance::first_passing: the first tier that passes, or an error."""
    if not tiers:
        return "InvalidInput:tiers", None
    for i, tier in enumerate(tiers):
        err, ok, _ = tolerance_check(tier, e, g, t)
        if err:
            return err, None
        if ok:
            return "", i
    return "", None


def error_bin(bins: int, ulps: int | None) -> tuple[str, int | None]:
    """Return route O of histogram::error_bin (design point G8)."""
    if bins < 3 or bins > 66:
        return "InvalidInput:bins", None
    if ulps is None:
        return "", bins - 1
    if ulps == 0:
        return "", 0
    return "", min(ulps.bit_length(), bins - 2)


def ulp_error_exact(oracle: Val, g: Val, t: Kind) -> tuple[str, Fraction | None]:
    """Return route O of fractional::ulp_error: |g - oracle| / ulp_t(oracle), exact."""
    if not oracle.is_finite:
        return "InvalidInput:oracle", None
    if oracle.mag > t.max:
        return "InvalidInput:oracle", None
    if not g.is_finite:
        return "InvalidInput:got", None
    return "", abs(g.value() - oracle.value()) / ulp_of(oracle.mag, t)


def ulp_error_method(oracle: Val, g: Val) -> Val:
    """Return the stated method of ulp_error in f64 (the float mirror): one rounded subtraction."""
    return round_to(abs(g.value() - oracle.value()), F64)


def vector_checks(expected: list[Val], got: list[Val] | None, names: tuple[str, str]) -> str:
    """Return the input rules of the vector functions; returns the error token or ''."""
    if not expected:
        return f"InvalidInput:{names[0]}"
    if any(not v.is_finite for v in expected):
        return f"InvalidInput:{names[0]}"
    if got is not None:
        if len(got) != len(expected):
            return f"InvalidInput:{names[1]}"
        if any(not v.is_finite for v in got):
            return f"InvalidInput:{names[1]}"
    return ""


def differences(expected: list[Val], got: list[Val], t: Kind) -> list[Val]:
    """Return the rounded differences got_i - expected_i of the stated method."""
    return [round_to(g.value() - e.value(), t) for e, g in zip(expected, got, strict=True)]


def l2_exact(v: list[Fraction]) -> Fraction:
    """Return the square of the exact l2 norm."""
    return sum((x * x for x in v), Fraction(0))


def l2_method(v: list[Val], t: Kind) -> Val:
    """Return the stated l2 method in the type (scaled: m = max |v|, m * sqrt(sum (v/m)^2))."""
    m = max((x.mag for x in v), default=Fraction(0))
    if m == 0:
        return ZERO
    s = Fraction(0)
    for x in v:
        q = round_to(x.mag / m, t).mag
        sq = round_to(q * q, t).mag
        s = round_to(s + sq, t).mag
    return round_to(m * sqrt_round(s, t), t)


def sqrt_round(x: Fraction, t: Kind) -> Fraction:
    """Return the correctly rounded square root of x >= 0 in the type (exact integer arithmetic)."""
    if x == 0:
        return Fraction(0)
    k = t.p + 64 - floor_log2(x) // 2
    scale = Fraction(2) ** k
    n = x * scale * scale
    c = round_to(Fraction(math.isqrt(n.numerator // n.denominator)) / scale, t).mag
    for _ in range(4):
        up = ulp_of(c, t)
        down = ulp_of(c * (1 - Fraction(1, 2 ** (t.p + 1))), t)
        if (c + up / 2) ** 2 < x:
            c += up
        elif (c - down / 2) ** 2 > x:
            c -= down
        else:
            return c
    msg = "sqrt rounding did not settle"
    raise ValueError(msg)
