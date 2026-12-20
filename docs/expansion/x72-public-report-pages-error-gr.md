# X72: report pages, error growth, speed, fixture schema and harness package

This row adds no public Rust function. The error-growth fit is already present;
the remaining items are left out under the recorded scope decisions below.
`PLAN.md` is unchanged. Its release-0.1 and seed descriptions are historical:
the current implementation and spec establish that the growth fit now exists.

## Disposition of every requested item

| Requested item | Status | Evidence and reason |
|---|---|---|
| Public report pages | Left out | `PLAN.md:40-43` defers them under D8 and R4-9. `PLAN.md:187-194` says outward posts wait for D8 and negative findings wait for R4-9. `AGENTS.md`, Report rule 3, says reports are not published. The existing Markdown writer is not a public report site. |
| Error-growth fits over N | Already present | `src/score.rs:91` implements `score::growth_fit`; `spec/score_growth.yaml` has status `implemented`. `tests/growth.rs` checks independent oracle rows and properties for both float types. No second implementation is needed. |
| Speed report | Left out | `PLAN.md:40-43` defers speed; `PLAN.md:236` records that speed was not measured in the seed. No speed-report API was found in `src/`. The error-growth fit does not measure execution time. |
| JSON fixture schema | Left out | `PLAN.md:40` defers JSON fixtures and records TSV as the current format; `PLAN.md:221-225` explicitly defers the P00 JSON schema. `src/table.rs` implements the existing TSV reader. It does not implement JSON. |
| Python package of the harness | Left out | `PLAN.md:221-225` explicitly defers this package. `tools/verify/README.md` describes the existing standalone Python harness, its adapter interface and its commands. `python/pyproject.toml` packages `pyrmathverify`, the Python API bindings (PyO3 and ctypes), rather than this harness. A Python harness package is not a missing Rust numerical function. |

No new public function is built by X72, and no new fixture, report, package or
publication is produced. No licence exclusion is inferred for the deferred
items. The recorded scope and report rules suffice; no outside paper, library
source or unlicensed data table was needed.

## Existing public function

```rust
pub fn growth_fit<T: Float>(sizes: &[T], errors: &[T]) -> Result<(T, T), Error>
```

The path is `ricemath_verify::score::growth_fit`; it is not re-exported at the
crate root. `Float` supports `f32` and `f64`. The function fits
`log2(error) = p * log2(N) + c` and returns `(p, c)`. N is a positive size count;
errors must use one consistent positive error unit. The exponent p is
dimensionless; c is the base-2 logarithm of the numerical error coefficient in
the chosen units. Changing error units changes c.

There must be at least two finite positive sizes, an equal number of finite
positive errors, and sizes must not all be equal. Validation follows that order.
Invalid arguments return `Error::InvalidInput` naming `sizes` or `errors`.
Calculations use centered least squares in f64 with `libm::log2`, then round to
T. A nonfinite rounded result, including collapsed size logarithms, returns
`Error::NoValue`. These are the existing method and contract; X72 does not add
another fitting method.

```rust
use ricemath_verify::score::growth_fit;
assert_eq!(growth_fit(&[1.0_f64, 2.0, 4.0], &[2.0, 4.0, 8.0])?, (1.0, 1.0));
# Ok::<(), ricemath_verify::Error>(())
```

Citation: the specified least-squares method in `spec/score_growth.yaml`,
`read: direct`, locator `formula` and `range_note`. That spec's mathematical
source citation is `read: none`, locator `missing`; no published-paper citation
is claimed here. Scope citations are `PLAN.md`, `read: direct`, locators
“Scope of release 0.1”, “The report harness and the first report” and
“Later, not in 0.1”.

## Validation

Given the current head, when this document is read, then each of the five
requested items has a disposition and repository evidence in the table above.
This is a documentation check; it introduces no callable implementation.

Given the existing growth fit, when
`cargo test --offline --locked -j 2 --test growth` runs, then
`generated_rows_o_x_and_error_names` checks both types against the named
independent sources: 50-digit mpmath fits and numpy.polyfit. The generated
`tests/data/growth.tsv` header names `tools/oracle/gen_growth.py` and its rules.
`powers_doubling_and_permutations` checks exact powers, scaling errors and
permuting paired observations. No new function needs a new reference fixture.

Given the head, when `nice -n 10 tools/gate.sh` runs, then success is the final
line `GATE GREEN`. The gate includes the existing Rust tests, fixture checks
and harness self-test and report checks. An actual run result is reported
with the task handoff; this command description alone is not a passing result.
