# ricemath-verify

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

`ricemath-verify` is a small library that helps you check a number that a program gives you. A program that does maths on a computer often gives an answer that is a little wrong. The error is small, because a computer keeps only a limited number of digits. This library tells you how big the error is, and if the error is small enough for your purpose. Test writers use it to check maths code, for example a library that computes square roots or Fourier transforms. Here is an example. You write a function that must give 2.0, and it gives 2.0000000000000004. The library tells you that the two numbers are 2 steps apart, and that the answer passes a limit of 4 steps.

`ricemath-verify` is a Rust crate. It calculates how far a computed `f32` or `f64` value is from the expected value.
It gives ULP distance, absolute error, relative error and tolerance-tier pass counts.
It is for Rust programmers who test numerical code or write accuracy reports.

- The crate is `no_std` without the default feature `std`.
- It allocates no memory. The one exception is `read_file` (feature `std`).
- It has no unsafe code.
- It works with `f32` and `f64`.
- It gives the same bits on every platform for numbers, zeros and infinities, and whether a result is NaN is the same on every platform. The sign and payload bits of a NaN can differ between platforms; they are not part of this claim. Float math that is not plain IEEE arithmetic uses `libm`.

## Install

```sh
cargo add ricemath-verify
```

Or add this line below `[dependencies]` in `Cargo.toml`:

```toml
ricemath-verify = "0.1"
```

- Versions: the crate needs Rust 1.85 or newer (edition 2024). The newest release is 0.1.2.
- Platforms: the crate works on each platform that Rust supports. The results are the same on all of them, except that the sign and payload bits of a NaN can differ.
- For `no_std`, set `default-features = false`.

Import line:

```rust
use ricemath_verify::{abs_error, rel_error, ulp_distance};
```

All items are at the crate root.

### Packages for other languages

The Languages line at the top links to the page of each language.
These are the release facts of 2026-12-13:

