# verify, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md)

## What it does

`ricemath_verify` checks the error of numbers that your Fortran program computes. You give it the answer you expect and the answer you got. It tells you the absolute error, the relative error, the distance in ULPs (the steps between two floats), and whether the result is inside a tolerance.

It is a thin Fortran module on top of the `ricemath-verify` C library. The module uses `iso_c_binding`. It works with `real(c_double)`.

## Install

You need `gfortran`, `fpm` (the Fortran package manager) and the C library `libricemath_verify_capi`.

1. Build the C library with Cargo: `cargo build --release -p ricemath-verify-capi`. It writes `libricemath_verify_capi.a` in `target/release`.
2. Add the package to your `fpm.toml`:

```toml
[dependencies]
ricemath_verify = { git = "https://github.com/ricemath/ricemath-verify", rev = "main" }
```

3. Build with the folder of the C library on the link path: `fpm run --link-flag -L/path/to/target/release`.

The package source is in the `fortran` folder: https://github.com/ricemath/ricemath-verify/tree/main/fortran

## Example

```fortran
program example
  use, intrinsic :: iso_c_binding
  use ricemath_verify
  implicit none
  real(c_double) :: value
  integer :: status

  status = rm_abs_error(1.0_c_double, 1.5_c_double, value)
  print '(a,i0,a,f4.2)', "status ", status, ", absolute error ", value

  status = rm_rel_error(1.0_c_double, 1.5_c_double, value)
  print '(a,i0,a,f4.2)', "status ", status, ", relative error ", value
end program example
```

Output:

```text
status 0, absolute error 0.50
status 0, relative error 0.50
```

## Errors

Every function returns an integer status and never stops your program. Status 0 means success. Any other status is an error. The low 8 bits are the kind: `RM_INVALID_INPUT` (1), `RM_NO_VALUE` (2), `RM_FORMAT` (3), `RM_IO` (4), `RM_NULL_POINTER` (5), `RM_PANIC` (6) or `RM_UNKNOWN_ERROR` (7). The bits above them are the position of the argument at fault, counted from 1.

```fortran
status = rm_abs_error(ieee_value(0.0_c_double, ieee_quiet_nan), 1.0_c_double, value)
if (status /= 0) print '(a)', rm_error_message(status)
```

The output is `invalid input`. This code needs `use, intrinsic :: ieee_arithmetic`. When a function returns an error, the output argument is zero. `rm_error_message(status)` gives the name of the kind. `rm_version()` gives the version of the library.

## Functions

Each section names the Fortran function. The inputs, units and results are the same as in the other languages. Arrays are whole Fortran arrays; the lengths come from the arrays. Indexes that come back are counted from 1.

### ulp_distance

Fortran: `rm_ulp_distance(a, b, distance, present)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

**Inputs:** `a` and `b`: two floats of the same type (`f32` or `f64`). Any value is allowed, also NaN and infinity.

**Result:** the number of floats between `a` and `b`, as a whole number from 0 up. No result (`None`) when a value is NaN, or when exactly one value is infinite, or when the two infinities have opposite signs. The values +0 and -0 count as the same number.

**It fails when:** it never fails. It gives no result in the cases above.

**Method:** it puts the floats in one order by their bit patterns, and it subtracts the two positions.

### ulp_size

Fortran: `rm_ulp_size(x, value)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

**Inputs:** `x`: a float of type `f32` or `f64`. It must be finite (not NaN, not infinity). The sign does not change the result.

**Result:** the distance from `|x|` to the next larger float, in the type of `x`. At 0 it is the smallest positive float.

**It fails when:** `x` is NaN or infinite (`InvalidInput`, name `x`).

**Method:** it reads the exponent of `x` from its bit pattern and builds the power of two that is the step.

### ulp_error

Fortran: `rm_ulp_error(oracle, got, value)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

**Inputs:** `oracle`: the exact answer, as `f64`. It must be finite and not larger than the largest value of the type of `got`. `got`: the result to check, `f32` or `f64`. It must be finite.

**Result:** `|got - oracle|` divided by the size of one step of the type at `|oracle|`, as `f64`.

**It fails when:** `oracle` is NaN, infinite or too large for the type (`InvalidInput`, name `oracle`). `got` is NaN or infinite (`InvalidInput`, name `got`). The result is too large for `f64` (`NoValue`).

**Method:** it divides the difference by the exact power of two that is the step at the oracle.

## Single values and tolerance

### class

Fortran: `rm_class(x, tag)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

**Inputs:** `x`: a float of type `f32` or `f64`. Any value is allowed.

