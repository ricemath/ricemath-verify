# PLAN: ricemath-verify

Status: all rows of release 0.1 are done (version 0.1.0). The owner decides, and then publishes
(`docs/release-checklist-0.1.md`). Nothing is published; the crate has `publish = false`.

Plan row: shelf `verify` (`ricemathplan/domains/verify-scoreboard.md`, milestones V0 and V1; it grows from
`projects/P00-spectral-testkit.md`). File 27 section 5 names `ricemath-verify` the seed of the verify shelf:
"the report tools with the first report (V1)", not a function crate. Owner decision D47 = B (2026-12-01):
one real seed release in each shelf.

## Why the crate is worth it (risks of the shelf file: tone of reports, R4-9; "verified" wording, C12)

1. The ricemath gates and the verify reports need one scoring core: ULP distance, class match of NaN,
   infinities and signed zeros, tolerance tiers, a heat map. Today each crate types its own replay helper.
2. No small `no_std` Rust crate gives exact ULP distances with stated rules for `+0`/`-0`, NaN payloads,
   infinities and the `MAX` edge, plus a streaming score with no allocation.
3. Release 0.1 is small and useful by itself: a test author scores a function against fixture rows and
   writes a markdown table, on a microcontroller or in a test.
4. Every rule is checked by exact Python integer and `Fraction` models and by numpy and the standard
   library; the FFT report shows the harness on real libraries (numpy, scipy) with facts only.
5. Clean provenance: written from IEEE 754 as recalled and from the plan; no testing library read.

## Scope of release 0.1 (decisions the owner can change)

| Module | Items | Row |
|---|---|---|
| `ulp` | `ulp_distance`, `ulp_size` | seed |
| `metric` | `Class`, `class`, `class_match`, `abs_error`, `rel_error` | seed |
| `tolerance` | `Tolerance`, `check`, `first_passing` | TOLERANCE-MODEL |
| `histogram` | `Axis`, `XBin`, `x_bin`, `error_bin`, `Histogram` | ERROR-HISTOGRAM |
| `table` | `Table`, `Records`, `Record`, `parse_table`, `read_file` (feature `std`) | FIXTURE-TABLE-READER |
| `field` | `parse_f64`, `parse_f32`, `Expect`, `parse_expect`, `List`, `list`, `write_repr_f64` | FIELD-DECODERS |
| `vector` | `l2_norm`, `rel_l2_error`, `rel_max_error`, `max_abs_error` | VECTOR-NORM-ERRORS |
| `fractional` | `ulp_error` | FRACTIONAL-ULP-ERROR |
| `score` | `Score`, `write_summary` | SCORE-ACCUMULATOR |
| `report` | `write_markdown` | MARKDOWN-REPORT |
| `tools/verify/` | Python harness: adapter interface, runner, scoring, report template; `self-test` and `check` in the gate | seed (V0) |
| `docs/reports/` | `v1-fft.md` with its results file and MANIFEST: numpy.fft and scipy.fft against mpmath DFT, r2c and DCT-II fixtures | seed (V1) |

Scope cuts (later): a JSON fixture format (P00 names `.jsonl`; all ricemath crates use TSV today); a
generated binary that runs a Rust crate as a target (the Rust targets rustfft, oxifft, scirs2-fft and
apollo-fft: the four archives are in docs/sources/crates/, test runs only; a runner for rustfft is in
tools/verify/targets/; the dependency archives are not vendored yet, so none is built); error-growth fits over N; speed; scheduled re-runs and a badge
(D16: later); public report pages (D8, R4-9); reports V2 (special functions, Bessel, steam, solar position).

## Design points

- G1. Float: the sealed trait `Float` (`src/float.rs`) for `f32` and `f64`, with the bit pattern as `u64`;
  `sqrt`, `frexp` and `ldexp` through `libm`, so results are the same bits on every platform.
- G2. Errors: one `#[non_exhaustive]` enum `Error`: `InvalidInput { name, reason }` (the first bad argument
  in the order of the signature), `NoValue` (a result that is not finite in its type), `Format { line,
  reason }` (a fixture text), `Io` (feature `std`). `#![forbid(unsafe_code)]`; `no_std` without the default
  feature `std`; no allocation (only `table::read_file` allocates, feature `std`).
