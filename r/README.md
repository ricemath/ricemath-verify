# verify, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

`ricemathverify` is an R package that helps you check a number that your program gives you. A program that does maths on a computer often gives an answer that is a little wrong. The error is small, because a computer keeps only a limited number of digits. This package tells you how big the error is, in plain terms: the plain distance, the share of the right answer, or the number of steps between two neighbouring floats (ULPs).

It calls the C library of `ricemath-verify`. All numbers in R are 64-bit floats, so every function here works on 64-bit floats.

## Install

You need R 4.0 or newer, a C compiler, and the C library `libricemath_verify_capi` with its header `ricemath_verify.h`. Build the library once from the source folder, then install the package from the `r` folder:

```sh
cargo build --release -p ricemath-verify-capi
RICEMATH_VERIFY_LIBDIR=$PWD/target/release RICEMATH_VERIFY_INCLUDE=$PWD/capi/include R CMD INSTALL r
```

The two variables tell the build where the library and the header are. The library is linked into the package when it is installed, so the build folder can be deleted or moved after the install.

## Quick start

```r
library(ricemathverify)
rm_abs_error(1, 1.25)
rm_l2_norm(c(3, 4))
```

Output:

```text
[1] 0.25
[1] 5
```

## How to read an error

A call with input that the library rejects stops with an R error. The R session goes on. The message names the kind of error, the argument and the reason:

```r
tryCatch(rm_abs_error(1, Inf), error = function(e) conditionMessage(e))
```

The message starts with `ricemathverify:` and then gives the kind of error, and in brackets the argument name and the reason that the library gives. The kinds are invalid input (a value is NaN, infinite or out of range), no value (the result is too large), and format (a text cannot be read). Catch the error with `tryCatch` when you want to go on.

## Functions

Functions take numbers, numeric vectors, text, or named lists as described below. Positions in a result count from 1.

### class

Call it as `rm_class(...)`.

**In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

**Inputs:** `x`: a float of type `f32` or `f64`. Any value is allowed.

**Result:** one of `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`.

**It fails when:** it never fails.

### class_match

Call it as `rm_class_match(...)`.

**In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

**Inputs:** `expected` and `got`: two floats of the same type. Any value is allowed.

**Result:** `true` or `false`. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.

**It fails when:** it never fails.

### abs_error

Call it as `rm_abs_error(...)`.

**In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

**Inputs:** `expected` and `got`: two finite floats of the same type.

**Result:** `|got - expected|`, in the same type, rounded once.

**It fails when:** `expected` or `got` is NaN or infinite (`InvalidInput`, name `expected` or `got`). The error is larger than the largest finite float (`NoValue`).

### rel_error

Call it as `rm_rel_error(...)`.

**In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

**Inputs:** `expected` and `got`: two finite floats of the same type. `expected` must not be 0.

**Result:** `|got - expected| / |expected|`, in the same type.

**It fails when:** a value is NaN or infinite (`InvalidInput`, name `expected` or `got`). `expected` is 0 (`InvalidInput`, name `expected`). The result is too large (`NoValue`).

### ulp_distance

Call it as `rm_ulp_distance(...)`.

**In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

**Inputs:** `a` and `b`: two floats of the same type (`f32` or `f64`). Any value is allowed, also NaN and infinity.

**Result:** the number of floats between `a` and `b`, as a whole number from 0 up. No result (`None`) when a value is NaN, or when exactly one value is infinite, or when the two infinities have opposite signs. The values +0 and -0 count as the same number.

**It fails when:** it never fails. It gives no result in the cases above.

### ulp_size

Call it as `rm_ulp_size(...)`.

**In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

**Inputs:** `x`: a float of type `f32` or `f64`. It must be finite (not NaN, not infinity). The sign does not change the result.

**Result:** the distance from `|x|` to the next larger float, in the type of `x`. At 0 it is the smallest positive float.

**It fails when:** `x` is NaN or infinite (`InvalidInput`, name `x`).

### ulp_error

Call it as `rm_ulp_error(...)`.

**In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

**Inputs:** `oracle`: the exact answer, as `f64`. It must be finite and not larger than the largest value of the type of `got`. `got`: the result to check, `f32` or `f64`. It must be finite.

**Result:** `|got - oracle|` divided by the size of one step of the type at `|oracle|`, as `f64`.

**It fails when:** `oracle` is NaN, infinite or too large for the type (`InvalidInput`, name `oracle`). `got` is NaN or infinite (`InvalidInput`, name `got`). The result is too large for `f64` (`NoValue`).

### parse_f64

Call it as `rm_parse_f64(...)`.

**In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

**Inputs:** `text`: a number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. Upper and lower case are both allowed.

**Result:** the nearest `f64` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

### l2_norm

Call it as `rm_l2_norm(...)`.

**In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

**Inputs:** `x`: a list of floats that is not empty. Each value must be finite. For a complex list, give the real and imaginary parts one after the other.

**Result:** the square root of the sum of the squares of the values, in the type of the list.

**It fails when:** the list is empty, or a value is NaN or infinite (`InvalidInput`, name `x`). The norm is too large for the type (`NoValue`).

### rel_l2_error

Call it as `rm_rel_l2_error(...)`.

**In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the l2 norm of `got - expected` divided by the l2 norm of `expected`.

**It fails when:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A norm or the quotient is too large (`NoValue`).

