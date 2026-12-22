"""Report harness of the verify shelf: adapters, runner, scoring and the markdown report.

Milestone V0 (harness, adapter interface, report template) and V1 (the FFT family report).

Commands, from the repository root:

    python3 -I tools/verify/harness.py self-test
        The gate: a standard-library target (naive sums in Python floats) over the small rows
        of tests/fixtures/fft.tsv; the scoring must accept it and must reject a broken target.
    python3 -I tools/verify/harness.py check
        The gate: docs/reports/MANIFEST holds the sha256 of each report file and its inputs, and
        each report equals the report that this harness renders from its results file.
    <oracle python> -I tools/verify/harness.py run --date YYYY-MM-DD --name v1-fft
        The report run (needs numpy and scipy): writes docs/reports/<name>.tsv (results),
        docs/reports/<name>.md (report) and docs/reports/MANIFEST.

The harness needs only the Python standard library, except the numpy and scipy adapters.
"""

from __future__ import annotations

import argparse
import asyncio
import cmath
import hashlib
import importlib
import math
import pathlib
import platform
import sys
from dataclasses import dataclass
from fractions import Fraction
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FFT = ROOT / "tests" / "fixtures" / "fft.tsv"
REPORTS = ROOT / "docs" / "reports"
EPS = {"f64": 2.0**-52, "f32": 2.0**-23}
TAU = {"f64": 2.0**-1074, "f32": 2.0**-149}
TIERS = ((1, 1.0), (2, 4.0), (3, 32.0))
COLUMNS = [
    "target",
    "transform",
    "precision",
    "case",
    "n",
    "edge",
    "outcome",
    "dtype",
    "rel_l2",
    "units",
    "tier",
]
NOT_RUN = [
    (
        "rustfft 6.4.1 (MIT or Apache-2.0)",
        "Rust crate",
        (
            "not run: the archive is in docs/sources/crates/; its 6 direct dependencies"
            " (num-complex, num-integer, num-traits, primal-check, strength_reduce, transpose)"
            " and their own dependencies are not vendored yet"
        ),
    ),
    (
        "oxifft 0.4.2 (Apache-2.0)",
        "Rust crate",
        (
            "not run: the archive is in docs/sources/crates/; its dependencies (hashbrown, libm,"
            " num-complex, num-traits, oxifft-codegen, serde, spin and their own dependencies)"
            " are not vendored yet"
        ),
    ),
    (
        "scirs2-fft 0.6.6 (Apache-2.0)",
        "Rust crate",
        (
            "not run: the archive is in docs/sources/crates/; its dependencies (scirs2-core,"
            " num_cpus, serde, serde_json, thiserror and their own dependencies) are not vendored"
            " yet; the count of other crates is not measured"
        ),
    ),
    (
        "apollo-fft 0.34.0 (MIT)",
        "Rust crate",
        (
            "not run: the archive is in docs/sources/crates/; 14 direct dependencies"
            " (apollo-fft-macros, leto, moirai and others) are not vendored yet; the count of"
            " other crates is not measured"
        ),
    ),
]
TARGETS_DIR = ROOT / "target" / "verify-targets"
F32_EDGES = ("-", "E02", "E08")
CAUGHT = (
    ValueError,
    TypeError,
    ZeroDivisionError,
    OverflowError,
    IndexError,
    RuntimeError,
)


@dataclass(frozen=True)
class Case:
    """One row of tests/fixtures/fft.tsv."""

    transform: str
    case: str
    n: int
    edge: str
    values: list[float]
    oracle: list[float] | None


@dataclass(frozen=True)
class Target:
    """A library under test: the adapter interface (one function per target makes one).

    run(transform, values, precision) returns the output as interleaved floats (a complex
    value is re, im) and the name of the output type; it raises for an input it refuses.
    """

    name: str
    package: str
    version: str
    licence: str
    note: str
    transforms: tuple[str, ...]
    run: Callable[[str, list[float], str], tuple[list[float], str]]


def load_cases(path: pathlib.Path = FFT) -> list[Case]:
    """Return the rows of an FFT fixture file."""
    lines = [ln for ln in path.read_text(encoding="utf-8").splitlines() if not ln.startswith("#")]
    if lines[0] != "transform\tcase\tn\tedge\tinput\to":
        msg = f"{path}: column line"
        raise ValueError(msg)
    cases = []
    for line in lines[1:]:
        t, c, n, edge, inp, out = line.split("\t")
        values = [] if inp == "-" else [float(v) for v in inp.split(";")]
        oracle = None if out == "-" else [float(v) for v in out.split(";")]
        cases.append(Case(t, c, int(n), edge, values, oracle))
    return cases