**Result:** one of `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`.

**It fails when:** it never fails.

**Method:** it reads the sign, exponent and fraction bits of `x`.

### class_match

Fortran: `rm_class_match(expected, got, match)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

**Inputs:** `expected` and `got`: two floats of the same type. Any value is allowed.

**Result:** `true` or `false`. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.

**It fails when:** it never fails.

**Method:** it compares the classes of the two values.

### abs_error

Fortran: `rm_abs_error(expected, got, value)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

**Inputs:** `expected` and `got`: two finite floats of the same type.

**Result:** `|got - expected|`, in the same type, rounded once.

**It fails when:** `expected` or `got` is NaN or infinite (`InvalidInput`, name `expected` or `got`). The error is larger than the largest finite float (`NoValue`).

**Method:** one subtraction, then the absolute value.

### rel_error

Fortran: `rm_rel_error(expected, got, value)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

**Inputs:** `expected` and `got`: two finite floats of the same type. `expected` must not be 0.

**Result:** `|got - expected| / |expected|`, in the same type.

**It fails when:** a value is NaN or infinite (`InvalidInput`, name `expected` or `got`). `expected` is 0 (`InvalidInput`, name `expected`). The result is too large (`NoValue`).

**Method:** one subtraction and one division. It halves the values first when the difference would overflow.

### check

Fortran: `rm_check(tol, expected, got, passed)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

**Inputs:** `tolerance`: a `Tolerance`. `expected` and `got`: two floats of the same type. NaN and infinity are allowed.

**Result:** `true` when the case passes, else `false`. When a value is NaN or infinite, the answer is the result of `class_match`.

**It fails when:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`InvalidInput`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`InvalidInput`, name `expected`).

**Method:** it compares the ULP distance with `n`, or the error with `abs + rel * |expected|`.

### first_passing

Fortran: `rm_first_passing(tiers, expected, got, tier, present)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

**Inputs:** `tiers`: a list of tolerances that is not empty. `expected` and `got`: two floats of the same type.

**Result:** the position of the first tier that passes (the first tier is 0), or `None` when no tier passes.

**It fails when:** the list is empty (`InvalidInput`, name `tiers`). A tier fails in `check`. The first such error is returned at once.

**Method:** it calls `check` for each tier in order and stops at the first pass.

## Lists of numbers

### l2_norm

Fortran: `rm_l2_norm(x, value)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

**Inputs:** `x`: a list of floats that is not empty. Each value must be finite. For a complex list, give the real and imaginary parts one after the other.

**Result:** the square root of the sum of the squares of the values, in the type of the list.

**It fails when:** the list is empty, or a value is NaN or infinite (`InvalidInput`, name `x`). The norm is too large for the type (`NoValue`).

**Method:** it divides each value by the largest one before it squares, so the squares do not overflow.

### rel_l2_error

Fortran: `rm_rel_l2_error(expected, got, value)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the l2 norm of `got - expected` divided by the l2 norm of `expected`.

**It fails when:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A norm or the quotient is too large (`NoValue`).

**Method:** it subtracts value by value, then divides one l2 norm by the other.

### rel_max_error

Fortran: `rm_rel_max_error(expected, got, value)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the largest `|got_i - expected_i|` divided by the largest `|expected_i|`.

**It fails when:** the same input rules fail as for `rel_l2_error` (`InvalidInput`). A difference or the quotient is too large (`NoValue`).

**Method:** it takes the largest difference and the largest expected value, and divides.

### max_abs_error

Fortran: `rm_max_abs_error(expected, got, value, index)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

**Inputs:** `expected`: the right values, finite and not empty. They may all be 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** a pair: the largest `|got_i - expected_i|` and the first position (from 0) where it occurs.

**It fails when:** `expected` is empty or not finite, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A difference is too large (`NoValue`).

**Method:** it goes through the lists once and keeps the largest difference.

## Histograms

### parse_f64

Fortran: `rm_parse_f64(text, value)`. It returns a status; the result goes in the output arguments. Floats are `real(c_double)`.

**In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

**Inputs:** `text`: a number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. Upper and lower case are both allowed.

**Result:** the nearest `f64` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

**Method:** it uses the number reader of the Rust standard library.

Not in this language: error_bin, list, parse_expect, parse_f32, parse_table, read_file, write_markdown, write_repr_f64, write_summary, x_bin

## Release notes

Newest first.

- **0.1.0:** the first Fortran release. It has the module `ricemath_verify` with the functions above, for `real(c_double)`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

