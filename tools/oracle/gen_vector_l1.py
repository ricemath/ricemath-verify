"""Generate vector L1 fixtures with Fraction route O and numpy route X, never the crate."""

from __future__ import annotations

import argparse
import math
import pathlib
import platform
import sys
from fractions import Fraction

import mpmath
import numpy as np
import scipy

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fo


def vectors(t: fo.Kind) -> list[list[fo.Val]]:
    """Return deterministic lengths 1 to 64 and finite and invalid edge cases."""
    scale = 1e300 if t is fo.F64 else 1e36
    grids = [[fo.round_to(Fraction((-1) ** i * (i + 1), 7), t) for i in range(n)]
             for n in (1, 2, 3, 7, 64)]
    return [*grids, [fo.round_to(Fraction(scale), t), fo.num(-t.tiny)],
                   [fo.num(t.tiny), fo.num(-2 * t.tiny)], [fo.ZERO, fo.NEG_ZERO],
                   [fo.num(t.max)], [fo.num(t.max)] * 2,
                   [fo.num(Fraction(1)), fo.num(t.eps / 2), fo.num(t.eps / 2)],
                   [], [fo.NAN], [fo.INF], [fo.NEG_INF]]


def ordinal(x: np.floating) -> int:
    """Return route X's signed magnitude ordinal from numpy's signed integer view."""
    bits = int(x.view(np.int64 if x.dtype.itemsize == 8 else np.int32))
    return bits if bits >= 0 else -(bits + (1 << (x.dtype.itemsize * 8 - 1)))


def text(v: list[fo.Val], t: fo.Kind) -> str:
    """Encode a vector as a bit-pattern list."""
    return ",".join(fo.hexbits(fo.to_bits(x, t), t) for x in v) or "-"


def bound(mirror: float, exact: Fraction, t: fo.Kind) -> tuple:
    """Return the rounded oracle and the values.tsv mirror bound."""
    o = float(exact)
    units = abs(Fraction(float(mirror)) - Fraction(o)) / (
        t.eps * abs(Fraction(o)) + Fraction(2) ** t.emin)
    k = 4
    while k < 4 * units:
        k *= 2
    return repr(o), k


def measure(fn: str, e: list[fo.Val], g: list[fo.Val] | None, t: fo.Kind) -> tuple:
    """Return the error, exact oracle, bound and independent numpy value."""
    err = fo.vector_checks(e, g, ("x" if g is None else "expected", "got"))
    if not err and fn == "rel_l1_error" and not any(v.mag for v in e):
        err = "InvalidInput:expected"
    if err:
        return err, "-", 0, "-"
    dtype = np.float64 if t is fo.F64 else np.float32
    ea = np.array([fo.native(v) for v in e], dtype=dtype)
    ga = None if g is None else np.array([fo.native(v) for v in g], dtype=dtype)
    if fn == "max_ulp_distance":
        ds = [fo.ulp_distance_typed(a, b, t) for a, b in zip(e, g, strict=True)]
        xs = [abs(ordinal(a) - ordinal(b)) for a, b in zip(ea, ga, strict=True)]
        return "-", f"{max(ds)}@{ds.index(max(ds))}", 0, f"{max(xs)}@{xs.index(max(xs))}"
    d = e if g is None else fo.differences(e, g, t)
    if any(not v.is_finite for v in d):
        return "NoValue", "-", 0, "-"
    exact = sum((v.mag for v in d), Fraction(0))
    mirror = dtype(0)
    for v in (ea if ga is None else ga - ea):
        mirror = dtype(mirror + abs(v))
    x = float(np.linalg.norm(ea.astype(np.float64), 1))
    if g is not None:
        exact /= sum((v.mag for v in e), Fraction(0))
        den = dtype(0)
        for v in ea:
            den = dtype(den + abs(v))
        if not math.isfinite(float(den)):
            return "NoValue", "-", 0, "-"
        mirror = dtype(mirror / den)
        x = float(np.linalg.norm(ga.astype(np.float64) - ea.astype(np.float64), 1) / x)
    if not math.isfinite(float(mirror)):
        return "NoValue", "-", 0, "-"
    o, k = bound(mirror, exact, t)
    return "-", o, k, repr(x) if math.isfinite(x) else "-"


def main() -> None:
    """Write the dedicated data file with explicit generation date and route rules."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    rows = [f"# generator: tools/oracle/gen_vector_l1.py 1.0; date: {args.date}",
            (f"# Python {platform.python_version()}; mpmath {mpmath.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}"),
            "# O: Fraction sums of typed differences rounded to f64; ordered-line distances.",
            "# k: power of two >= 4 mirror error / (eps |o| + tiny), minimum 4; tiny=MIN_POSITIVE.",
            "# X: numpy.linalg.norm(..., 1) in f64; signed integer bit views for distances.",
            "function\ttype\targs\terror\to\tk\tx"]
    for t in (fo.F64, fo.F32):
        vs = vectors(t)
        pairs = [(v, [fo.round_to(x.value() * (1 + (i + 1) * t.eps), t)
                      for i, x in enumerate(v)])
                 for j, v in enumerate(vs[:8]) if j not in (1, 2)]
        pairs += [(v, [fo.negate(x) for x in v]) for v in (vs[8], vs[9], vs[11])]
        pairs += [([fo.ZERO], [fo.INF]), ([fo.NAN], []), ([fo.ZERO], []),
                  ([fo.num(t.tiny)], [fo.num(t.max)]),
                  ([fo.num(t.max)] * 2, [fo.num(t.max)] * 2),
                  ([fo.ZERO, fo.NEG_ZERO], [fo.NEG_ZERO, fo.ZERO])]
        cases = [("l1_norm", v, None) for v in vs]
        cases += [(fn, e, g) for fn in ("rel_l1_error", "max_ulp_distance") for e, g in pairs]
        for fn, e, g in cases:
            arg = text(e, t) if g is None else f"{text(e, t)}|{text(g, t)}"
            with np.errstate(all="ignore"):
                result = measure(fn, e, g, t)
            rows.append("\t".join(map(str, (fn, t.name, arg, *result))))
    target = pathlib.Path(__file__).resolve().parents[2] / "tests/data/vector_l1.tsv"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text("\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