- Python: package `pyrmathverify` on PyPI, release 0.1.1 (2026-12-10). Run `pip install pyrmathverify`.
- JavaScript and TypeScript: package `@ricemath/verify` on npm, release 0.1.1 (2026-12-11). Run `npm install @ricemath/verify`. See [docs/wasm.md](https://github.com/ricemath/ricemath-verify/blob/main/docs/wasm.md).
- Go: run `go get ricemath.com/verify@v0.1.2`. The module is on proxy.golang.org. You can also build it from a checkout, as [docs/go.md](https://github.com/ricemath/ricemath-verify/blob/main/docs/go.md) shows: run `go build ./...` in the `go/` folder.
- C, MATLAB and Octave, Excel: they are in this repository and in no package registry. Build them from a checkout. See [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md), [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md), [Excel add-in](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) and [Excel XLL add-in](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel-xll.md).
- Perl: run `cpanm Math::RiceMath::Verify`. It is on CPAN. Build the C library first or set `RICEMATH_VERIFY_LIB`. See [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md).

## Quick start

This program gets a result. It measures the distance of two numbers in ULPs (the steps between two floats) and the relative error.

```rust
use ricemath_verify::{Error, rel_error, ulp_distance};

fn main() -> Result<(), Error> {
    let expected = 0.1_f64;
    let got = f64::from_bits(expected.to_bits() + 2);
    println!("ULP distance: {:?}", ulp_distance(expected, got));
    println!(
        "relative error below 4 epsilon: {}",
        rel_error(expected, got)? < 4.0 * f64::EPSILON
    );
    Ok(())
}
```

```text
ULP distance: Some(2)
relative error below 4 epsilon: true
```

This program shows an error. The relative error has no meaning when the expected value is 0, so the function gives `Error::InvalidInput`.

```rust
use ricemath_verify::{Error, rel_error};

fn main() {
    // The relative error has no meaning for an expected value of 0.
    match rel_error(0.0_f64, 1.0) {
        Err(Error::InvalidInput { name, .. }) => {
            println!("bad input: {name}")
        }
        other => println!("{other:?}"),
    }
}
```

```text
bad input: expected
```

## How-to guides

These pages show common tasks, step by step:

- [Absolute and relative error of a computed value](https://github.com/ricemath/ricemath-verify/blob/main/docs/guide/absolute-and-relative-error-of-a-computed-value.md)
- [Check result against tolerance tiers](https://github.com/ricemath/ricemath-verify/blob/main/docs/guide/check-result-against-tolerance-tiers.md)
- [Error in ulps of an oracle](https://github.com/ricemath/ricemath-verify/blob/main/docs/guide/error-in-ulps-of-an-oracle.md)
- [Norm errors of vectors](https://github.com/ricemath/ricemath-verify/blob/main/docs/guide/norm-errors-of-vectors.md)
- [Read tsv data files](https://github.com/ricemath/ricemath-verify/blob/main/docs/guide/read-tsv-data-files.md)
- [Ulp distance of two floats](https://github.com/ricemath/ricemath-verify/blob/main/docs/guide/ulp-distance-of-two-floats.md)
- [Write a markdown accuracy report](https://github.com/ricemath/ricemath-verify/blob/main/docs/guide/write-markdown-accuracy-report.md)
- [Worked examples](docs/pages/examples.md)

The [guide index](https://github.com/ricemath/ricemath-verify/blob/main/docs/guide/index.md) helps you choose a function.

## Functions

The [bibliography](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/bibliography.md) names the source of each function.

`T` is `f32` or `f64`. Each section below covers both types.
The API documentation of the crate lists all public items.

| Function | What it gives |
|---|---|
| [`ulp_distance`](#ulp_distance) | Tells you how many steps lie between two floats. |
| [`ulp_size`](#ulp_size) | Tells you the size of one step at a number. |
| [`ulp_error`](#ulp_error) | Tells you the error of a result in steps, with a fraction. |
| [`class`](#class) | Tells you what kind of number a float is. |
| [`class_match`](#class_match) | Tells you if the got value is the right kind of number. |
| [`abs_error`](#abs_error) | Tells you how far the got value is from the expected value. |
| [`rel_error`](#rel_error) | Tells you the error as a share of the expected value. |
| [`check`](#check) | Tells you if a result is close enough to the expected value. |
| [`first_passing`](#first_passing) | Tells you the first tolerance in a list that accepts a result. |
| [`l2_norm`](#l2_norm) | Tells you the length of a list of numbers. |
| [`rel_l2_error`](#rel_l2_error) | Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. |
| [`rel_max_error`](#rel_max_error) | Tells you the worst single error in a list, as a share of the largest right answer. |
| [`max_abs_error`](#max_abs_error) | Tells you the largest plain error in a list and where it is. |
| [`x_bin`](#x_bin) | Tells you in which group an input value falls. |
| [`error_bin`](#error_bin) | Tells you in which group an error size falls. |
| [`parse_table`](#parse_table) | Reads a table of test data from text. |
| [`read_file`](#read_file) | Reads a file into text. |
| [`parse_f64`](#parse_f64) | Reads a decimal number from text and gives a 64-bit float. |
| [`parse_f32`](#parse_f32) | Reads a decimal number from text and gives a 32-bit float. |
| [`parse_expect`](#parse_expect) | Reads the word that tells which error a test case must give. |
| [`list`](#list) | Splits a text that holds a list into its items. |
| [`write_repr_f64`](#write_repr_f64) | Writes a float as the shortest text that gives the same float back. |
| [`write_summary`](#write_summary) | Writes the score as one short line of text. |
| [`write_markdown`](#write_markdown) | Writes the score as a table for a person to read. |

### `ulp_distance`

- **In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

- **Call:**

```rust
pub fn ulp_distance<T: Float>(a: T, b: T) -> Option<u64>
```

- **Inputs:**

  - `a`: type `T`; unit none; meaning: first float; limits: any value.
  - `b`: type `T`; unit none; meaning: second float; limits: any value.

- **Result:** the number of floats between `a` and `b`, as a whole number from 0 up. No result (`None`) when a value is NaN, or when exactly one value is infinite, or when the two infinities have opposite signs. The values +0 and -0 count as the same number.

- **Errors:** it never fails. It gives no result in the cases above.

- **Example:**

```rust
use ricemath_verify::ulp_distance;

fn main() {
    let a = 0.1_f64;
    let b = f64::from_bits(a.to_bits() + 2);
    println!("{:?}", ulp_distance(a, b));
    println!("{:?}", ulp_distance(1.0_f32, f32::NAN));
}
```

```text
Some(2)
None
```

- **Method:** it puts the floats in one order by their bit patterns, and it subtracts the two positions.

### `ulp_size`

- **In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

- **Call:**

```rust
pub fn ulp_size<T: Float>(x: T) -> Result<T, Error>
```

- **Inputs:**

  - `x`: type `T`; unit any; meaning: the value where the step is measured; limits: finite.

- **Result:** the distance from `|x|` to the next larger float, in the type of `x`. At 0 it is the smallest positive float.

- **Errors:** `x` is NaN or infinite (`InvalidInput`, name `x`).

- **Example:**

```rust
use ricemath_verify::ulp_size;

fn main() {
    println!("{:?}", ulp_size(1.0_f64));
    println!("{:?}", ulp_size(f64::INFINITY));
}
```

```text
Ok(2.220446049250313e-16)
Err(InvalidInput { name: "x", reason: "must be finite" })
```

- **Method:** it reads the exponent of `x` from its bit pattern and builds the power of two that is the step.

### `ulp_error`

- **In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

- **Call:**

```rust
pub fn ulp_error<T: Float>(oracle: f64, got: T) -> Result<f64, Error>
```

- **Inputs:**

  - `oracle`: type `f64`; unit same as `got`; meaning: the exact answer; limits: finite; not larger than the largest finite value of `T`.
  - `got`: type `T`; unit any, same as `oracle`; meaning: the result to check; limits: finite.

- **Result:** `|got - oracle|` divided by the size of one step of the type at `|oracle|`, as `f64`.

- **Errors:** `oracle` is NaN, infinite or too large for the type (`InvalidInput`, name `oracle`). `got` is NaN or infinite (`InvalidInput`, name `got`). The result is too large for `f64` (`NoValue`).

- **Example:**

```rust
use ricemath_verify::ulp_error;

fn main() {
    let oracle = 1.0 + f64::from(f32::EPSILON) / 4.0;
    println!("{:?}", ulp_error(oracle, 1.0_f32));
}
```

```text
Ok(0.25)
```

- **Method:** it divides the difference by the exact power of two that is the step at the oracle.

### `class`

- **In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

- **Call:**

```rust
pub fn class<T: Float>(x: T) -> Class
```

- **Inputs:**

  - `x`: type `T`; unit none; meaning: the value to sort; limits: any value.

- **Result:** one of `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`.

- **Errors:** it never fails.

- **Example:**

```rust
use ricemath_verify::class;

fn main() {
    println!("{:?}", class(-0.0_f64));
    println!("{:?}", class(f32::NAN));
    println!("{:?}", class(1.0e-310_f64));
}
```

```text
NegZero
Nan
PosSubnormal
```

- **Method:** it reads the sign, exponent and fraction bits of `x`.

`Class` is an enum with nine variants:
`Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal` and `PosInfinite`.
A subnormal number is a very small number, closer to 0 than the smallest normal float.

### `class_match`

- **In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

- **Call:**

```rust
pub fn class_match<T: Float>(expected: T, got: T) -> bool
```

- **Inputs:**

  - `expected`: type `T`; unit none; meaning: the right value; limits: any value.
  - `got`: type `T`; unit same as `expected`; meaning: the value to check; limits: any value.

- **Result:** `true` or `false`. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.

- **Errors:** it never fails.

- **Example:**

```rust
use ricemath_verify::class_match;

fn main() {
    println!("{}", class_match(f64::NAN, f64::NAN));
    println!("{}", class_match(0.0_f64, -0.0));
    println!("{}", class_match(1.0_f64, 2.0));
}
```

```text
true
false
true
```

- **Method:** it compares the classes of the two values.

### `abs_error`

- **In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

- **Call:**

```rust
pub fn abs_error<T: Float>(expected: T, got: T) -> Result<T, Error>
```

- **Inputs:**

  - `expected`: type `T`; unit any (for example metres); meaning: the right value; limits: finite.
  - `got`: type `T`; unit same as `expected`; meaning: the value to check; limits: finite.

- **Result:** `|got - expected|`, in the same type, rounded once.

- **Errors:** `expected` or `got` is NaN or infinite (`InvalidInput`, name `expected` or `got`). The error is larger than the largest finite float (`NoValue`).

- **Example:**

```rust
use ricemath_verify::abs_error;

fn main() {
    println!("{:?}", abs_error(4.0_f64, 5.0));
    println!("{:?}", abs_error(f32::MAX, -f32::MAX));
}
```

```text
Ok(1.0)
Err(NoValue { reason: "the result is not a finite value of the type" })
```

- **Method:** one subtraction, then the absolute value.

### `rel_error`

- **In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

- **Call:**

```rust
pub fn rel_error<T: Float>(expected: T, got: T) -> Result<T, Error>
```

- **Inputs:**

  - `expected`: type `T`; unit any (for example metres); meaning: the right value; limits: finite; not 0.
  - `got`: type `T`; unit same as `expected`; meaning: the value to check; limits: finite.

- **Result:** `|got - expected| / |expected|`, in the same type.

- **Errors:** a value is NaN or infinite (`InvalidInput`, name `expected` or `got`). `expected` is 0 (`InvalidInput`, name `expected`). The result is too large (`NoValue`).

- **Example:**

```rust
use ricemath_verify::rel_error;

fn main() {
    println!("{:?}", rel_error(4.0_f64, 5.0));
    println!("{:?}", rel_error(0.0_f64, 1.0));
}
```

```text
Ok(0.25)
Err(InvalidInput { name: "expected", reason: "must not be 0 for a relative error; use abs_error" })
```

- **Method:** one subtraction and one division. It halves the values first when the difference would overflow.

### `check`

- **In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

- **Call:**

```rust
pub fn check<T: Float>(
    tolerance: &Tolerance<T>,
    expected: T,
    got: T,
) -> Result<bool, Error>
```

- **Inputs:**

  - `tolerance`: type `&Tolerance<T>`; unit none; meaning: the limit that a result must meet; limits: `abs` and `rel` finite and 0 or more.
  - `expected`: type `T`; unit any; meaning: the right value; limits: any value; not 0 when the tolerance has only a relative limit.
  - `got`: type `T`; unit same as `expected`; meaning: the value to check; limits: any value.

- **Result:** `true` when the case passes, else `false`. When a value is NaN or infinite, the answer is the result of `class_match`.

- **Errors:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`InvalidInput`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`InvalidInput`, name `expected`).

- **Example:**

```rust
use ricemath_verify::{Tolerance, check};

fn main() -> Result<(), ricemath_verify::Error> {
    let bound = Tolerance::abs_rel(0.25_f64, 0.0)?;
    println!("{:?}", check(&bound, 1.0, 1.25));
    println!("{:?}", check(&Tolerance::ulps(2), 1.0_f64, 1.5));
    Ok(())
}
```

```text
Ok(true)
Ok(false)
```

- **Method:** it compares the ULP distance with `n`, or the error with `abs + rel * |expected|`.

`Tolerance<T>` is an enum with two variants:

- `Tolerance::AbsRel { abs, rel }`: the case passes when `|got - expected| <= abs + rel * |expected|`.
  Make it with `Tolerance::abs_rel(abs, rel)`. The call gives `InvalidInput` (name `abs` or `rel`) when a limit is NaN, infinite or below 0.
- `Tolerance::Ulps(n)`: the case passes when the ULP distance is `n` or less. `n` is a `u64`.
  Make it with `Tolerance::ulps(n)`. This call never fails.

### `first_passing`

- **In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

- **Call:**

```rust
pub fn first_passing<T: Float>(
    tiers: &[Tolerance<T>],
    expected: T,
    got: T,
) -> Result<Option<usize>, Error>
```

- **Inputs:**

  - `tiers`: type `&[Tolerance<T>]`; unit none; meaning: tolerances from strict to loose; limits: not empty.
  - `expected`: type `T`; unit any; meaning: the right value; limits: any value.
  - `got`: type `T`; unit same as `expected`; meaning: the value to check; limits: any value.

- **Result:** the position of the first tier that passes (the first tier is 0), or `None` when no tier passes.

- **Errors:** the list is empty (`InvalidInput`, name `tiers`). A tier fails in `check`. The first such error is returned at once.

- **Example:**

```rust
use ricemath_verify::{Tolerance, first_passing};

fn main() -> Result<(), ricemath_verify::Error> {
    let tiers = [Tolerance::ulps(0), Tolerance::ulps(2)];
    let got = f64::from_bits(1.0_f64.to_bits() + 2);
    println!("{:?}", first_passing(&tiers, 1.0, got));
    println!("{:?}", first_passing(&tiers, 1.0, 2.0));
    Ok(())
}
```

```text
Ok(Some(1))
Ok(None)
```

- **Method:** it calls `check` for each tier in order and stops at the first pass.

### `l2_norm`

- **In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

- **Call:**

```rust
pub fn l2_norm<T: Float>(x: &[T]) -> Result<T, Error>
```

- **Inputs:**

  - `x`: type `&[T]`; unit any (for example metres); meaning: the list of values; limits: not empty; each value finite.

- **Result:** the square root of the sum of the squares of the values, in the type of the list.

- **Errors:** the list is empty, or a value is NaN or infinite (`InvalidInput`, name `x`). The norm is too large for the type (`NoValue`).

- **Example:**

```rust
use ricemath_verify::l2_norm;

fn main() {
    println!("{:?}", l2_norm(&[3.0_f64, -4.0]));
    println!("{:?}", l2_norm(&[f32::MAX, f32::MAX]));
}
```

```text
Ok(5.0)
Err(NoValue { reason: "the result is not a finite value of the type" })
```

- **Method:** it divides each value by the largest one before it squares, so the squares do not overflow.

### `rel_l2_error`

- **In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

- **Call:**

```rust
pub fn rel_l2_error<T: Float>(
    expected: &[T],
    got: &[T],
) -> Result<T, Error>
```

- **Inputs:**

  - `expected`: type `&[T]`; unit any; meaning: the right values; limits: not empty; finite; not all 0.
  - `got`: type `&[T]`; unit same as `expected`; meaning: the values to check; limits: same length as `expected`; finite.

- **Result:** the l2 norm of `got - expected` divided by the l2 norm of `expected`.

- **Errors:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A norm or the quotient is too large (`NoValue`).

- **Example:**

```rust
use ricemath_verify::rel_l2_error;

fn main() {
    println!("{:?}", rel_l2_error(&[3.0_f64, -4.0], &[3.0, -3.0]));
    println!("{:?}", rel_l2_error(&[0.0_f64], &[1.0]));
}
```

```text
Ok(0.2)
Err(InvalidInput { name: "expected", reason: "must not be all 0 for a relative error" })
```

- **Method:** it subtracts value by value, then divides one l2 norm by the other.

### `rel_max_error`

- **In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

- **Call:**

```rust
pub fn rel_max_error<T: Float>(
    expected: &[T],
    got: &[T],
) -> Result<T, Error>
```

- **Inputs:**

  - `expected`: type `&[T]`; unit any; meaning: the right values; limits: not empty; finite; not all 0.
  - `got`: type `&[T]`; unit same as `expected`; meaning: the values to check; limits: same length as `expected`; finite.

- **Result:** the largest `|got_i - expected_i|` divided by the largest `|expected_i|`.

- **Errors:** the same input rules fail as for `rel_l2_error` (`InvalidInput`). A difference or the quotient is too large (`NoValue`).

- **Example:**

```rust
use ricemath_verify::rel_max_error;

fn main() {
    println!("{:?}", rel_max_error(&[3.0_f64, -4.0], &[3.0, -3.0]));
    println!("{:?}", rel_max_error(&[1.0_f64, 2.0], &[1.0]));
}
```

```text
Ok(0.25)
Err(InvalidInput { name: "got", reason: "must have the length of expected" })
```

- **Method:** it takes the largest difference and the largest expected value, and divides.

### `max_abs_error`

- **In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

- **Call:**

```rust
pub fn max_abs_error<T: Float>(
    expected: &[T],
    got: &[T],
) -> Result<(T, usize), Error>
```

- **Inputs:**

  - `expected`: type `&[T]`; unit any; meaning: the right values; limits: not empty; finite; may be all 0.
  - `got`: type `&[T]`; unit same as `expected`; meaning: the values to check; limits: same length as `expected`; finite.

- **Result:** a pair: the largest `|got_i - expected_i|` and the first position (from 0) where it occurs.

- **Errors:** `expected` is empty or not finite, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A difference is too large (`NoValue`).

- **Example:**

```rust
use ricemath_verify::max_abs_error;

fn main() {
    println!("{:?}", max_abs_error(&[3.0_f64, -4.0], &[3.0, -3.0]));
    println!("{:?}", max_abs_error::<f64>(&[], &[]));
}
```

```text
Ok((1.0, 1))
Err(InvalidInput { name: "expected", reason: "must not be empty" })
```

- **Method:** it goes through the lists once and keeps the largest difference.

### `x_bin`

- **In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

- **Call:**

```rust
pub fn x_bin(axis: &Axis, bins: usize, x: f64) -> Result<XBin, Error>
```

- **Inputs:**

  - `axis`: type `&Axis`; unit same as `x`; meaning: the scale of the input values; limits: `lo` and `hi` finite; `hi` larger than `lo`; `lo` larger than 0 for `Log10`.
  - `bins`: type `usize`; unit none; meaning: the number of groups; limits: 1 to 65536.
  - `x`: type `f64`; unit same as the axis; meaning: the input value; limits: any value.

- **Result:** `Bin(i)` with `i` from 0 to `bins - 1`, or `Under` (below `lo`), `Over` (above `hi`) or `Nan`. The value `hi` goes in the last bin.

- **Errors:** `lo`, `hi` or `bins` is outside its range (`InvalidInput`, name `lo`, `hi` or `bins`).

- **Example:**

```rust
use ricemath_verify::{Axis, x_bin};

fn main() {
    let axis = Axis::Linear { lo: 0.0, hi: 10.0 };
    println!("{:?}", x_bin(&axis, 5, 7.5));
    println!("{:?}", x_bin(&axis, 5, 10.0));
    println!("{:?}", x_bin(&axis, 5, -1.0));
    println!("{:?}", x_bin(&axis, 0, 1.0));
}
```

```text
Ok(Bin(3))
Ok(Bin(4))
Ok(Under)
Err(InvalidInput { name: "bins", reason: "must be from 1 to 65536" })
```

- **Method:** it scales `x` to a position from 0 to 1 on the axis and multiplies by `bins`.

`Axis` is an enum. `Axis::Linear { lo: f64, hi: f64 }` has equal steps between `lo` and `hi`.
`Axis::Log10 { lo: f64, hi: f64 }` has equal steps of the power of 10.
`XBin` is an enum. `XBin::Bin(usize)` is the number of the group, `XBin::Under` is a value below `lo`, `XBin::Over` is a value above `hi` and `XBin::Nan` is a NaN.

### `error_bin`

- **In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

- **Call:**

```rust
pub fn error_bin(bins: usize, ulps: Option<u64>) -> Result<usize, Error>
```

- **Inputs:**

  - `bins`: type `usize`; unit none; meaning: the number of groups; limits: 3 to 66.
  - `ulps`: type `Option<u64>`; unit ULP steps; meaning: the ULP distance, or `None` when there is none; limits: any value.

- **Result:** the group number from 0 to `bins - 1`. A distance of 0 goes in group 0. A distance of 1 goes in group 1, a distance of 2 or 3 in group 2, and so on. Large distances go in group `bins - 2`. `None` goes in group `bins - 1`.

- **Errors:** `bins` is below 3 or above 66 (`InvalidInput`, name `bins`).

- **Example:**

```rust
use ricemath_verify::error_bin;

fn main() {
    println!("{:?}", error_bin(10, Some(0)));
    println!("{:?}", error_bin(10, Some(5)));
    println!("{:?}", error_bin(10, None));
    println!("{:?}", error_bin(2, Some(1)));
}
```

```text
Ok(0)
Ok(3)
Ok(9)
Err(InvalidInput { name: "bins", reason: "must be from 3 to 66" })
```

- **Method:** the group is the number of bits of the distance, with an upper limit.

`Histogram<X, Y>` counts test cases in a grid of `X` input bins and `Y` error bins.
Make it with `Histogram::new(axis)`, count a case with `add(x, ulps)` and read a count with `cell(i, j)`.
The methods `axis`, `under`, `over` and `nan` give the axis and the counts outside the axis.
`Histogram::new` gives `InvalidInput` when the axis or `X` or `Y` is outside its range.

### `parse_table`

- **In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

- **Call:**

```rust
pub fn parse_table(text: &str) -> Result<Table<'_>, Error>
```

- **Inputs:**

  - `text`: type `&str`; unit none; meaning: the text of the table, with tab characters between the fields; limits: one column line; no empty or repeated column name; each record has as many fields as the column line.

- **Result:** a `Table` that points into `text`. It gives the header lines, the columns and the records.

- **Errors:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`Format`, with the line number).

- **Example:**

```rust
use ricemath_verify::parse_table;

fn main() -> Result<(), ricemath_verify::Error> {
    let table = parse_table(
        "# test data\nname\tvalue\ncase_a\t0.5\ncase_b\t2\n",
    )?;
    println!(
        "{} {} {:?}",
        table.column_count(),
        table.record_count(),
        table.column("value")
    );
    for record in table.records() {
        println!("{} {:?}", record.line(), record.get(&table, "value"));
    }
    println!("{:?}", parse_table("a\ta\n"));
    Ok(())
}
```

```text
2 2 Some(1)
3 Some("0.5")
4 Some("2")
Err(Format { line: 1, reason: "empty or repeated column name" })
```

- **Method:** it reads the text line by line and checks each line.

`Table` points into `text`. Its methods are:
`header_lines()`, `header()`, `column_count()`, `column(name)`, `column_name(index)`, `record_count()` and `records()`.
`records()` gives `Record` values. A `Record` has `line()` (the line number, from 1), `field(index)` and `get(&table, name)`.
A column that does not exist gives `None`. The `#` header lines keep their `#` mark.

### `read_file`

- **In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

- **Call:**

```rust
pub fn read_file(path: &std::path::Path) -> Result<String, Error>
```

- **Inputs:**

  - `path`: type `&Path`; unit none; meaning: the path of a UTF-8 text file; limits: the file must exist and be readable.

- **Result:** the text of the file.

- **Errors:** the file cannot be read or is not UTF-8 text (`Io`).

- **Example:**

```rust
use ricemath_verify::{Error, parse_table, read_file};

fn main() -> Result<(), Error> {
    let path = std::env::temp_dir().join("ricemath_verify_readme.tsv");
    std::fs::write(&path, "name\tvalue\ncase_a\t1\n").map_err(
        |_| Error::Io {
            reason: "cannot write the example file",
        },
    )?;
    let text = read_file(&path)?;
    println!("{}", parse_table(&text)?.record_count());
    println!(
        "{:?}",
        read_file(&path.with_extension("missing")).is_err()
    );
    Ok(())
}
```

```text
1
true
```

- **Method:** it calls the file reader of the Rust standard library.

This function exists with the feature `std` (on by default).

### `parse_f64`

- **In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

- **Call:**

```rust
pub fn parse_f64(text: &str) -> Result<f64, Error>
```

- **Inputs:**

  - `text`: type `&str`; unit none; meaning: a decimal number such as `1.5`, `-2e10`, `inf` or `nan`; limits: upper and lower case allowed.

- **Result:** the nearest `f64` to the number. A number that is too large gives infinity.

- **Errors:** the text is not a number (`InvalidInput`, name `text`).

- **Example:**

```rust
use ricemath_verify::parse_f64;

fn main() {
    println!("{:?}", parse_f64("-2e10"));
    println!("{:?}", parse_f64("one"));
}
```

```text
Ok(-20000000000.0)
Err(InvalidInput { name: "text", reason: "invalid f64 text" })
```

- **Method:** it uses the number reader of the Rust standard library.

### `parse_f32`

- **In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

- **Call:**

```rust
pub fn parse_f32(text: &str) -> Result<f32, Error>
```

- **Inputs:**

  - `text`: type `&str`; unit none; meaning: a decimal number in the same forms as for `parse_f64`; limits: upper and lower case allowed.

- **Result:** the nearest `f32` to the number. A number that is too large gives infinity.

- **Errors:** the text is not a number (`InvalidInput`, name `text`).

- **Example:**

```rust
use ricemath_verify::parse_f32;

fn main() {
    println!("{:?}", parse_f32("0.1"));
    println!("{:?}", parse_f32("1e50"));
}
```

```text
Ok(0.1)
Ok(inf)
```

- **Method:** it uses the number reader of the Rust standard library.

### `parse_expect`

- **In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

- **Call:**

```rust
pub fn parse_expect(text: &str) -> Result<Expect<'_>, Error>
```

- **Inputs:**

  - `text`: type `&str`; unit none; meaning: an expectation word; limits: `-`, `NoValue`, `Io`, `InvalidInput:<name>` or `Format:<line>`.

- **Result:** the matching `Expect` value.

- **Errors:** the text is none of these forms (`InvalidInput`, name `text`).

- **Example:**

```rust
use ricemath_verify::parse_expect;

fn main() {
    println!("{:?}", parse_expect("-"));
    println!("{:?}", parse_expect("InvalidInput:x"));
    println!("{:?}", parse_expect("Format:12"));
    println!("{:?}", parse_expect("other"));
}
```

```text
Ok(Value)
Ok(InvalidInput("x"))
Ok(Format(12))
Err(InvalidInput { name: "text", reason: "invalid expectation token" })
```

- **Method:** it compares the text with each form.

`Expect<'a>` is an enum: `Value` (the word `-`), `NoValue`, `InvalidInput(&'a str)` (the name), `Format(usize)` (the line) and `Io`.

### `list`

- **In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

- **Call:**

```rust
pub fn list(text: &str, separator: char) -> Result<List<'_>, Error>
```

- **Inputs:**

  - `text`: type `&str`; unit none; meaning: the items with a separator between them; `-` is the empty list; limits: no empty item.
  - `separator`: type `char`; unit none; meaning: the character between the items; limits: `,` or `;`.

- **Result:** the items, one by one, as text.

- **Errors:** `separator` is not `,` or `;` (`InvalidInput`, name `separator`). An item is empty (`InvalidInput`, name `text`).

- **Example:**

```rust
use ricemath_verify::list;

fn main() -> Result<(), ricemath_verify::Error> {
    let items: Vec<&str> = list("a,b,c", ',')?.collect();
    println!("{items:?}");
    println!("{:?}", list("a|b", '|').is_err());
    Ok(())
}
```

```text
["a", "b", "c"]
true
```

- **Method:** it splits the text at the separator.

`List<'a>` is an iterator over the items. Each item is a `&'a str`.

### `write_repr_f64`

- **In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

- **Call:**

```rust
pub fn write_repr_f64<W: core::fmt::Write>(
    w: &mut W,
    x: f64,
) -> core::fmt::Result
```

- **Inputs:**

  - `w`: type `&mut W`; unit none; meaning: where to write the text; limits: any type with `core::fmt::Write`.
  - `x`: type `f64`; unit none; meaning: the value to write; limits: any value.

- **Result:** text in the form of Python `repr`, for example `0.1`, `100.0`, `1e-05`, `nan` or `-inf`.

- **Errors:** the writer `w` gives an error.

- **Example:**

```rust
use ricemath_verify::write_repr_f64;

fn main() -> core::fmt::Result {
    let mut text = String::new();
    write_repr_f64(&mut text, 0.00001)?;
    text.push(' ');
    write_repr_f64(&mut text, 100.0)?;
    println!("{text}");
    Ok(())
}
```

```text
1e-05 100.0
```

- **Method:** it takes the shortest digits that give `x` back and sets the decimal point.

### `write_summary`

- **In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

- **Call:**

```rust
pub fn write_summary<
    W: core::fmt::Write,
    T: Float,
    const N: usize,
    const X: usize,
    const Y: usize,
>(
    w: &mut W,
    score: &Score<T, N, X, Y>,
) -> core::fmt::Result
```

- **Inputs:**

  - `w`: type `&mut W`; unit none; meaning: where to write the text; limits: any type with `core::fmt::Write`.
  - `score`: type `&Score<T, N, X, Y>`; unit none; meaning: the score to write; limits: any score.

- **Result:** the line has the counts, the worst errors and the histogram, with `;` between the parts.

- **Errors:** the writer `w` gives an error.

- **Example:**

```rust
use ricemath_verify::{
    Axis, Histogram, Score, Tolerance, write_summary,
};

fn main() -> Result<(), ricemath_verify::Error> {
    let histogram =
        Histogram::<4, 6>::new(Axis::Linear { lo: 0.0, hi: 4.0 })?;
    let mut score = Score::new(
        [Tolerance::ulps(0), Tolerance::ulps(4)],
        histogram,
    )?;
    score.add(0, 1.0, 1.0_f64, 1.0);
    score.add(1, 2.5, 2.0_f64, f64::from_bits(2.0_f64.to_bits() + 3));
    score.add(2, 3.5, 3.0_f64, 4.0);
    let mut text = String::new();
    let _ = write_summary(&mut text, &score);
    println!("{text}");
    Ok(())
}
```

```text
cases=3;passed=1,1;failed=1;class=0;unscored=0;max_ulps=2251799813685248@2;max_abs=0x3ff0000000000000@2;cells=1:0:1,2:2:1,3:4:1;under=0;over=0;nan=0
```

- **Method:** it writes each count in a fixed order.

`Score<T, N, X, Y>` keeps the result of many test cases: `N` tiers, `X` input bins and `Y` error bins.
Make it with `Score::new(tiers, histogram)`. It gives `InvalidInput` (name `tiers`) when `N` is 0 or a tier has a bad limit.
Add a case with `add(index, input, expected, got)`. Read the result with `cases`, `passed(tier)`, `failed`, `class_mismatches`, `unscored`, `max_ulps`, `max_abs`, `tiers` and `histogram`.

### `write_markdown`

- **In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

- **Call:**

```rust
pub fn write_markdown<
    W: core::fmt::Write,
    T: Float,
    const N: usize,
    const X: usize,
    const Y: usize,
>(
    w: &mut W,
    title: &str,
    score: &Score<T, N, X, Y>,
) -> core::fmt::Result
```

- **Inputs:**

  - `w`: type `&mut W`; unit none; meaning: where to write the text; limits: any type with `core::fmt::Write`.
  - `title`: type `&str`; unit none; meaning: the name of the table; limits: any text.
  - `score`: type `&Score<T, N, X, Y>`; unit none; meaning: the score to write; limits: any score.

- **Result:** a Markdown table with the cases, the passes of each tier, the fails, the worst errors and the histogram.

- **Errors:** the writer `w` gives an error.

- **Example:**

```rust
use ricemath_verify::{
    Axis, Histogram, Score, Tolerance, write_markdown,
};

fn main() -> Result<(), ricemath_verify::Error> {
    let histogram =
        Histogram::<4, 6>::new(Axis::Linear { lo: 0.0, hi: 4.0 })?;
    let mut score = Score::new(
        [Tolerance::ulps(0), Tolerance::ulps(4)],
        histogram,
    )?;
    score.add(0, 1.0, 1.0_f64, 1.0);
    score.add(1, 2.5, 2.0_f64, f64::from_bits(2.0_f64.to_bits() + 3));
    score.add(2, 3.5, 3.0_f64, 4.0);
    let mut text = String::new();
    let _ = write_markdown(&mut text, "Example", &score);
    println!("{text}");
    Ok(())
}
```

```text
## Example

| measure | value |
|---|---|
| cases | 3 |
| tier 1: 0 ULP | 1 |
| tier 2: 4 ULP | 1 |
| failed | 1 |
| class mismatch | 0 |
| no verdict | 0 |
| largest ULP distance | 2251799813685248 (case 2) |
| largest absolute error | 1.0 (case 2) |

| input bin | e0 | e1 | e2 | e3 | e4 | e5 |
|---|---|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1 | 1 | 0 | 0 | 0 | 0 | 0 |
| 2 | 0 | 0 | 1 | 0 | 0 | 0 |
| 3 | 0 | 0 | 0 | 0 | 1 | 0 |

outside the input range: under 0, over 0, NaN 0

```

- **Method:** it writes one table row for each measure.

## Errors

A function that can fail returns `Error`. `Error` has four variants:

- `InvalidInput { name, reason }`: an argument is not valid.
  It is NaN or infinite where the function needs a finite value, or it is outside the domain.
  It can also be a slice of the wrong length, or text that does not follow the grammar.
  `name` is the argument as in the signature.
- `NoValue { reason }`: the arguments are valid, but the result is not finite (an overflow).
- `Format { line, reason }`: a table text does not follow the table format. `line` starts at 1.
- `Io { reason }`: the crate cannot read a file (feature `std` only).

`Error` has the attribute `non_exhaustive`: use a `_` arm when you match it.

## Number types

Each function `name` takes `f64`. Its `name_f32` form takes `f32` and rounds once; `name_u` takes measured numbers; `name_ratio` takes integers and exact ratios. A ratio result is exact when its list row gives an exact formula. Otherwise, the form rounds each input once to `f64` and returns the plain function's result. For example, `abs_error(1.0_f64, 1.5)` returns `0.5`; `x_bin_f32(&Axis::Linear { lo: 0.0, hi: 8.0 }, 4, 1.0_f32)` returns `XBin::Bin(0)`; `abs_error_ratio((1, 3), 1)` returns `0.6666666666666667` after input conversion. `docs/number-forms.tsv` has the complete list.

A 64-bit integer that `f64` cannot hold exactly is an error. A ratio with denominator zero is also an error.

## Accuracy

This section tells what was compared and the largest error.
The tests compare each function with exact values. The exact values come from exact models, not from this crate.
The largest error of a function is the largest error over all its test rows.

The table below gives 24 public functions.
The last two columns give the test rows and the largest error (`worst`) for `f64` and `f32`.
The numbers come from `docs/validation-report.json`.
`exact` means that the test replays the function against the file `exact.tsv`, and the largest error is 0.
A number is the largest error of a the file `values.tsv` function, in the unit of the function.
A function with no float type has one count, in the `f64` column.

- `ulp_distance`: gives ULP distance of two values; rule or method: steps on the ordered line, `+0` and `-0` one point; f64 rows, worst: 864, exact; f32 rows, worst: 864, exact.
- `ulp_size`: gives size of one ULP of a value; rule or method: `2^(max(e, emin) - p + 1)`; f64 rows, worst: 68, exact; f32 rows, worst: 68, exact.
- `class`: gives class of a value; rule or method: nine classes from the bit pattern; f64 rows, worst: 68, exact; f32 rows, worst: 68, exact.
- `class_match`: gives class match of expected and computed value; rule or method: NaN needs NaN, zero and infinity need the same bits; f64 rows, worst: 794, exact; f32 rows, worst: 794, exact.
- `abs_error`: gives absolute error; rule or method: one rounding of `abs(got - expected)`; f64 rows, worst: 173, exact; f32 rows, worst: 173, exact.
- `rel_error`: gives relative error; rule or method: `abs(got - expected) / abs(expected)` with an overflow path; f64 rows, worst: 133, 5.000e-1; f32 rows, worst: 133, 5.000e-1.
- `check`: gives verdict of one tolerance on one case; rule or method: `abs + rel * abs(expected)`, or a bound in ULP; f64 rows, worst: 653, exact; f32 rows, worst: 653, exact.
- `first_passing`: gives first tier of an ordered list that passes; rule or method: tiers checked in order; f64 rows, worst: 120, exact; f32 rows, worst: 120, exact.
- `x_bin`: gives input bin of a value; rule or method: linear or log10 axis, `floor(t * bins)`, clamped; f64 rows, worst: 848, exact (no float type); f32 rows, worst: -.
- `error_bin`: gives error bin of a ULP distance; rule or method: bit length of the distance; f64 rows, worst: 98, exact (no float type); f32 rows, worst: -.
- `parse_table`: gives records of a test data text; rule or method: header lines, column line, tab-separated records; f64 rows, worst: 20, exact (no float type); f32 rows, worst: -.
- `read_file`: gives a test data file as a table (feature `std`); rule or method: reads the file into a `String`; f64 rows, worst: 4, exact (no float type); f32 rows, worst: -.
- `parse_f64`: gives `f64` of a test data field; rule or method: grammar and rounding of core `str::parse`; f64 rows, worst: 82, exact; f32 rows, worst: -.
- `parse_f32`: gives `f32` of a test data field; rule or method: grammar and rounding of core `str::parse`; f64 rows, worst: -; f32 rows, worst: 82, exact.
- `parse_expect`: gives expected value or error token of a field; rule or method: tokens `-`, `NoValue`, `InvalidInput:<name>`, `Format:<line>`, `Io`; f64 rows, worst: 17, exact (no float type); f32 rows, worst: -.
- `list`: gives items of a separated list; rule or method: `,` or `;` separator, `-` for the empty list; f64 rows, worst: 11, exact (no float type); f32 rows, worst: -.
- `write_repr_f64`: gives Python `repr` text of an `f64`; rule or method: shortest round-trip digits; f64 rows, worst: 63, exact; f32 rows, worst: -.
- `l2_norm`: gives l2 norm of a vector; rule or method: scaled sum of squares, no overflow or underflow; f64 rows, worst: 26, 8.657e-1; f32 rows, worst: 26, 8.153e-1.
- `rel_l2_error`: gives relative l2 error of a vector; rule or method: l2 norm of the difference over the l2 norm of the expected vector; f64 rows, worst: 47, 4.755e14; f32 rows, worst: 47, 5.285e5.
- `rel_max_error`: gives relative max error of a vector; rule or method: largest element error over the largest expected element; f64 rows, worst: 47, 0; f32 rows, worst: 47, 4.072e-1.
- `max_abs_error`: gives largest absolute error and its first index; rule or method: element-wise absolute error; f64 rows, worst: 47, exact; f32 rows, worst: 47, exact.
- `ulp_error`: gives error in fractions of an ULP of an oracle; rule or method: `abs(got - oracle) / u`, `u` the ULP of the type at `abs(oracle)`; f64 rows, worst: 51, 0; f32 rows, worst: 51, 0.
- `write_summary`: gives one-line summary of a score; rule or method: counts per tier, failures, largest errors; f64 rows, worst: 8, exact; f32 rows, worst: 8, exact.
- `write_markdown`: gives markdown report of a score; rule or method: counts table and heat map of the histogram; f64 rows, worst: 8, exact; f32 rows, worst: 8, exact.

The large `worst` values of `rel_l2_error` and `rel_error` are the largest values over all test rows.
These rows include the hard cases.
The numbers give the measured agreement with the test data.
They do not tell you how a function behaves on other inputs.

`docs/validation-report.json` has 39 entries for 24 functions, one for each function and float type.
Each entry gives the function, the type and the number of test rows (`rows`).
It also gives the rows that expect an error (`error_rows`), `x_rows` and the worst measured value (`worst`).
A generator in `tools/oracle` makes the test data from exact models, not from this crate.
A check in the repository compares the report with the output of `examples/validation_report.rs`.
The `worst` value is 0 for most entries.
These entries are not zero: `rel_error`, `l2_norm`, `rel_l2_error` (both types) and `rel_max_error` (`f32`).
Read the report for the numbers.

## Sources

The methods are known formulas and rules: the bit patterns of IEEE 754 floats for the ULP distance and the classes, one rounded subtraction for the absolute error, and a scaled sum of squares for the l2 norm.
The tests compare the functions with exact values that a generator in `tools/oracle` makes from exact models (Python `fractions` and `mpmath`). They do not use this crate.
The IEEE 754 standard (2019) was not read; the binary formats and rounding are as recalled. The ricemath table files `special` and `graphinv` were read directly, for the table format.
See [PROVENANCE.md](https://github.com/ricemath/ricemath-verify/blob/main/PROVENANCE.md) for the sources, the licences and the citation table.

## Release notes

### 0.1.2 (2026-12-14)

- A new page, `docs/pages/functions.md`, explains the library and each function in plain words: the question that the function answers, its inputs with limits, its result and when it fails.
- This page now has a section for each function, with the call, the inputs, the result, the errors, an example and the method.

### 0.1.1 (2026-12-08)

- Rust: crate `ricemath-verify` on crates.io. It has the same functions as 0.1.0.

### 0.1.0 (2026-12-08)

- First release of the Rust crate `ricemath-verify` on crates.io.
- Tolerance checks: `Tolerance`, `check` and `first_passing` accept a result by absolute error, relative error or ULP distance (the distance in floats between two numbers).
- Error measures for one number: `abs_error`, `rel_error`, `class`, `class_match`, `ulp_distance`, `ulp_size` and `ulp_error`.
- Error measures for lists of numbers: `l2_norm`, `rel_l2_error`, `rel_max_error` and `max_abs_error`.
- Histograms: `Axis`, `XBin`, `x_bin`, `error_bin` and `Histogram` count test cases by input value and error size.
- Scores and reports: `Score`, `write_summary` and `write_markdown` collect the results of many cases and write them as text or as a Markdown table.
- Test data: `Table`, `Records`, `Record`, `parse_table` and `read_file` read tab-separated tables. `parse_f64`, `parse_f32`, `parse_expect`, `list` and `write_repr_f64` read and write the fields.
- The library works without the standard library (`no_std`), uses no allocation, and has `libm` as its only dependency.
- A validation report, `docs/validation-report.json`, gives the number of test rows and the largest error for each function.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-verify/blob/main/CHANGELOG.md).

## Help

If you find an error or have a question, open an issue: [issues page](https://github.com/ricemath/ricemath-verify/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
