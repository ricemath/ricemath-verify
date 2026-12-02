"""Generate tests/data/fractional_signed.tsv for signed_ulp_error and max_ulp_error.

Route O: the signed error as an exact Fraction of the given values, divided by the exact
spacing of the type at the oracle, rounded to f64 once (Python Fraction, no float math).
Route X: (got - oracle) / math.ulp(oracle) for f64; for f32, division by numpy.spacing of the
f32 value of the oracle, only where the f32 rounding keeps the binade of the oracle.

Run:  nice -n 10 python -I tools/oracle/gen_fractional_signed.py --date YYYY-MM-DD
"""

from __future__ import annotations

import argparse
import math
import struct
from fractions import Fraction
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "data" / "fractional_signed.tsv"
K = 4.0
MAX64 = 1.7976931348623157e308
MAX32 = float(np.finfo(np.float32).max)
ORACLES64 = [1.0, 0.1, 3.25, -2.5, 1e-30, 1e30, 5e-324, 0.0]
ORACLES32 = [1.0, 0.1, -2.5, 3.25, 1e-30, 1e30, 0.0, MAX32]
STEPS = [-1, 0, 2, 20]
PARAMS = {"f64": (-1022, 53), "f32": (-126, 24)}
NS = [1, 2, 3, 4, 5, 7, 8, 9, 16, 17, 31, 32]
Row = tuple[str, str, str, str, str, str, str, str]


def hex64(v: float) -> str:
    """Return the hexadecimal f64 bit pattern."""
    return f"0x{struct.unpack('>Q', struct.pack('>d', v))[0]:016x}"


def hex32(v: float) -> str:
    """Return the hexadecimal f32 bit pattern."""
    return f"0x{struct.unpack('>I', struct.pack('>f', v))[0]:08x}"


def hexk() -> str:
    """Return the hexadecimal rounding bound."""
    return hex64(K)


def spacing_exact(o: float, ty: str) -> Fraction:
    """Return the exact ULP spacing at the oracle."""
    emin, p = PARAMS[ty]
    exponent = emin if o == 0 else max(math.frexp(abs(o))[1] - 1, emin)
    return Fraction(2) ** (exponent - p + 1)


def signed_exact(o: float, g: float, ty: str) -> Fraction:
    """Return the exact signed fractional ULP error."""
    return (Fraction(g) - Fraction(o)) / spacing_exact(o, ty)


def signed_x(o: float, g: float, ty: str) -> float | None:
    """Compute the independent floating-point signed error."""
    if ty == "f64":
        return (g - o) / math.ulp(o)
    if o == 0:
        return (g - o) / math.ldexp(1.0, -126 - 24 + 1)
    if not math.isfinite(o) or abs(o) > MAX32:
        return None
    rounded = float(np.float32(o))
    if rounded == 0 or math.frexp(rounded)[1] != math.frexp(o)[1]:
        return None
    # numpy.spacing of the f32 value, written as an exact power of two (np.spacing overflows
    # to inf at the largest binade of f32, which an f64 holds exactly).
    return (g - o) / math.ldexp(1.0, max(math.frexp(o)[1] - 1, -126) - 23)


def walk(ty: str, x: float, n: int) -> float:
    """Move a value by n representable steps."""
    if ty == "f64":
        for _ in range(abs(n)):
            x = math.nextafter(x, math.inf if n > 0 else -math.inf)
        return x
    value = np.float32(x)
    for _ in range(abs(n)):
        value = np.nextafter(value, np.float32(np.inf if n > 0 else -np.inf))
    return float(value)


def bits(ty: str, v: float) -> str:
    """Encode a value using its target type."""
    return hex64(v) if ty == "f64" else hex32(v)


def signed_row(ty: str, o: float, g: float) -> Row | None:
    """Build one signed error fixture row."""
    if not math.isfinite(g):
        return None
    got = float(np.float32(g)) if ty == "f32" else g
    exact = float(signed_exact(o, got, ty))
    x = signed_x(o, got, ty)
    x_field = hex64(x) if x is not None else "-"
    return ("signed", ty, f"{hex64(o)},{bits(ty, got)}", hex64(exact), x_field, hexk(), "-", "ok")


def signed_rows() -> list[Row]:
    """Build the signed value fixture rows."""
    rows: list[Row] = []
    for ty, oracles in (("f64", ORACLES64), ("f32", ORACLES32)):
        for o in oracles:
            base = float(np.float32(o)) if ty == "f32" else o
            for n in STEPS:
                row = signed_row(ty, base, walk(ty, base, n))
                if row is not None:
                    rows.append(row)
    extra = [
        signed_row("f64", 5e-324, 0.0),
        signed_row("f64", -5e-324, 0.0),
        signed_row("f32", MAX32, -MAX32 / 2),
    ]
    rows.extend(r for r in extra if r is not None)
    return [r for r in rows if r is not None]


