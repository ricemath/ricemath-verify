"""Generate exact minimum tolerance bounds using Fraction O and numpy X arithmetic."""

from __future__ import annotations

import argparse
import pathlib
import platform
import sys
from fractions import Fraction
from importlib.metadata import version

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fo


def oracle(fn: str, e: fo.Val, g: fo.Val, t: fo.Kind) -> str:
    """Find the first passing bit pattern using exact typed operations."""
    d = fo.fabs(fo.sub(g, e, t))
    if not d.is_finite:
        return "NoValue"
    if fn == "min_abs" or not d.mag:
        return fo.hexbits(fo.to_bits(d, t), t)
    quotient = d.mag / e.mag
    r = fo.round_to(quotient, t)
    high = fo.to_bits(r, t) if r.is_finite else fo.to_bits(fo.num(t.max), t)
    if r.is_finite and r.mag < quotient:
        high += 1
    high = min(high, fo.to_bits(fo.num(t.max), t))

    def passes(bits: int) -> bool:
        product = fo.round_to(fo.from_bits(bits, t).mag * e.mag, t)
        return not product.is_finite or product.mag >= d.mag

    if not passes(high):
        return "NoValue"
    # Skip long rounded-product plateaus while searching down from the round-up.
    low = 0
    while high - low > 1:
        mid = (low + high) // 2
        if passes(mid):
            high = mid
        else:
            low = mid
    return fo.hexbits(high, t)


def independent(fn: str, e: fo.Val, g: fo.Val, t: fo.Kind) -> str:
    """Find the minimum using numpy typed arithmetic and nextafter neighbours."""
    dtype = np.float64 if t is fo.F64 else np.float32
    unsigned = np.uint64 if t is fo.F64 else np.uint32
    expected, got = dtype(fo.native(e)), dtype(fo.native(g))
    d = abs(dtype(got - expected))
    if not np.isfinite(d):
        return "NoValue"
    if fn == "min_abs" or d == 0:
        return fo.hexbits(int(d.view(unsigned)), t)
    scale = abs(expected)
    r = dtype(d / scale)
    if not np.isfinite(r):
        r = dtype(np.finfo(dtype).max)
    while dtype(r * scale) < d:
        r = np.nextafter(r, dtype(np.inf))
        if not np.isfinite(r):
            return "NoValue"
    low, high = 0, int(r.view(unsigned))
    while high - low > 1:
        mid = (low + high) // 2
        if dtype(unsigned(mid).view(dtype) * scale) >= d:
            high = mid
        else:
            low = mid
    r = unsigned(high).view(dtype)
    while r > 0 and dtype(np.nextafter(r, dtype(0)) * scale) >= d:
        r = np.nextafter(r, dtype(0))
    return fo.hexbits(int(r.view(unsigned)), t)


def pairs(t: fo.Kind) -> list[tuple[fo.Val, fo.Val]]:
    """Cover neighbours, normal/subnormal scales, overflow and ordered errors."""
    scales = [Fraction(1), Fraction(0.1), Fraction(-7),
              Fraction(1e-300 if t is fo.F64 else 1e-30), t.tiny, t.max]
    rows = []
    for scale in scales:
        e = fo.round_to(scale, t)
        bits = fo.to_bits(e, t)
        rows.extend((e, fo.from_bits(bits + step, t)) for step in (-4, -1, 0, 1, 4)
                    if 0 <= bits + step <= fo.to_bits(fo.num(t.max), t)
                    or (e.neg and step in (-4, -1, 0, 1, 4)))
    rows += [(fo.num(t.max), fo.num(-t.max)), (fo.num(t.tiny), fo.num(t.max)),
             (fo.num(t.max), fo.ZERO), (fo.num(t.max), fo.num(t.tiny)),
             (fo.num(Fraction(1, 2)), fo.num(t.max)),
             (fo.ZERO, fo.ZERO), (fo.NEG_ZERO, fo.num(Fraction(1))),
             (fo.num(Fraction(1)), fo.NEG_ZERO)]
    rows += [(e, g) for e, g in [(fo.NAN, fo.INF), (fo.INF, fo.NAN),
                                (fo.NEG_INF, fo.ZERO), (fo.ZERO, fo.INF),
                                (fo.num(Fraction(1)), fo.NAN)]]
    return rows


def main() -> None:
    """Write reproducible exact.tsv columns with independent agreement enforced."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rows = [f"# generator: tools/oracle/gen_tolerance_min.py 1.0; date: {args.date}",
            (f"# Python {platform.python_version()}; mpmath {version('mpmath')}; "
             f"numpy {np.__version__}; scipy {version('scipy')}"),
            "# O: Fraction typed subtraction; minimum rounded product from rounded-up quotient.",
            "# X: numpy typed arithmetic and nextafter; bisection skips product plateaus.",
            "# Ordered finite inputs; relative expected zero invalid; no finite bound: NoValue.",
            "function\ttype\targs\terror\tvalue\tx"]
    for t in (fo.F64, fo.F32):
        for fn in ("min_abs", "min_rel"):
            for e, g in pairs(t):
                error = next((f"InvalidInput:{name}" for name, v in
                              (("expected", e), ("got", g)) if not v.is_finite), "-")
                if error == "-" and fn == "min_rel" and not e.mag:
                    error = "InvalidInput:expected"
                o = x = "-"
                if error == "-":
                    with np.errstate(all="ignore"):
                        o, x = oracle(fn, e, g, t), independent(fn, e, g, t)
                    if o != x:
                        msg = f"routes disagree: {fn} {t.name} {e} {g}: {o} != {x}"
                        raise ValueError(msg)
                    if o == "NoValue":
                        error, o, x = o, "-", "-"
                arg = ",".join(fo.hexbits(fo.to_bits(v, t), t) for v in (e, g))
                rows.append(f"{fn}\t{t.name}\t{arg}\t{error}\t{o}\t{x}")
    target = pathlib.Path(__file__).resolve().parents[2] / "tests/data/tolerance_min.tsv"
    target.write_text("\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