- G3. Every function checks its arguments first, in the order of the signature.
- G4. ULP distance: the ordered line of the values of a type, `+0` and `-0` one point; `None` for a NaN,
  for exactly one infinity and for infinities of opposite sign; `Some(0)` for equal infinities; the largest
  distance (`-MAX` to `MAX`) fits in `u64`. `ulp_size(x)`: `2^(max(e, emin) - p + 1)`, finite at `MAX`.
- G5. Class: nine classes from the bit pattern. Class match: an expected NaN needs a NaN (payload and sign
  not compared), an expected infinity or zero needs the same bit pattern (the sign of a zero counts), an
  expected finite nonzero value needs a finite value. `abs_error` is rounded once; `rel_error` has an
  overflow path (halves) and is within `2 eps`; an expected 0 has no relative error (`InvalidInput`).
- G6. Tolerance: `AbsRel { abs, rel }` passes `(got - expected).abs() <= abs + rel * expected.abs()` in
  the type (one rounding per operation); `Ulps(n)` passes `ulp_distance <= n`; NaN and infinite values go
  by the class match; an expected 0 with `abs = 0` and `rel > 0` is the typed error `InvalidInput
  expected`. Tiers are checked in order; the first that passes is the tier of the case.
- G7. Fixture table format (read from the ricemath fixture files): `#` header lines, one column line, tab-
  separated records with the field count of the column line, `#` comments after the column line, one `\r`
  removed per line; `Format { line }` errors.
- G8. Histogram: input bins on a linear or log10 axis (`floor(t * bins)`, clamped; `Under`, `Over`, `Nan`
  outside), error bins by the bit length of the ULP distance (0, 1, 2-3, 4-7, ..., a last bin for no finite
  distance). Const sizes `X` and `Y`, no allocation.
- G9. Score: per case the class match, the first passing tier (or failed, or no verdict), the largest ULP
  distance and absolute error with the first case index, and the histogram cell; a one-line summary.
- G10. Report: a fixed markdown layout (`src/report.rs`); floats in the Python `repr` form.
- G11. Field decoders: the grammar and rounding of core `str::parse`; error tokens `-`, `NoValue`,
  `InvalidInput:<name>`, `Format:<line>`, `Io`; `,` or `;` lists with `-` for the empty list; the Python
  `repr` text of an `f64` (shortest round-trip digits; fixed notation for `-4 < p <= 16`).
- G12. Vector errors: the scaled l2 norm `m sqrt(sum (|v_i|/m)^2)` (no overflow or underflow of the
  squares); relative l2 and max errors; the largest absolute error with its first index.
- G13. Fractional ULP error: `|got - oracle| / u`, `u` the ULP of the type of `got` at `|oracle|`.

## Fixture layout

`exact.tsv`: columns `function, type, args, error, value, x`. `type` is `f64`, `f32` or `-`. Floats are bit
patterns (`0x` and 16 or 8 lower-case hex digits). Texts in `args` and `value` are escaped (`\\`, `\t`, `\n`,
`\r`); `tests/common/mod.rs` undoes the escapes of `value`, and `common::unescape` those of `args`.

| Function | args | value |
|---|---|---|
| `ulp_distance`, `class_match`, `abs_error` | `a,b` / `expected,got` | the distance or `none`; `true`/`false`; the bits |
| `ulp_size`, `class` | `x` | the bits; the class name (`Class::name`) |
| `check` | `<tier>,expected,got` | `true` or `false` |
| `first_passing` | `<tier>,...,<tier>,expected,got` | the index or `none` |
| `x_bin` | `linear` or `log10`, `lo`, `hi` (f64 bits), `bins`, `x` (f64 bits) | `bin:<i>`, `under`, `over`, `nan` |
| `error_bin` | `bins,<d or none>` | the bin |
| `parse_table` | the escaped text | `columns=..;header=..;records=..;lines=..;first=..` (`src/table.rs`) |
| `read_file` | a path relative to the repository root | `bytes=<n>;lines=<count of \n>` |
| `parse_f64`, `parse_f32`, `parse_expect` | the escaped text | the bits or `nan`; the token (`value` for `-`) |
| `list` | `<separator>|<text>` | `<count>:<item>|<item>...` |
| `write_repr_f64` | `x` (bits) | the text |
| `max_abs_error` | `<expected list>|<got list>` | `<bits>@<index>` |
| `write_summary` | `<3 tiers>|<axis kind>,lo,hi|<cases>` | the summary line (`src/score.rs`) |
| `write_markdown` | `<title>|` and the args of `write_summary` | the whole report text |

