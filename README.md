# ricemath-verify

Compute the ULP distance, absolute error, relative error and tolerance-tier pass counts of `f32` and `f64`
results, to score the accuracy of numerical code (testing, accuracy reports, floating-point comparison) in
Rust.

## What you can compute

- [Absolute and relative error of a computed value](docs/guide/absolute-and-relative-error-of-a-computed-value.md)
- [ULP distance of two floating-point numbers](docs/guide/ulp-distance-of-two-floats.md)
- [Check a result against a tolerance with tiers](docs/guide/check-result-against-tolerance-tiers.md)
- [Norm errors of vectors](docs/guide/norm-errors-of-vectors.md)
- [Error in fractions of an ULP of a high-precision oracle](docs/guide/error-in-ulps-of-an-oracle.md)
- [Read ricemath fixture TSV files](docs/guide/read-fixture-tsv-files.md)
- [Write a markdown accuracy report](docs/guide/write-markdown-accuracy-report.md)

## Install

```toml
[dependencies]
ricemath-verify = "0.0.0"
```

The crate is not on crates.io yet (`publish = false` in `Cargo.toml`). Use a path or git dependency until then.

## Compute the ULP distance and relative error of a result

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

Licence: MIT OR Apache-2.0.