def error_row(ty: str, args: str, expect: str) -> Row:
    """Build one invalid input fixture row."""
    return ("signed", ty, args, "-", "-", hexk(), "-", expect)


def error_rows() -> list[Row]:
    """Build all invalid input fixture rows."""
    nan, inf = float("nan"), float("inf")
    return [
        error_row("f64", f"{hex64(nan)},{hex64(1.0)}", "InvalidInput:oracle"),
        error_row("f64", f"{hex64(inf)},{hex64(1.0)}", "InvalidInput:oracle"),
        error_row("f64", f"{hex64(1.0)},{hex64(inf)}", "InvalidInput:got"),
        error_row("f32", f"{hex64(1.0)},{hex32(nan)}", "InvalidInput:got"),
        error_row("f32", f"{hex64(1e39)},{hex32(1.0)}", "InvalidInput:oracle"),
        error_row("f64", f"{hex64(MAX64)},{hex64(-MAX64)}", "NoValue"),
        error_row("f64", f"{hex64(0.0)},{hex64(MAX64)}", "NoValue"),
    ]


def vector_row(index: int) -> Row:
    """Build one vector fixture row."""
    ty = "f64" if index % 2 == 0 else "f32"
    n = NS[index]
    oracles = [((j + 1) * 0.731 - n / 2) * 2.0 ** (((j * 7 + index * 3) % 41) - 20) for j in range(n)]
    if ty == "f32":
        oracles = [float(np.float32(o)) for o in oracles]
    steps = [-20, -7, -1, 0, 2, 11, 20]
    gots = [walk(ty, o, steps[(j * 3 + index) % len(steps)]) for j, o in enumerate(oracles)]
    errors = [abs(signed_exact(o, g, ty)) for o, g in zip(oracles, gots, strict=True)]
    best = max(range(n), key=lambda i: errors[i])
    args = ",".join(hex64(o) for o in oracles) + "|" + ",".join(bits(ty, g) for g in gots)
    return ("vector", ty, args, hex64(float(errors[best])), "-", hexk(), str(best), "ok")


def vector_rows() -> list[Row]:
    """Build vector and vector error rows."""
    rows = [vector_row(i) for i in range(len(NS))]
    rows.append(("vector", "f64", "-|-", "-", "-", hexk(), "-", "InvalidInput:oracle"))
    rows.append(
        ("vector", "f64", f"{hex64(1.0)}|{hex64(1.0)},{hex64(2.0)}", "-", "-", hexk(), "-", "InvalidInput:got")
    )
    rows.append(
        ("vector", "f64", f"{hex64(1.0)},{hex64(float('nan'))}|{hex64(1.0)},{hex64(1.0)}",
         "-", "-", hexk(), "-", "InvalidInput:oracle")
    )
    return rows


def main() -> None:
    """Generate the signed fractional ULP fixture."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True, help="YYYY-MM-DD of the generation")
    opts = parser.parse_args()
    rows = signed_rows() + error_rows() + vector_rows()
    rows = [(
        "signed_ulp_error" if row[0] == "signed" else "max_ulp_error", *row[1:]
    ) for row in rows]
    lines = [
        (
            "# generator: tools/oracle/gen_fractional_signed.py; date "
            f"{opts.date}; python {'.'.join(map(str, __import__('sys').version_info[:3]))}; "
            f"numpy {np.__version__}"
        ),
        "# columns: kind, type (of got), args (bit patterns; oracle,got | oracles|gots; - empty), o (route O, f64 bits), x (route X, f64 bits; - none), k (bound multiplier, f64 bits), index (first index of the maximum), expect (ok or error name)",
        "# bound: |y - o| <= k * (eps * |o| + tiny), eps = 2^-52 (f64 got) or 2^-23 (f32 got), tiny = 2^-1022",
    ]
    lines += ["\t".join(row) for row in rows]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    counts = {
        "signed f64": sum(
            1 for r in rows
            if r[0] == "signed_ulp_error" and r[1] == "f64" and r[7] == "ok"
        ),
        "signed f32": sum(
            1 for r in rows
            if r[0] == "signed_ulp_error" and r[1] == "f32" and r[7] == "ok"
        ),
        "vector": sum(1 for r in rows if r[0] == "max_ulp_error" and r[7] == "ok"),
        "error": sum(1 for r in rows if r[7] != "ok"),
    }
    print(f"wrote {OUT} {counts}")


if __name__ == "__main__":
    main()