Tier tokens: `absrel:<abs bits>:<rel bits>` or `ulps:<n>`. Cases: `index:input:expected:got` (input f64).

`values.tsv`: columns `function, type, args, error, o, k, x` for `rel_error`, `l2_norm`, `rel_l2_error`,
`rel_max_error` (args as above; vectors are `,` lists, two vectors `|`-separated) and `ulp_error` (args
`oracle` f64 bits, `got` bits of the type; the result is `f64` in every row).

`fft.tsv`: the input of the report harness (not of the crate): columns `transform, case, n, edge, input, o`.

## Sources and validation routes

- Route O: exact models in Python integers and `Fraction` (`tools/oracle/formulas.py`): the value of every
  bit pattern, IEEE rounding to nearest even with subnormals and overflow, the ordered line counted from the
  value; mpmath at 50 digits for log10 bins and the FFT oracle.
- Route S: a second method where one exists: the signed ordinal of the bit pattern (ULP distance and size);
  mpmath at the precision of the type (absolute error); mpmath `expjpi` sums at 60 digits and the energy
  identities (FFT fixtures). The generator stops when O and S differ.
- Route X: `math.nextafter` steps and `numpy.nextafter` (ULP distance), `math.ulp` and `numpy.spacing` (ULP
  size and fractional error), numpy class tests, numpy float32 and float64 arithmetic (errors, tolerance
  verdicts, histogram bins), `numpy.linalg.norm`, Python `float()` and `str(numpy.float64)`. Rows with no
  independent package have `x = -` (table, tokens, lists, score, report).
- Route P: the property tests of each test file (symmetry, monotone steps, scale invariance, sums of
  counts).
- A probe on 2026-12-01 parsed all 164 `parse_f64` and `parse_f32` texts with core `str::parse` on the
  build box: every result equals the fixture. The probe is not in the repository.
- Hard cases with rows: subnormals, `+0`/`-0`, `+-inf`, quiet, signaling and payload NaNs, `MAX` and its
  neighbours (all pairs), the overflow path of `rel_error` (`MAX` and `-MAX`), an expected 0 with a relative
  tolerance (typed error), bounds at the edge of a tier, log10 axes down to `5e-324`, decimal ties of f32
  and f64, vectors of `1e300` and subnormal entries, `[MAX, MAX]` (overflow of the norm).

## Accuracy table

Rows and largest error (`worst`) of each function and type, from `docs/validation-report.json`. `0` is a
measured largest error of 0 in the unit of the function; a function with no float type has type `-`.

| Function | Type | Rows | Error rows | Largest error |
|---|---|---|---|---|
| `ulp_distance` | f64 | 864 | 0 | 0 |
| `ulp_distance` | f32 | 864 | 0 | 0 |
| `ulp_size` | f64 | 68 | 8 | 0 |
| `ulp_size` | f32 | 68 | 8 | 0 |
| `class` | f64 | 68 | 0 | 0 |
| `class` | f32 | 68 | 0 | 0 |
| `class_match` | f64 | 794 | 0 | 0 |
| `class_match` | f32 | 794 | 0 | 0 |
| `abs_error` | f64 | 173 | 71 | 0 |
| `abs_error` | f32 | 173 | 71 | 0 |
| `rel_error` | f64 | 133 | 45 | 5.000e-1 |
| `rel_error` | f32 | 133 | 45 | 5.000e-1 |
| `check` | f64 | 653 | 9 | 0 |
| `check` | f32 | 653 | 9 | 0 |
| `first_passing` | f64 | 120 | 26 | 0 |
| `first_passing` | f32 | 120 | 26 | 0 |
| `x_bin` | - | 848 | 9 | 0 |
| `error_bin` | - | 98 | 28 | 0 |
| `parse_table` | - | 20 | 11 | 0 |
| `read_file` | - | 4 | 2 | 0 |
| `parse_f64` | f64 | 82 | 28 | 0 |
| `parse_f32` | f32 | 82 | 28 | 0 |
| `parse_expect` | - | 17 | 11 | 0 |
| `list` | - | 11 | 5 | 0 |
| `write_repr_f64` | f64 | 63 | 0 | 0 |
| `l2_norm` | f64 | 26 | 3 | 8.657e-1 |
| `l2_norm` | f32 | 26 | 3 | 8.153e-1 |
| `rel_l2_error` | f64 | 47 | 6 | 4.755e14 |
| `rel_l2_error` | f32 | 47 | 6 | 5.285e5 |
| `rel_max_error` | f64 | 47 | 6 | 0 |
| `rel_max_error` | f32 | 47 | 6 | 4.072e-1 |
| `max_abs_error` | f64 | 47 | 4 | 0 |
| `max_abs_error` | f32 | 47 | 4 | 0 |
| `ulp_error` | f64 | 51 | 4 | 0 |
| `ulp_error` | f32 | 51 | 3 | 0 |
| `write_summary` | f64 | 8 | 0 | 0 |
| `write_summary` | f32 | 8 | 0 | 0 |
| `write_markdown` | f64 | 8 | 0 | 0 |
| `write_markdown` | f32 | 8 | 0 | 0 |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `tests/common/` or `tools/`. If a row cannot meet a
fixture row with a method that follows the stub doc, the author does not change the fixture and writes in
the commit message: the function, the fixture rows (arguments), the expected and the actual text (or the
largest error in units of the bound), and the method used. The owner then decides on a new generator run.

