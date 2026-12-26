"""Draw fresh oracle points that are not in tests/fixtures/ and write them to a tsv file.

The oracle is tools/oracle/formulas.py (exact rationals, route O) and mpmath (the l2 norm at
60 digits). With `--upstream-src PATH` the numpy of that path gives a second value (route X)
for abs_error, rel_error and ulp_size; without it the column holds `-`. Nothing here calls the
crate and no reference value is typed by hand.
"""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import sys
from pathlib import Path
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from fractions import Fraction

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
fo: Any = importlib.import_module("formulas")
Kind = Any


class Draw:
    """A repeatable 64-bit linear congruential generator (a fixed seed, no random module)."""

    def __init__(self, seed: int) -> None:
        """Set the state."""
        self.state = seed

    def getrandbits(self, n: int) -> int:
        """Return n random bits."""
        self.state = (self.state * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        return (
            (self.state >> (64 - n))
            if n <= 32
            else (self.getrandbits(32) << (n - 32)) | self.getrandbits(n - 32)
        )

    def randint(self, lo: int, hi: int) -> int:
        """Return an integer in [lo, hi]."""
        return lo + self.getrandbits(40) % (hi - lo + 1)


RNG = Draw(20261226)


def fixture_keys() -> set[tuple[str, str, str]]:
    """Return (function, type, args) of every row of the fixture files, to exclude them."""
    keys: set[tuple[str, str, str]] = set()
    for path in sorted((ROOT / "tests" / "fixtures").glob("*.tsv")):
        for line in path.read_text().splitlines():
            parts = line.split("\t")
            if line.startswith("#") or len(parts) < 3 or parts[0] == "function":
                continue
            keys.add((parts[0], parts[1], parts[2]))
    return keys


def rand_bits(t: Kind, lo_exp: int, hi_exp: int) -> int:
    """Return the bits of a random finite normal value with exponent in [lo_exp, hi_exp]."""
    e = RNG.randint(max(lo_exp, t.emin), min(hi_exp, t.emax))
    frac = RNG.getrandbits(t.p - 1)
    sign = RNG.getrandbits(1) << (t.bits - 1)
    field = e + (((1 << (t.bits - t.p)) - 1) >> 1)
    return sign | field << (t.p - 1) | frac


def step(bits: int, n: int, t: Kind) -> int:
    """Return the bits n steps up the magnitude of a finite value (stays finite)."""
    mag = (bits & ((1 << (t.bits - 1)) - 1)) + n
    top = (((1 << (t.bits - t.p)) - 1) << (t.p - 1)) - 1
    return (bits & (1 << (t.bits - 1))) | min(max(mag, 0), top)


def hb(bits: int, t: Kind) -> str:
    """Return the fixture text of a bit pattern."""
    return fo.hexbits(bits, t)


def fl(x: Fraction | float) -> str:
    """Return 17 significant digits of a value."""
    return f"{float(x):.17g}"


def pairs(t: Kind) -> list[tuple[int, int]]:
    """Return fresh pairs: main range, near the ends, each side of the regime changes."""
    top = (((1 << (t.bits - t.p)) - 1) << (t.p - 1)) - 1
    tiny_edge = 1 << (t.p - 1)
    out = [(rand_bits(t, -10, 10), rand_bits(t, -10, 10)) for _ in range(2)]
    a = rand_bits(t, -3, 3)
    out.append((a, step(a, RNG.randint(2, 40), t)))
    out.extend(
        (
            (top - RNG.randint(2, 9), top - RNG.randint(0, 1)),
            (tiny_edge - RNG.randint(2, 9), tiny_edge + RNG.randint(1, 9)),
        )
    )
    out.append((top, top | (1 << (t.bits - 1))))
    return out


def singles(t: Kind) -> list[int]:
    """Return fresh single values: main range, range ends and each side of the subnormal edge."""
    top = (((1 << (t.bits - t.p)) - 1) << (t.p - 1)) - 1
    tiny_edge = 1 << (t.p - 1)
    return [
        rand_bits(t, -8, 8),
        rand_bits(t, -8, 8),
        top - RNG.randint(1, 50),
        tiny_edge + RNG.randint(1, 50),
        tiny_edge - RNG.randint(1, 50),
        (1 << (t.p - 1)) * RNG.randint(2, 40),
    ]


def vectors(t: Kind) -> list[list[int]]:
    """Return fresh vectors for the l2 norm: main range, large entries, subnormal entries."""
    top = (((1 << (t.bits - t.p)) - 1) << (t.p - 1)) - 1
    return [
        [rand_bits(t, -6, 6) for _ in range(5)],
        [rand_bits(t, -6, 6) for _ in range(3)],
        [step(top, -RNG.randint(1, 99), t) & ~(1 << (t.bits - 1)), top >> 1],
        [RNG.randint(1, 1 << 20), RNG.randint(1, 1 << 20), 3],
    ]


def upstream_numpy(path: str | None) -> tuple[Any, str]:  # numpy module or None
    """Return numpy imported from the given source path, and its version ('none' if absent)."""
    if not path:
        return None, "none"
    sys.path.insert(0, path)
    try:
        np = importlib.import_module("numpy")
    except ImportError:
        return None, "none"
    return np, str(np.__version__)


def main() -> None:
    """Write the tsv file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    ns = ap.parse_args()
    mp = importlib.import_module("mpmath")
    np_mod, np_version = upstream_numpy(ns.upstream_src)
    np: Any = np_mod
    seen = fixture_keys()
    rows: list[tuple[str, str, str, str, str, str]] = []

    def add(fn: str, t: Kind, args: str, out: tuple[str, str, str]) -> None:
        err, value, x = out
        if (fn, t.name, args) in seen:
            return
        seen.add((fn, t.name, args))
        rows.append((fn, t.name, args, err, value, x))

    for t in (fo.F64, fo.F32):
        npt = None if np is None else getattr(np, "float64" if t is fo.F64 else "float32")
        for ab, bb in pairs(t):
            a, b = fo.from_bits(ab, t), fo.from_bits(bb, t)
            args = f"{hb(ab, t)},{hb(bb, t)}"
            d = fo.ulp_distance_typed(a, b, t)
            add("ulp_distance", t, args, ("-", "none" if d is None else str(d), "-"))
            err, v = fo.abs_error_o(a, b, t)
            x = "-"
            if npt is not None and not err:
                x = fl(abs(npt(fo.native(b)) - npt(fo.native(a))))
            add("abs_error", t, args, (err or "-", "-" if v is None else fl(fo.native(v)), x))
            err, q = fo.rel_error_exact(a, b)
            x = "-"
            if np is not None and npt is not None and not err:
                with np.errstate(all="ignore"):
                    x = fl(abs(npt(fo.native(b)) - npt(fo.native(a))) / abs(npt(fo.native(a))))
            add("rel_error", t, args, (err or "-", "-" if q is None else fl(q), x))
            err, u = fo.ulp_error_exact(a, b, t)
            add("ulp_error", t, args, (err or "-", "-" if u is None else fl(u), "-"))
        for sb in singles(t):
            s = fo.from_bits(sb, t)
            size = fo.ulp_size_o(s, t)
            x = (
                "-"
                if np is None or npt is None
                else hb(fo.bits_of_float(float(np.spacing(npt(fo.native(s)))), t), t)
            )
            add("ulp_size", t, hb(sb, t), ("-", hb(fo.to_bits(size, t), t), x))
        for vec in vectors(t):
            vals = [fo.from_bits(b, t) for b in vec]
            total = sum(v.mag * v.mag for v in vals)
            with mp.workdps(60):
                exact = mp.sqrt(mp.mpf(total.numerator) / mp.mpf(total.denominator))
                text = mp.nstr(exact, 17)
            add("l2_norm", t, ",".join(hb(b, t) for b in vec), ("-", text, "-"))
    date = dt.datetime.now(tz=dt.UTC).date().isoformat()
    head = (
        f"# generator: tools/sverif/fresh_points.py {date} mpmath {mp.__version__} "
        f"upstream {np_version}\n"
        "# columns: function, type, args (bit patterns, ',' list for a vector), error ('-': none), "
        "oracle value (17 significant digits; ulp_distance: integer or none; ulp_size: bits), "
        "upstream value or '-'\n"
        "function\ttype\targs\terror\tvalue\tupstream\n"
    )
    Path(ns.out).write_text(head + "".join("\t".join(r) + "\n" for r in rows))


if __name__ == "__main__":
    main()