### rel_max_error

Call it as `rm_rel_max_error(...)`.

**In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the largest `|got_i - expected_i|` divided by the largest `|expected_i|`.

**It fails when:** the same input rules fail as for `rel_l2_error` (`InvalidInput`). A difference or the quotient is too large (`NoValue`).

### max_abs_error

Call it as `rm_max_abs_error(...)`.

**In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

**Inputs:** `expected`: the right values, finite and not empty. They may all be 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** a pair: the largest `|got_i - expected_i|` and the first position (from 0) where it occurs.

**It fails when:** `expected` is empty or not finite, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A difference is too large (`NoValue`).

### check

**In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

`rm_check(tolerance, expected, got)` gives one logical value. A tolerance is `list(kind = 0L, abs = 1e-9, rel = 1e-12)` for an absolute and relative bound, or `list(kind = 1L, ulps = "4")` for a ULP bound. The ULP count is decimal text so all 64 bits are kept.

### first_passing

**In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

`rm_first_passing(tiers, expected, got)` takes a list of tolerance lists in order. It gives the first passing position counted from 1, or `NA` when no tier passes. An empty list raises an error.

### x_bin

**In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

`rm_x_bin(axis, bins, x)` takes an axis such as `list(kind = 0L, lo = 0, hi = 4)` (kind `1L` selects log10) and a whole numeric bin count. It gives `list(kind = "bin", index = 1)` for the first bin. Outside the range, the kind is `"under"`, `"over"` or `"nan"`, and the index is `NA`.

### error_bin

**In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

`rm_error_bin(bins, ulps)` takes a whole numeric bin count and a decimal integer text for the distance, or `NA_character_` for no distance. It gives a bin position counted from 1.

### parse_expect

**In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

`rm_parse_expect(text)` gives a named list with `kind`, `name` and `line`. The kind is `"value"`, `"NoValue"`, `"InvalidInput"`, `"Format"` or `"Io"`. An unused name is `""`; an unused line is 0. Format line numbers count from 1.

### parse_table

**In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

`rm_parse_table(text)` gives a named numeric vector with `columns`, `header` and `records` counts, as exposed by the C library. It checks every record. The result does not borrow the R text.

### read_file

**In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

`rm_read_file(path)` reads a UTF-8 file and returns its complete text. It grows its buffer as needed. An invalid path, invalid UTF-8 file, or a file too large for an R string raises an R error.

### write_repr_f64

**In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

`rm_write_repr_f64(x)` returns the C writer output as one string, including signed zero and nonfinite values. It uses the same shortest round-trip representation as the core.

### write_summary

**In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

`rm_write_summary(score)` returns one summary string. A score is a named list with `tiers` (exactly three tolerance lists), `axis` (the axis list above), and `cases`. Cases are a list of numeric vectors named `index`, `input`, `expected` and `got`, all of the same length. Case indices are positive exact integers counted from 1. The wrapper converts them to the core indices counted from 0; the returned report keeps those core indices.

### write_markdown

**In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

`rm_write_markdown(title, score)` returns the complete Markdown string. The score has the same form as for `rm_write_summary`. The writer collects the C output into an R string and returns an R error if the core rejects a score.

### More functions

Each of these takes the same kind of input as the function of the same family above and gives a number, or two numbers (a value and a position counted from 1).

- `rm_signed_ulp_error(oracle, got)`: the error in ULPs of the right answer, with a sign. It is negative when `got` is below `oracle`.
- `rm_min_abs(expected, got)`: the smallest plain tolerance that accepts `got`.
- `rm_min_rel(expected, got)`: the smallest relative tolerance that accepts `got`.
- `rm_l1_norm(x)`: the size of a list of numbers as the sum of the absolute values.
- `rm_rel_l1_error(expected, got)`: the error of a list of results as a share of the size of the right list, using the sum of the absolute values.
- `rm_max_ulp_error(oracle, got)`: the largest ULP error in a list, and where it is.
- `rm_max_ulp_distance(expected, got)`: the largest ULP distance in a list, and where it is.
- `rm_merge_histograms(axis, cases, from, from_cases)`: adds the counts of the second error histogram to the first and gives the 35 counts (32 cells row by row, then under, over, NaN). An axis is `list(kind = 0L, lo = 0, hi = 4)`. Cases are `list(x = numeric, ulps = character)`: `ulps` are decimal integer texts that keep all 64 bits, and `NA` means no distance. Unequal axes raise an error that names `from`.
- `rm_histogram_total(axis, cases)`: the number of cases in a histogram, as an integer text (it keeps all 64 bits).
- `rm_error_quantile(axis, cases, num, den)`: the first error bin (from 0) at rank max(1, ceil(num * n / den)), or `NA` when no case is counted. `num` and `den` are integer texts. A zero `den` raises an error that names `den`. A `num` above `den` raises an error that names `num`.
- The R functions use binary64 only. The `_f32` exports of the C library are not bound in R: R has no binary32 number type, so a value would be rounded to double again.
- `rm_growth_fit(sizes, errors)`: the line that fits the error against the size of the problem on a log scale. The result is the exponent and the intercept.
- `rm_version()`: the version of the C library, as text.

Not in this language: parse_f32, list

## Release notes

- 0.1.1: the first R release. It has the functions above.

Source: <https://github.com/ricemath/ricemath-verify/tree/main/r>

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