## The report harness and the first report

`tools/verify/harness.py` (standard library; the adapters import numpy or scipy only when they run):
`self-test` and `check` run in the gate; `run` makes a report in the oracle environment of the owner.
Report V1 (`docs/reports/v1-fft.md`, 2026-12-01): numpy 2.5.5 and scipy 1.18.1, f64 and f32, 675 results.
The report is NOT published: outward posts wait for D8; a negative finding waits for the notice rule R4-9.
numpy.fft and scipy.fft share the pocketfft lineage (not independent). The Rust targets are named "not run".
Rows do not change `tools/verify/` or `docs/reports/`.

## Rows

Key prefix `VERIFY-`.

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `ulp`, `metric`, oracle, fixtures, stubs, specs, harness, report V1, gate | - |
| TOLERANCE-MODEL | `tolerance` | - |
| ERROR-HISTOGRAM | `histogram` | - |
| FIXTURE-TABLE-READER | `table` | - |
| FIELD-DECODERS | `field` | - |
| VECTOR-NORM-ERRORS | `vector` | - |
| FRACTIONAL-ULP-ERROR | `fractional` | - |
| SCORE-ACCUMULATOR | `score` | TOLERANCE-MODEL, ERROR-HISTOGRAM |
| MARKDOWN-REPORT | `report` | SCORE-ACCUMULATOR, FIELD-DECODERS |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | The C library `capi/`, its tests and `docs/c-api.md` | release rows |
| WASM-1 to -4 | The WebAssembly module `wasm/`, JavaScript wrapper, types, fixture replay and `docs/wasm.md` with its example | C-LIBRARY-1 to -7 |
| VERIFY-PYTHON-1 to -4 | The ctypes package `python/`, fixture replay, thread tests and `docs/python.md` with its checked example | C-LIBRARY-1 to -7 |

The six rows without a dependency edit disjoint files and run in parallel. Only the seed and the report
row edit `src/lib.rs` and `tools/gate.sh`; only the seed and the release row edit `Cargo.toml`,
`README.md`, `CHANGELOG.md` and `PLAN.md`.

## Later, not in 0.1

Reports V2 (special functions, Bessel, steam tables, solar position) and V3 (scheduled re-runs; badge D16);
the Rust target runners of oxifft, scirs2-fft and apollo-fft, and the build of all four (once their dependency
archives are vendored in docs/sources/crates/); error-growth
fits over N (P00); the JSON fixture schema of P00; a Python package of the harness; public report pages.

## Not measured or not done in the seed

- No book or standard text was read: the IEEE 754 citations are `read: none` with locator `missing`; the
  plan files and the fixture files of other ricemath crates were read (`read: direct`).
- The stub functions do not exist yet; the seed tests prove that the oracle values pass the replay helpers
  and that broken values fail (`tests/replay_guard.rs`).
- The rules of the stubs were checked only by the Python models of the generator (and the parse probe);
  the rows are the first Rust code that follows them.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. Speed is not measured.
