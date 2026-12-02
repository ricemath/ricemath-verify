"""Generate histogram merge fixtures with Python integer O and numpy X routes."""

from __future__ import annotations

import argparse
import pathlib
import platform
from importlib.metadata import version

import numpy as np


def counts(cases: str) -> tuple[list[int], np.ndarray]:
    """Count cases independently using integer bin rules and numpy bin searches."""
    exact, independent = [0] * 35, np.zeros(35, dtype=np.uint64)
    for case in cases.split(",") if cases != "-" else []:
        x, distance = case.split(":")
        if x in ("-1", "5", "nan"):
            i = {"-1": 32, "5": 33, "nan": 34}[x]
            k = i
        else:
            d = None if distance == "none" else int(distance)
            j = 7 if d is None else min(d.bit_length(), 6)
            i = int(x[0]) * 8 + j
            column = 7 if d is None else int(np.searchsorted([0, 1, 3, 7, 15, 31], d))
            k = int(np.searchsorted([1, 2, 3], float(x))) * 8 + column
        exact[i] += 1
        independent[k] += np.uint64(1)
    return exact, independent


def row(fn: str, arg: str, *, error: str = "-") -> str:
    """Compute one exact row and independently check its numpy answer."""
    a, _, b = arg.partition("|")
    o, x = counts(a)
    if error != "-":
        return f"{fn}\t-\t{arg}\t{error}\t-\t-"
    if fn == "merge_histograms":
        other, independent = counts(b)
        value = ",".join(str(v + w) for v, w in zip(o, other, strict=True))
        cross = ",".join(map(str, np.add(x, independent)))
    elif fn == "histogram_total":
        value, cross = str(sum(o)), str(np.sum(x))
    else:
        num, den = map(int, b.split("/"))
        columns = [sum(o[j:32:8]) for j in range(8)]
        rank = max(1, (num * sum(columns) + den - 1) // den)
        cumulative = [sum(columns[:j + 1]) for j in range(8)]
        value = str(next((j for j, v in enumerate(cumulative) if v >= rank), "none"))
        projected = np.sum(x[:32].reshape(4, 8), axis=0)
        rank_x = max(1, (num * int(np.sum(projected)) + den - 1) // den)
        cross = str(np.searchsorted(np.cumsum(projected), rank_x)) if np.sum(projected) else "none"
    assert value == cross, (fn, arg, value, cross)
    return f"{fn}\t-\t{arg}\t-\t{value}\t{cross}"


def main() -> None:
    """Write deterministic rows with an explicit generation date and route rules."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    grids = ["-", "0.5:0", "1.5:1,1.5:2", "2.5:3,3.5:4,0.5:7",
             "0.5:8,1.5:15,2.5:16,3.5:31", "0.5:32,1.5:64,2.5:none",
             "-1:none,5:0,nan:1", "3.5:none,0.5:0,0.5:0,2.5:18446744073709551615"]
    rows = [f"# generator: tools/oracle/gen_histogram_merge.py 1.0; date: {args.date}",
            (f'# Python {platform.python_version()}; mpmath {version("mpmath")}; '
            f'numpy {np.__version__}; scipy {version("scipy")}'),
            "# Histogram<4,8>; Linear 0..4 (from 0..8 on axis error); cases x:ulps.",
            "# O: Python ints; X: numpy add, sum, searchsorted(cumsum); outside excluded.",
            "function\ttype\targs\terror\tvalue\tx"]
    rows += [row("merge_histograms", f"{grids[i % 8]}|{grids[(i + 3) % 8]}") for i in range(9)]
    rows += [row("merge_histograms", "0.5:1|1.5:2", error="InvalidInput:from")]
    rows += [row("histogram_total", cases) for cases in grids]
    fractions = ["0/1", "1/2", "99/100", "1/1"]
    rows += [row("error_quantile", f"{grids[g]}|{fraction}")
             for g in (0, 3, 6, 7) for fraction in fractions]
    rows += [row("error_quantile", f"{grids[7]}|18446744073709551614/18446744073709551615")]
    rows += [row("error_quantile", f"-|{fraction}", error=f"InvalidInput:{name}")
             for fraction, name in [("0/0", "den"), ("2/1", "num"), ("1/0", "den")]]
    target = pathlib.Path(__file__).resolve().parents[2] / "tests/data/histogram_merge.tsv"
    target.write_text("\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
