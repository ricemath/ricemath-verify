# ricemath-verify

`ricemath-verify` calculates how far a computed `f32` or `f64` value is from the expected value.
It gives ULP distance, absolute error, relative error and tolerance-tier pass counts.
It is for Rust programmers who test numerical code or write accuracy reports.
The ULP distance comes from the bit patterns of the two values.

- The crate is `no_std` without the default feature `std`.
- It allocates no memory. The one exception is `read_file` (feature `std`).
- It has no unsafe code.
- It works with `f32` and `f64`.
- It gives the same bits on every platform. Float math that is not plain IEEE arithmetic uses `libm`.

## Install

```sh
cargo add ricemath-verify
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-verify = "0.1"
```

For `no_std`, set `default-features = false`.

For JavaScript, use the WebAssembly package from npm (see [docs/wasm.md](https://github.com/ricemath/ricemath-verify/blob/HEAD/docs/wasm.md)):

```sh
npm install @ricemath/verify
```

## Example

```rust
use ricemath_verify::{Error, rel_error, ulp_distance};

fn main() -> Result<(), Error> {
    let expected = 0.1_f64;
    let got = f64::from_bits(expected.to_bits() + 2);
    assert_eq!(ulp_distance(expected, got), Some(2));
    assert!(rel_error(expected, got)? < 4.0 * f64::EPSILON);
    // The relative error has no meaning for an expected value of 0.
    let result = rel_error(0.0_f64, 1.0);
    assert!(matches!(result, Err(Error::InvalidInput { .. })));
    Ok(())
}
```

## What you can calculate

- [Absolute and relative error of a computed value](docs/guide/absolute-and-relative-error-of-a-computed-value.md)
- [ULP distance of two floating-point numbers](docs/guide/ulp-distance-of-two-floats.md)
- [Check a result against a tolerance with tiers](docs/guide/check-result-against-tolerance-tiers.md)
- [Norm errors of vectors](docs/guide/norm-errors-of-vectors.md)
- [Error in fractions of an ULP of a high-precision oracle](docs/guide/error-in-ulps-of-an-oracle.md)
- [Read ricemath fixture TSV files](docs/guide/read-fixture-tsv-files.md)
- [Write a markdown accuracy report](docs/guide/write-markdown-accuracy-report.md)

## Functions

All items are at the crate root. `T` is `f32` or `f64`.
The API documentation of the crate lists all public items.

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

## Errors and number types

A function that can fail returns `Error`. `Error` has four variants:

- `InvalidInput { name, reason }`: an argument is not valid.
  It is NaN or infinite where the function needs a finite value, or it is outside the domain.
  It can also be a slice of the wrong length, or text that does not follow the grammar.
- `NoValue { reason }`: the arguments are valid, but the result is not finite (an overflow).
- `Format { line, reason }`: a fixture text does not follow the table format.
- `Io { reason }`: the crate cannot read a file (feature `std` only).

The float functions are generic over `f32` and `f64`. The feature `std` adds `read_file`.

## Accuracy and validation

The table below gives 24 public functions.
The last two columns give the fixture rows and the largest error (`worst`) for `f64` and `f32`.
The numbers come from `docs/validation-report.json`.
`exact` means that the test replays the function against `exact.tsv`, and the largest error is 0.
A number is the largest error of a `values.tsv` function, in the unit of the function.
A function with no float type has one count, in the `f64` column.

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

The large `worst` values of `rel_l2_error` and `rel_error` are the largest values over all fixture rows.
These rows include the hard cases.
The numbers give the measured agreement with the fixtures.
They do not tell you how a function behaves on other inputs.

`docs/validation-report.json` has 39 entries for 24 functions, one for each function and float type.
Each entry gives the function, the type and the number of fixture rows (`rows`).
It also gives the rows that expect an error (`error_rows`), `x_rows` and the worst measured value (`worst`).
`tools/oracle/gen_fixtures.py` makes the fixtures from exact models, not from this crate.
A repository check compares the report with the output of `examples/validation_report.rs`.
The `worst` value is 0 for most entries.
These entries are not zero: `rel_error`, `l2_norm`, `rel_l2_error` (both types) and `rel_max_error` (`f32`).
Read the report for the numbers.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathverify`).
Status: partial.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C (65 functions: `f64` and `f32` forms and three helpers).
Status: partial.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a complete port for WebAssembly and JavaScript (Node and browsers).
Status: complete, not yet published.
See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `verify`, standard library only, `float32` and `float64`).
Status: complete, not yet published.
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (through `FFI::Platypus`).
Status: partial.
See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a complete port for Excel (Office add-in, `f64` calculations).
Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in, 64-bit Windows).
Status: partial.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave.
Status: partial.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

- IEEE 754 (2019): not read (`read: none`). The binary formats and rounding are as recalled.
- ricemath fixture files `special` and `graphinv`: read directly, for the table format of `src/table.rs`.
- The spec files in `spec/` record each citation with its locator and `read` value (`direct`, `via` or `none`).
  A missing locator has the text `missing`.

Licence: MIT OR Apache-2.0.
