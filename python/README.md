# ricemath-verify

Compute the ULP distance, absolute error, relative error and tolerance-tier pass counts of `f32` and `f64`
results, to score the accuracy of numerical code (testing, accuracy reports, floating-point comparison) in
Rust.

A pure Go port of every function is in `go/` (package `verify`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## What you can compute

- [Absolute and relative error of a computed value](docs/guide/absolute-and-relative-error-of-a-computed-value.md)
- [ULP distance of two floating-point numbers](docs/guide/ulp-distance-of-two-floats.md)
- [Check a result against a tolerance with tiers](docs/guide/check-result-against-tolerance-tiers.md)
- [Norm errors of vectors](docs/guide/norm-errors-of-vectors.md)
- [Error in fractions of an ULP of a high-precision oracle](docs/guide/error-in-ulps-of-an-oracle.md)
- [Read ricemath fixture TSV files](docs/guide/read-fixture-tsv-files.md)
- [Write a markdown accuracy report](docs/guide/write-markdown-accuracy-report.md)

## Status: release 0.1 is ready for the owner's decision

All modules of release 0.1 are written, the fixtures replay in the tests, and the gate is green. The owner
decides on the release and then publishes (`docs/release-checklist-0.1.md`). Nothing is on crates.io yet;
the crate has `publish = false` and version `0.1.0`.

## Install

```toml
[dependencies]
ricemath-verify = "0.0.0"
```

The crate is not on crates.io yet (`publish = false` in `Cargo.toml`). Use a path or git dependency until then.

## Compute the ULP distance and relative error of a result

All 24 public functions. The last two columns give the fixture rows and the largest error (`worst`) of
`docs/validation-report.json` for `f64` and `f32`. `exact` means the function is replayed against
`exact.tsv` and the largest error is 0; a number is the largest error of a `values.tsv` function in the unit
of the function. A function with no float type has one count, in the `f64` column.

| Function | Gives | Rule or method | f64 rows, worst | f32 rows, worst |
|---|---|---|---|---|
| `ulp_distance` | ULP distance of two values | steps on the ordered line, `+0` and `-0` one point | 864, exact | 864, exact |
| `ulp_size` | size of one ULP of a value | `2^(max(e, emin) - p + 1)` | 68, exact | 68, exact |
| `class` | class of a value | nine classes from the bit pattern | 68, exact | 68, exact |
| `class_match` | class match of expected and computed value | NaN needs NaN, zero and infinity need the same bits | 794, exact | 794, exact |
| `abs_error` | absolute error | one rounding of `abs(got - expected)` | 173, exact | 173, exact |
| `rel_error` | relative error | `abs(got - expected) / abs(expected)` with an overflow path | 133, 5.000e-1 | 133, 5.000e-1 |
| `check` | verdict of one tolerance on one case | `abs + rel * abs(expected)`, or a bound in ULP | 653, exact | 653, exact |
| `first_passing` | first tier of an ordered list that passes | tiers checked in order | 120, exact | 120, exact |
| `x_bin` | input bin of a value | linear or log10 axis, `floor(t * bins)`, clamped | 848, exact (no float type) | - |
| `error_bin` | error bin of a ULP distance | bit length of the distance | 98, exact (no float type) | - |
| `parse_table` | records of a fixture text | header lines, column line, tab-separated records | 20, exact (no float type) | - |
| `read_file` | a fixture file as a table (feature `std`) | reads the file into a `String` | 4, exact (no float type) | - |
| `parse_f64` | `f64` of a fixture field | grammar and rounding of core `str::parse` | 82, exact | - |
| `parse_f32` | `f32` of a fixture field | grammar and rounding of core `str::parse` | - | 82, exact |
| `parse_expect` | expected value or error token of a field | tokens `-`, `NoValue`, `InvalidInput:<name>`, `Format:<line>`, `Io` | 17, exact (no float type) | - |
| `list` | items of a separated list | `,` or `;` separator, `-` for the empty list | 11, exact (no float type) | - |
| `write_repr_f64` | Python `repr` text of an `f64` | shortest round-trip digits | 63, exact | - |
| `l2_norm` | l2 norm of a vector | scaled sum of squares, no overflow or underflow | 26, 8.657e-1 | 26, 8.153e-1 |
| `rel_l2_error` | relative l2 error of a vector | l2 norm of the difference over the l2 norm of the expected vector | 47, 4.755e14 | 47, 5.285e5 |
| `rel_max_error` | relative max error of a vector | largest element error over the largest expected element | 47, 0 | 47, 4.072e-1 |
| `max_abs_error` | largest absolute error and its first index | element-wise absolute error | 47, exact | 47, exact |
| `ulp_error` | error in fractions of an ULP of an oracle | `abs(got - oracle) / u`, `u` the ULP of the type at `abs(oracle)` | 51, 0 | 51, 0 |
| `write_summary` | one-line summary of a score | counts per tier, failures, largest errors | 8, exact | 8, exact |
| `write_markdown` | markdown report of a score | counts table and heat map of the histogram | 8, exact | 8, exact |

The large `worst` values of `rel_l2_error` and `rel_error` are the largest values measured over all rows of
the fixture file, including the rows of hard cases. The numbers state measured agreement with the fixtures;
they do not state how the function behaves on other inputs.

```rust
use ricemath_verify::histogram::{Axis, Histogram};
use ricemath_verify::report::write_markdown;
use ricemath_verify::score::Score;
use ricemath_verify::tolerance::Tolerance;

// Three tiers (an absolute and relative bound, 4 ULP, 16 ULP), 4 input bins on a linear axis, 8 error bins.
let tiers = [
    Tolerance::abs_rel(0.0_f64, 1e-15).unwrap(),
    Tolerance::ulps(4),
    Tolerance::ulps(16),
];
let histogram = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 }).unwrap();
let mut score = Score::new(tiers, histogram).unwrap();

// Test numbers 0, 1 and 2: the input is a test number's x value, the expected value is 0.1, and the
// computed value is 0, 3 and 100 steps above it.
for (index, steps) in [0_u64, 3, 100].into_iter().enumerate() {
    let expected = 0.1_f64;
    let got = f64::from_bits(expected.to_bits() + steps);
    score.add(index, index as f64 + 0.5, expected, got);
}

let mut text = String::new();
write_markdown(&mut text, "Example report", &score).unwrap();
println!("{text}");
```

Check one result:

```rust
use ricemath_verify::{rel_error, ulp_distance};

fn main() -> Result<(), ricemath_verify::Error> {
    let expected = 0.1_f64;
    let got = f64::from_bits(expected.to_bits() + 2);
    assert_eq!(ulp_distance(expected, got), Some(2));
    assert!(rel_error(expected, got)? < 4.0 * f64::EPSILON);
    Ok(())
}
```

## Function index

All items are at the crate root. `T` is `f32` or `f64`.

| Function | Returns | Main inputs | Note |
|---|---|---|---|
| `abs_error` | `Result<T, Error>`: `abs(got - expected)`, unit of the inputs | `expected: T`, `got: T` | Both inputs must be finite. |
| `rel_error` | `Result<T, Error>`: ratio, no unit | `expected: T`, `got: T` | Error for an expected value of 0. |
| `ulp_distance` | `Option<u64>`: number of ULP steps | `a: T`, `b: T` | `None` when an input is NaN. |
| `ulp_size` | `Result<T, Error>`: size of one ULP, unit of `x` | `x: T` | `x` must be finite. |
| `ulp_error` | `Result<f64, Error>`: ULP of the type of `got` | `oracle: f64`, `got: T` | Error in fractions of an ULP of the oracle value. |
| `class` | `Class` | `x: T` | Class of the value, signed zeros included. |
| `class_match` | `bool` | `expected: T`, `got: T` | The sign of an expected zero counts. |
| `check` | `Result<bool, Error>` | `tolerance: &Tolerance<T>`, `expected: T`, `got: T` | Tolerance is `abs + rel * abs(expected)` or a bound in ULP. |
| `first_passing` | `Result<Option<usize>, Error>`: index of the first tier that passes | `tiers: &[Tolerance<T>]`, `expected: T`, `got: T` | `None` when no tier passes. |
| `l2_norm` | `Result<T, Error>`: unit of the elements | `x: &[T]` | Euclidean norm of a vector. |
| `rel_l2_error` | `Result<T, Error>`: ratio, no unit | `expected: &[T]`, `got: &[T]` | Relative error in the L2 norm. |
| `rel_max_error` | `Result<T, Error>`: ratio, no unit | `expected: &[T]`, `got: &[T]` | Relative error in the maximum norm. |
| `max_abs_error` | `Result<(T, usize), Error>`: largest absolute error and its index | `expected: &[T]`, `got: &[T]` | Unit of the elements. |
| `x_bin` | `Result<XBin, Error>` | `axis: &Axis`, `bins: usize`, `x: f64` | Bin of an input value on a linear or log10 axis. |
| `error_bin` | `Result<usize, Error>` | `bins: usize`, `ulps: Option<u64>` | Bin of an error in ULP; `bins` is from 3 to 66. |
| `parse_f64` | `Result<f64, Error>` | `text: &str` | Parse a fixture field. |
| `parse_f32` | `Result<f32, Error>` | `text: &str` | Parse a fixture field. |
| `parse_expect` | `Result<Expect, Error>` | `text: &str` | Parse the expectation column of a fixture row. |
| `list` | `Result<List, Error>` | `text: &str`, `separator: char` | Separator is `,` or `;`. |
| `write_repr_f64` | `core::fmt::Result` | `w: &mut W`, `x: f64` | Write a float as text. |
| `parse_table` | `Result<Table, Error>` | `text: &str` | Parse a tab-separated fixture file. |
| `read_file` | `Result<String, Error>` | `path: &Path` | Only with the feature `std`. |
| `write_summary` | `core::fmt::Result` | `w: &mut W`, a `Score` | Write the summary of a score. |
| `write_markdown` | `core::fmt::Result` | `w: &mut W`, `title: &str`, `score: &Score` | Write a markdown table of a score. |

## Errors and input rules

Functions that can fail return `Error`. It has four variants:

- `InvalidInput { name, reason }`: an argument is NaN or infinite where a finite value is needed, is outside the
  domain, is a slice of the wrong length, or is text that does not follow the grammar.
- `NoValue { reason }`: the arguments are valid but the result is not finite (an overflow).
- `Format { line, reason }`: a fixture text does not follow the table format.
- `Io { reason }`: a file could not be read (feature `std` only).

```rust
use ricemath_verify::{Error, rel_error};

fn main() {
    let result = rel_error(0.0_f64, 1.0);
    assert!(matches!(result, Err(Error::InvalidInput { .. })));
}
```

The float functions are generic over `f32` and `f64`. The crate is `no_std` without the default feature `std`
and allocates nothing. Use `default-features = false` for `no_std`. The feature `std` adds `read_file`.

## Accuracy and validation

`docs/validation-report.json` holds 39 entries, one per function and float type, for 24 functions. Each entry
gives the function, the type, the number of fixture rows (`rows`), the rows that expect an error
(`error_rows`), the rows counted in `x_rows` and the worst measured value (`worst`). The fixtures are
made by `tools/oracle/gen_fixtures.py` from exact models, not from this crate. The gate compares the report
with the output of `examples/validation_report.rs`. The `worst` column is 0 for most entries. The entries
`rel_error`, `l2_norm`, `rel_l2_error` (both types) and `rel_max_error` (`f32`) show non-zero values; read
the report for the numbers.

## Citations

- IEEE 754 (2019): not read (`read: none`); the binary formats and rounding are as recalled.
- ricemath fixture files `special` and `graphinv`: read directly, for the table format of `src/table.rs`.
- The spec files in `spec/` record each citation with its locator and `read` value (`direct`, `via` or `none`);
  a missing locator is written `missing`.

## C library

The directory `capi/` holds a C99 library with 65 functions: the scoring functions in `f64` and `f32` form,
and three helpers for codes and the version. It is not published. See [docs/c-api.md](docs/c-api.md) for the
build, the link line, the codes and an example that the gate runs.

## JavaScript and WebAssembly

The directory `wasm/` holds a WebAssembly module and a JavaScript wrapper for Node and browsers; neither
is published, and the JavaScript package is private. See [docs/wasm.md](docs/wasm.md) for the build,
calling rules and an example whose output the gate compares with the document.

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- MATLAB and Octave functions: [docs/matlab.md](docs/matlab.md)
## Python

The package `python/pyrmathverify/` uses ctypes over the C library; its PyPI package name is `pyrmathverify`.
See [docs/python.md](docs/python.md) for setup, the API and an example checked by the gate.

The directory `perl/` holds a Perl module over the C library through FFI::Platypus; it is not on CPAN. See [docs/perl.md](docs/perl.md).

Licence: MIT OR Apache-2.0.
