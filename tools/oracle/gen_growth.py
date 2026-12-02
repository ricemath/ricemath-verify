"""Generate growth.tsv: 50-digit mpmath O, numpy float64 mirror, and polyfit X."""

import argparse
import importlib
import math
import pathlib
import platform
import struct
from collections.abc import Callable

import numpy as np

mp = importlib.import_module("mpmath")


def bits(value: float, kind: str) -> str:
    """Encode the input type's bit pattern."""
    code, integer, width = ("d", "Q", 16) if kind == "f64" else ("f", "I", 8)
    return f"0x{struct.unpack('>' + integer, struct.pack('>' + code, value))[0]:0{width}x}"


def fit(sizes: list, errors: list, log: Callable) -> tuple:
    """Evaluate the specified index-order fit in the supplied arithmetic."""
    u, w = [log(n) for n in sizes], [log(e) for e in errors]
    ub, wb = sum(u) / len(u), sum(w) / len(w)
    p = sum((a - ub) * (b - wb) for a, b in zip(u, w, strict=True)) / sum(
        (a - ub) ** 2 for a in u
    )
    return p, wb - p * ub


def cases() -> list[tuple[list, list]]:
    """Return twenty reproducible exact-power and noisy fits, including n=2 and n=40."""
    rng = np.random.default_rng(20261201)
    grids = [[2.0**k for k in range(20)], [2, 3, 7, 31, 127, 997, 10007, 999983]]
    out = []
    for p in (0.0, 0.5, 1.0, 1.5):
        for ns in grids:
            for noisy in (False, True):
                es = [2.0**-3 * n**p * (rng.uniform(0.9, 1.1) if noisy else 1) for n in ns]
                out.append((ns, es))
    for length in (2, 40):
        for p in (0.5, 1.5):
            ns = list(np.geomspace(1, 1e6, length))
            out.append((ns, [4 * n**p * rng.uniform(0.99, 1.01) for n in ns]))
    return out


def invalid_cases() -> list[tuple[list, list, str]]:
    """Exercise each input check and overlapping failures in validation order."""
    out = [([], [], "sizes"), ([1], [math.nan], "sizes")]
    for bad in (0.0, -0.0, -1.0, math.inf, -math.inf, math.nan):
        out.extend([([1, bad], [], "sizes"), ([1, 2], [1, bad], "errors")])
    return [*out, ([1, 2], [1], "errors"), ([2, 2], [1, math.nan], "errors"),
            ([2, 2], [1, 2], "sizes")]


def rows(kind: str) -> list[str]:
    """Emit both coefficients with an adaptive power-of-two mirror error bound."""
    dtype = np.float64 if kind == "f64" else np.float32
    result = []
    for sizes, errors in cases():
        ns, es = [float(dtype(n)) for n in sizes], [float(dtype(e)) for e in errors]
        args = "|".join(",".join(bits(v, kind) for v in vs) for vs in (ns, es))
        oracle = fit(list(map(mp.mpf, ns)), list(map(mp.mpf, es)), lambda v: mp.log(v, 2))
        mirror = fit(list(map(np.float64, ns)), list(map(np.float64, es)), np.log2)
        cross = np.polyfit(np.log2(ns), np.log2(es), 1)
        for i, o in enumerate(map(float, oracle)):
            units = abs(float(dtype(mirror[i])) - o) / (np.finfo(dtype).eps * (abs(o) + 1))
            k = 4
            while k < 4 * units:
                k *= 2
            result.append(f"growth_fit\t{kind}\t{args}\t-\t{o!r}\t{k}\t{cross[i]!s}\t{i}")
    for ns, es, name in invalid_cases():
        args = "|".join(",".join(bits(v, kind) for v in vs) or "-" for vs in (ns, es))
        result.append(f"growth_fit\t{kind}\t{args}\tInvalidInput:{name}\t-\t0\t-\t0")
    if kind == "f64":
        ns = [np.finfo(np.float64).max, np.nextafter(np.finfo(np.float64).max, 0)]
        args = ",".join(bits(n, kind) for n in ns) + "|" + ",".join(
            bits(e, kind) for e in (1, 2))
        result.append(f"growth_fit\t{kind}\t{args}\tNoValue\t-\t0\t-\t0")
    return result


def main() -> None:
    """Write the independent references with explicit arithmetic and version metadata."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    header = [
        f"# gen_growth.py 1.0; date {args.date}; Python {platform.python_version()}",
        f"# mpmath {mp.__version__}; numpy {np.__version__}; scipy not used",
        "# O: mpmath 50 digits on exact input values, rounded to f64; X: numpy.polyfit",
        "# args: sizes comma-separated bit patterns | errors comma-separated bit patterns",
        "# i: 0=p, 1=c; errors checked sizes then errors then all sizes equal",
        "# bound: k eps (|o| + 1); k power of two >=4, >=4 times numpy float64 mirror error",
        "# mirror: index-order means and centered sums, then round to the input type",
        "function\ttype\targs\terror\to\tk\tx\ti",
    ]
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data/growth.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    with mp.workdps(50):
        path.write_text("\n".join([*header, *rows("f64"), *rows("f32"), ""]), encoding="utf-8")


if __name__ == "__main__":
    main()