# ---------------------------------------------------------------------------------------------
# Adapters
# ---------------------------------------------------------------------------------------------


def complex_of(values: list[float]) -> list[complex]:
    """Return the complex values of an interleaved list."""
    return [complex(values[i], values[i + 1]) for i in range(0, len(values), 2)]


def interleave(values: list[complex]) -> list[float]:
    """Return re, im, re, im, ... of complex values."""
    out: list[float] = []
    for v in values:
        out += [float(v.real), float(v.imag)]
    return out


def naive(transform: str, values: list[float], precision: str) -> tuple[list[float], str]:
    """Return the transform by direct sums in Python floats (the self-test target)."""
    if precision != "f64":
        msg = "the standard-library target has f64 only"
        raise ValueError(msg)
    n = len(values) // 2 if transform == "dft" else len(values)
    if n == 0:
        msg = "empty input"
        raise ValueError(msg)
    if transform == "dct2":
        out = [
            2
            * math.fsum(
                x * math.cos(math.pi * k * (2 * j + 1) / (2 * n)) for j, x in enumerate(values)
            )
            for k in range(n)
        ]
        return out, "float"
    xs = complex_of(values) if transform == "dft" else [complex(v) for v in values]
    tw = [cmath.exp(-2j * math.pi * m / n) for m in range(n)]
    full = [sum(x * tw[(j * k) % n] for j, x in enumerate(xs)) for k in range(n)]
    if transform == "rfft":
        full = full[: n // 2 + 1]
    return interleave(full), "complex"


def stdlib_target() -> Target:
    """Return the standard-library target of the self-test (not a library under test)."""
    return Target(
        "stdlib-naive",
        "python",
        platform.python_version(),
        "PSF-2.0",
        "direct sums in Python floats; self-test only",
        ("dft", "rfft", "dct2"),
        naive,
    )


def numpy_target() -> Target:
    """Return the numpy.fft adapter (numpy is imported here, not at start)."""
    np = importlib.import_module("numpy")

    def run(transform: str, values: list[float], precision: str) -> tuple[list[float], str]:
        real = np.float64 if precision == "f64" else np.float32
        cplx = np.complex128 if precision == "f64" else np.complex64
        if transform == "dft":
            y = np.fft.fft(np.array(complex_of(values), dtype=cplx))
        else:
            y = np.fft.rfft(np.array(values, dtype=real))
        return interleave(list(y)), str(y.dtype)

    return Target(
        "numpy",
        "numpy",
        np.__version__,
        "BSD-3-Clause",
        "numpy.fft (pocketfft lineage)",
        ("dft", "rfft"),
        run,
    )


def scipy_target() -> Target:
    """Return the scipy.fft adapter."""
    np = importlib.import_module("numpy")
    sp = importlib.import_module("scipy")
    sfft = importlib.import_module("scipy.fft")

    def run(transform: str, values: list[float], precision: str) -> tuple[list[float], str]:
        real = np.float64 if precision == "f64" else np.float32
        cplx = np.complex128 if precision == "f64" else np.complex64
        if transform == "dft":
            y = sfft.fft(np.array(complex_of(values), dtype=cplx))
            return interleave(list(y)), str(y.dtype)
        if transform == "rfft":
            y = sfft.rfft(np.array(values, dtype=real))
            return interleave(list(y)), str(y.dtype)
        y = sfft.dct(np.array(values, dtype=real), type=2)
        return [float(v) for v in y], str(y.dtype)

    return Target(
        "scipy",
        "scipy",
        sp.__version__,
        "BSD-3-Clause",
        "scipy.fft (pocketfft lineage)",
        ("dft", "rfft", "dct2"),
        run,
    )


async def spawn(exe: str, args: tuple[str, ...], data: bytes) -> tuple[int, bytes, bytes]:
    """Run a program with data on stdin; return its exit code, stdout and stderr."""
    proc = await asyncio.create_subprocess_exec(
        exe,
        *args,
        stdin=asyncio.subprocess.PIPE,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    out, err = await proc.communicate(data)
    return proc.returncode if proc.returncode is not None else -1, out, err


def runner_target(name: str, version: str, licence: str) -> Target | None:
    """Return the adapter of a Rust runner built in target/verify-targets, or None if not built.

    The runner (tools/verify/targets/<name>) reads one float per line on stdin (a complex value
    is re, im), takes the transform and the precision as arguments, and writes the output type
    and then one float per line. Exit code 2 means that it refused the input.
    """
    exe = TARGETS_DIR / name / "release" / f"target-{name}"
    if not exe.is_file():
        return None

    def run(transform: str, values: list[float], precision: str) -> tuple[list[float], str]:
        text = "\n".join(repr(v) for v in values) + "\n"
        code, out, err = asyncio.run(
            asyncio.wait_for(spawn(str(exe), (transform, precision), text.encode()), 120)
        )
        if code == 2:
            msg = err.decode().strip() or "refused"
            raise ValueError(msg)
        if code != 0:
            msg = f"runner exit {code}"
            raise RuntimeError(msg)
        lines = out.decode().split("\n")
        return [float(v) for v in lines[1:] if v], lines[0]

    return Target(
        name,
        name,
        version,
        licence,
        "Rust crate, runner in tools/verify/targets",
        ("dft", "rfft"),
        run,
    )


# ---------------------------------------------------------------------------------------------
# Runner and scoring
# ---------------------------------------------------------------------------------------------


def rel_l2(y: list[float], o: list[float]) -> float:
    """Return ||y - o||_2 / ||o||_2, exact in Fraction (0 or inf when o is all 0)."""
    num = sum((Fraction(a) - Fraction(b)) ** 2 for a, b in zip(y, o, strict=True))
    den = sum(Fraction(b) ** 2 for b in o)
    if den == 0:
        return 0.0 if num == 0 else math.inf
    q = num / den
    return math.inf if q > Fraction(10) ** 300 else math.sqrt(q)


def units_of(y: list[float], o: list[float], n: int, precision: str) -> float:
    """Return ||y - o|| / (eps log2(max(n, 2)) ||o|| + tau sqrt(m)), m = len(o).

    tau is the smallest positive subnormal value of the precision: the rounding of each
    output to the grid of the type cannot do better, so subnormal outputs are not counted
    against a target.
    """
    num = sum((Fraction(a) - Fraction(b)) ** 2 for a, b in zip(y, o, strict=True))
    den = sum(Fraction(b) ** 2 for b in o)
    if num == 0:
        return 0.0
    eps_l = Fraction(EPS[precision]) * Fraction(math.log2(max(n, 2)))
    scale = eps_l * fsqrt(den) + Fraction(TAU[precision]) * fsqrt(Fraction(len(o)))
    q = fsqrt(num) / scale
    return math.inf if q > Fraction(10) ** 300 else float(q)


def fsqrt(x: Fraction) -> Fraction:
    """Return the square root of x >= 0 to about 16 digits, for any size of x."""
    if x == 0:
        return Fraction(0)
    k = (x.numerator.bit_length() - x.denominator.bit_length()) // 2
    return Fraction(math.sqrt(x / Fraction(4) ** k)) * Fraction(2) ** k


def tier_of(units: float) -> str:
    """Return the tier of an error in units u: 1, 2, 3 or F."""
    for name, limit in TIERS:
        if units <= limit:
            return str(name)
    return "F"


def outcome_of(y: list[float]) -> str:
    """Return the outcome text of an output: value, or the count of NaN and inf entries."""
    nan = sum(1 for v in y if math.isnan(v))
    inf = sum(1 for v in y if math.isinf(v))
    if nan == 0 and inf == 0:
        return "value"
    return f"non-finite: nan {nan}, inf {inf} of {len(y)}"


def run_case(target: Target, case: Case, precision: str) -> dict[str, str]:
    """Run one case on one target; return one results row."""
    row = {
        "target": target.name,
        "transform": case.transform,
        "precision": precision,
        "case": case.case,
        "n": str(case.n),
        "edge": case.edge,
        "outcome": "",
        "dtype": "-",
        "rel_l2": "-",
        "units": "-",
        "tier": "-",
    }
    try:
        y, dtype = target.run(case.transform, case.values, precision)
    except CAUGHT as exc:
        row["outcome"] = f"raised {type(exc).__name__}"
        return row
    row["dtype"] = dtype
    row["outcome"] = outcome_of(y)
    if case.oracle is None:
        return row
    if len(y) != len(case.oracle):
        row["outcome"] = f"length {len(y)}, expected {len(case.oracle)}"
        row["tier"] = "F"
        return row
    if row["outcome"] != "value":
        row["tier"] = "F"
        return row
    r = rel_l2(y, case.oracle)
    u = units_of(y, case.oracle, case.n, precision)
    row["rel_l2"], row["units"], row["tier"] = repr(r), repr(u), tier_of(u)
    return row


def run_target(target: Target, cases: list[Case], precisions: tuple[str, ...]) -> list[dict]:
    """Run every case of the target's transforms in each precision."""
    rows = []
    for precision in precisions:
        for case in cases:
            if case.transform not in target.transforms:
                continue
            if precision == "f32" and case.edge not in F32_EDGES:
                continue
            rows.append(run_case(target, case, precision))
    return rows


# ---------------------------------------------------------------------------------------------
# Results file and report
# ---------------------------------------------------------------------------------------------


def write_results(meta: dict[str, str], rows: list[dict]) -> str:
    """Return the text of a results file: '# key: value' lines, the column line, the rows."""
    head = [f"# {k}: {v}" for k, v in meta.items()]
    body = ["\t".join(r[c] for c in COLUMNS) for r in rows]
    return "\n".join([*head, "\t".join(COLUMNS), *body]) + "\n"


def read_results(text: str) -> tuple[dict[str, str], list[dict]]:
    """Return the meta lines and the rows of a results file."""
    meta: dict[str, str] = {}
    rows = []
    lines = text.splitlines()
    for line in lines:
        if line.startswith("# "):
            key, _, value = line[2:].partition(": ")
            meta[key] = value
    body = [ln for ln in lines if not ln.startswith("#")]
    if body[0] != "\t".join(COLUMNS):
        msg = "results: column line"
        raise ValueError(msg)
    rows = [dict(zip(COLUMNS, ln.split("\t"), strict=True)) for ln in body[1:]]
    return meta, rows


def summary_rows(rows: list[dict]) -> list[str]:
    """Return the lines of the results table (one per target, transform and precision)."""
    keys: list[tuple[str, str, str]] = []
    for r in rows:
        k = (r["target"], r["transform"], r["precision"])
        if k not in keys:
            keys.append(k)
    out = [
        (
            "| target | transform | precision | cases | T1 | T2 | T3 | F | largest error (u) "
            "| at case | output type |"
        ),
        "|---|---|---|---|---|---|---|---|---|---|---|",
    ]
    for k in keys:
        mine = [
            r
            for r in rows
            if (r["target"], r["transform"], r["precision"]) == k and r["tier"] != "-"
        ]
        if not mine:
            continue
        count = {t: sum(1 for r in mine if r["tier"] == t) for t in ("1", "2", "3", "F")}
        scored = [r for r in mine if r["units"] != "-"]
        worst = max(scored, key=lambda r: float(r["units"]), default=None)
        big = f"{float(worst['units']):.3g}" if worst else "-"
        at = worst["case"] if worst else "-"
        types = ", ".join(sorted({r["dtype"] for r in mine}))
        out.append(
            f"| {k[0]} | {k[1]} | {k[2]} | {len(mine)} | {count['1']} | {count['2']} "
            f"| {count['3']} | {count['F']} | {big} | {at} | {types} |"
        )
    return out


def render(meta: dict[str, str], rows: list[dict]) -> str:
    """Return the markdown report (the V0 template filled with the results)."""
    targets = [v for k, v in meta.items() if k.startswith("target ")]
    out = [
        f"# Accuracy report {meta['report']}: FFT family (draft, not published)",
        "",
        (
            f"Date: {meta['date']}. Harness: tools/verify/harness.py {meta['harness']}. "
            f"Python {meta['python']}."
        ),
        "",
        "## Status of this report",
        "",
        (
            "- This report is NOT published. Outward posts wait for the owner decision D8. A report"
            " with a negative finding about a library waits for the notice rule R4-9 (a private"
            " notice to its authors with the failing cases, 30 days, facts only)."
        ),
        (
            "- It states facts only: the input, the oracle value, the result and the measured"
            " error."
            " It does not say how a library was written."
        ),
        "- Only libraries with a permissive licence are run. No GPL library is read or run (D9).",
        "",
        "## Targets",
        "",
        "| target | version | licence | transforms | note |",
        "|---|---|---|---|---|",
        *[f"| {t} |" for t in targets],
        "",
        (
            "numpy.fft and scipy.fft both use code of the pocketfft lineage. They are not"
            " independent of each other: agreement between them is not a second check."
        ),
        "",
        "Not run: " + "; ".join(f"{n} ({kind}): {why}" for n, kind, why in NOT_RUN) + ".",
        "",
        "## Oracle, cases and measure",
        "",
        (
            f"- Cases: tests/fixtures/fft.tsv (sha256 {meta['fixtures sha256']}): the forward DFT"
            " (sign -, no scaling), the r2c transform (the first n // 2 + 1 outputs) and the"
            " DCT-II without scaling (y_k = 2 sum x_j cos(pi k (2 j + 1) / (2 n))), lengths 1 to 64"
            " with random dyadic inputs (exact in f32 and f64) and the edge cases E01, E02, E03"
            " (n = 1031, prime), E04 (n = 2062), E06, E07 and E08 of the ricemath test plan."
        ),
        (
            "- Oracle: mpmath direct sums at 50 digits (closed forms for the impulse rows), rounded"
            " to the nearest float64 value."
        ),
        (
            "- Measure: the l2 error ||y - o|| in units u = eps log2(max(n, 2)) ||o|| + tau"
            " sqrt(m), eps = 2^-52 (f64) or 2^-23 (f32), tau the smallest positive subnormal value"
            " of the type, m the number of output values (tau sqrt(m) is the error of a correct"
            " rounding of subnormal outputs). The results file also holds the plain relative l2"
            " error. Tiers: T1 <= 1 u, T2 <= 4 u, T3 <= 32 u, F above"
            " or a result that is not finite or has the wrong length. The f32 rows (E13) use the"
            " f32 inputs of the random rows; the oracle is the same."
        ),
        "",
        "## Results",
        "",
        *summary_rows(rows),
        "",
        "## Edge cases with no oracle (behaviour only, no verdict)",
        "",
        "| target | transform | precision | case | edge | outcome |",
        "|---|---|---|---|---|---|",
        *[
            f"| {r['target']} | {r['transform']} | {r['precision']} | {r['case']} | {r['edge']} "
            f"| {r['outcome']} |"
            for r in rows
            if r["edge"] in ("E01", "E06")
        ],
        "",
        "## Hard cases with a verdict",
        "",
        "| target | transform | precision | case | edge | error (u) | tier |",
        "|---|---|---|---|---|---|---|",
        *[
            f"| {r['target']} | {r['transform']} | {r['precision']} | {r['case']} | {r['edge']} "
            f"| {fmt_units(r['units'])} | {r['tier']} |"
            for r in rows
            if r["edge"] in ("E03", "E04", "E07")
        ],
        "",
        "## Not in this report",
        "",
        (
            "- E05 (n above 2^31), E09 to E12 and E14 to E16 of the test plan: not applicable to"
            " this one-dimensional run, or later. Speed is not measured."
        ),
        "- Rust targets: see Targets.",
        "",
    ]
    return "\n".join(out)


def fmt_units(units: str) -> str:
    """Return a units value with 3 digits, or '-'."""
    return "-" if units == "-" else f"{float(units):.3g}"


def sha(path: pathlib.Path) -> str:
    """Return the sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


# ---------------------------------------------------------------------------------------------
# Commands
# ---------------------------------------------------------------------------------------------


def command_run(date: str, name: str) -> int:
    """Run numpy and scipy on every case; write the results, the report and the MANIFEST."""
    cases = load_cases()
    targets = [numpy_target(), scipy_target()]
    built = [
        runner_target("rustfft", "6.4.1", "MIT OR Apache-2.0"),
        runner_target("oxifft", "0.4.2", "Apache-2.0"),
    ]
    targets += [t for t in built if t is not None]
    meta = {
        "report": name.split("-", 1)[0].upper(),
        "date": date,
        "harness": VERSION,
        "python": platform.python_version(),
        "fixtures sha256": sha(FFT),
    }
    rows: list[dict] = []
    for t in targets:
        meta[f"target {t.name}"] = (
            f"{t.name} | {t.package} {t.version} | {t.licence} | "
            f"{', '.join(t.transforms)} | {t.note}"
        )
        rows += run_target(t, cases, ("f64", "f32"))
    REPORTS.mkdir(parents=True, exist_ok=True)
    (REPORTS / f"{name}.tsv").write_text(write_results(meta, rows), encoding="utf-8")
    (REPORTS / f"{name}.md").write_text(render(meta, rows), encoding="utf-8")
    files = [
        f"docs/reports/{name}.md",
        f"docs/reports/{name}.tsv",
        "tests/fixtures/fft.tsv",
        "tools/verify/harness.py",
    ]
    lines = ["# sha256 path; made by tools/verify/harness.py run; checked by its check command"]
    lines += [f"{sha(ROOT / f)} {f}" for f in files]
    (REPORTS / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(rows)} results; report docs/reports/{name}.md")
    return 0


def manifest_faults(listed: list[str]) -> list[str]:
    """Read docs/reports/MANIFEST into listed and return the faults of its digests."""
    faults = []
    manifest = REPORTS / "MANIFEST"
    for line in manifest.read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or not line.strip():
            continue
        digest, rel = line.split(" ", 1)
        listed.append(rel)
        path = ROOT / rel
        if not path.is_file():
            faults.append(f"{rel}: listed in MANIFEST but missing")
        elif sha(path) != digest:
            faults.append(f"{rel}: sha256 differs from docs/reports/MANIFEST")
    return faults


def report_fault(path: pathlib.Path) -> str | None:
    """Return the fault of a results file whose report does not re-render, or None."""
    meta, rows = read_results(path.read_text(encoding="utf-8"))
    report = path.with_suffix(".md")
    if not report.is_file() or report.read_text(encoding="utf-8") != render(meta, rows):
        return f"docs/reports/{path.name}: the report differs from the render of its results"
    return None


def command_check() -> int:
    """Check docs/reports/MANIFEST and re-render each report from its results file."""
    listed: list[str] = []
    faults = manifest_faults(listed)
    for path in sorted(REPORTS.iterdir()):
        rel = f"docs/reports/{path.name}"
        if path.name != "MANIFEST" and rel not in listed:
            faults.append(f"{rel}: not listed in docs/reports/MANIFEST")
        if path.suffix == ".tsv":
            fault = report_fault(path)
            if fault:
                faults.append(fault)
    for f in faults:
        print(f"harness check: {f}", file=sys.stderr)
    if faults:
        return 1
    print(f"harness check: {len(listed)} files match docs/reports/MANIFEST; reports re-render")
    return 0


def command_self_test() -> int:
    """Score the standard-library target and a broken one on the small rows."""
    # The small rows keep the gate short. Subnormal inputs (E07) lose bits in the naive sums,
    # so only the rows of normal inputs must pass.
    cases = [c for c in load_cases() if c.n <= 24]
    good = run_target(stdlib_target(), cases, ("f64",))
    faults = [
        f"stdlib target: {r['transform']} {r['case']} tier {r['tier']}"
        for r in good
        if r["tier"] == "F" and r["edge"] in F32_EDGES
    ]
    scored = [r for r in good if r["tier"] != "-"]
    edges = [r for r in good if r["edge"] in ("E01", "E06")]
    if len(scored) < 60 or any(r["outcome"] == "value" for r in edges if r["edge"] == "E01"):
        faults.append("stdlib target: too few scored rows, or an empty input gave a value")

    def broken(transform: str, values: list[float], precision: str) -> tuple[list[float], str]:
        y, t = naive(transform, values, precision)
        return [v * (1 + 1e-9) + 1e-9 for v in y], t

    bad = run_target(
        Target("broken", "python", "-", "-", "-", ("dft", "rfft", "dct2"), broken),
        cases,
        ("f64",),
    )
    if not all(r["tier"] in ("F", "-") for r in bad):
        faults.append("the scoring accepted a broken target")
    meta = {
        "report": "SELFTEST",
        "date": "-",
        "harness": VERSION,
        "python": "-",
        "fixtures sha256": "-",
        "target stdlib-naive": "stdlib-naive | - | - | - | -",
    }
    text = write_results(meta, good)
    meta2, rows2 = read_results(text)
    if render(meta2, rows2) != render(meta, good) or "NOT published" not in render(meta, good):
        faults.append("results file round trip or report template")
    for f in faults:
        print(f"harness self-test: {f}", file=sys.stderr)
    if faults:
        return 1
    print(f"harness self-test: {len(scored)} scored rows pass, a broken target fails")
    return 0


def main() -> int:
    """Parse the command line and run a command."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("self-test")
    sub.add_parser("check")
    run = sub.add_parser("run")
    run.add_argument("--date", required=True)
    run.add_argument("--name", default="v1-fft")
    args = parser.parse_args()
    if args.command == "run":
        return command_run(args.date, args.name)
    if args.command == "check":
        return command_check()
    return command_self_test()


if __name__ == "__main__":
    sys.exit(main())
