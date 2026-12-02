"""Generate shortest f32 repr rows using exact fractions and independent numpy digits."""

from __future__ import annotations

import argparse
import pathlib
import platform
import sys
from decimal import Decimal
from fractions import Fraction
from importlib.metadata import version

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fo


def layout(digits: str, exponent: int) -> str:
    """Lay out positive decimal digits times 10**exponent using Python repr thresholds."""
    point = len(digits) + exponent
    if -4 < point <= 16:
        if point <= 0:
            return "0." + "0" * -point + digits
        if point >= len(digits):
            return digits + "0" * (point - len(digits)) + ".0"
        return digits[:point] + "." + digits[point:]
    mantissa = digits[0] + ("." + digits[1:] if len(digits) > 1 else "")
    return f"{mantissa}e{point - 1:+03}"


def decimal_layout(text: str) -> str:
    """Normalize numpy's independently chosen digits to the specified layout."""
    parts = Decimal(text).as_tuple()
    digits = "".join(map(str, parts.digits))
    exponent = int(parts.exponent)
    trimmed = digits.rstrip("0") or "0"
    return layout(trimmed, exponent + len(digits) - len(trimmed))


def shortest(v: fo.Val) -> str | None:
    """Find the closest shortest decimal that rounds back; omit equidistant ties."""
    if v.kind != "num":
        return "nan" if v.kind == "nan" else "inf"
    if not v.mag:
        return "0.0"
    power = 0
    while Fraction(10) ** power > v.mag:
        power -= 1
    while Fraction(10) ** (power + 1) <= v.mag:
        power += 1
    for count in range(1, 10):
        scale = Fraction(10) ** (power - count + 1)
        lower = v.mag // scale
        candidates = [q * scale for q in (lower, lower + 1)
                      if fo.round_to(q * scale, fo.F32).mag == v.mag]
        if candidates:
            distance = min(abs(c - v.mag) for c in candidates)
            closest = [c for c in candidates if abs(c - v.mag) == distance]
            if len(closest) > 1:
                return None
            coefficient = str(int(closest[0] / scale))
            digits = coefficient.rstrip("0")
            return layout(digits, power - count + 1 + len(coefficient) - len(digits))
    msg = "no round-trip decimal within nine digits"
    raise ValueError(msg)


def main() -> None:
    """Write exact.tsv columns, stopping on any route O/X disagreement."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    decimals = ["0", "1", "0.1", "0.3333333333333333", "100", "1e-4", "1e-5",
                "1.5e-7", "1e15", "1e16", "16777216", "3.4028235e38", "1e-45",
                "0.03125", "1048576.25", "1048576.75"]
    bits = [fo.bits_of_float(float(np.float32(x)), fo.F32) for x in decimals]
    bits += [0x00800000, 0x007FFFFF, 0x3DCCCCCC, 0x3DCCCCCE, 0x7F800000, 0x7FC00000]
    rows = []
    ties = 0
    for b in dict.fromkeys(bits):
        for sign in (0, 1 << 31):
            raw = b | sign
            v = fo.from_bits(raw, fo.F32)
            oracle = shortest(v)
            if oracle is None:
                ties += 1
                continue
            prefix = "-" if v.neg and v.kind != "nan" else ""
            oracle = prefix + oracle
            text = str(np.float32(fo.native(v)))
            other = text if v.kind != "num" else prefix + decimal_layout(text.lstrip("-"))
            if oracle != other:
                msg = f"O/X disagreement {raw:#010x}: O={oracle}, X={other}"
                raise ValueError(msg)
            rows.append(f"write_repr_f32\tf32\t{raw:#010x}\t-\t{oracle}\t{other}")
    header = [
        (f"# generator: tools/oracle/gen_repr_f32.py; date {args.date}; "
        f"python {platform.python_version()}; mpmath {version('mpmath')}; "
         f"numpy {np.__version__}; scipy {version('scipy')}"),
        "# O: Fraction nearest shortest n=1..9, round_to F32; X: str(numpy.float32)",
        "# Layout: fixed -4 < p <= 16, integer .0; else signed exponent with 2+ digits",
        f"# Equidistant shortest decimal ties omitted: {ties}; rows: {len(rows)}",
        "function\ttype\targs\terror\tvalue\tx",
    ]
    target = pathlib.Path(__file__).resolve().parents[2] / "tests/data/repr_f32.tsv"
    target.write_text("\n".join(header + rows) + "\n", encoding="utf-8")
    print(f"wrote {len(rows)} rows; omitted {ties} decimal ties")


if __name__ == "__main__":
    main()
