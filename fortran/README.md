# verify, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md)

## What it does

`ricemath_verify` checks the error of numbers that your Fortran program computes. You give it the answer you expect and the answer you got. It tells you the absolute error, the relative error, the distance in ULPs (the steps between two floats), and whether the result is inside a tolerance.

It is a thin Fortran module on top of the `ricemath-verify` C library. The module uses `iso_c_binding`. It works with `real(c_double)`.

## Install

You need `gfortran`, `fpm` (the Fortran package manager) and the C library `libricemath_verify_capi`.

1. Build the C library with Cargo: `cargo build --release -p ricemath-verify-capi`. It writes `libricemath_verify_capi.a` in `target/release`.
2. Get the repository, then add the folder `fortran` to your `fpm.toml`:

```toml
[dependencies]
ricemath_verify = { path = "/path/to/ricemath-verify/fortran" }
```

3. Build and run with the folder of the C library on the link path: `LD_LIBRARY_PATH=/path/to/target/release fpm run --link-flag -L/path/to/target/release`.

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

### error_bin

Fortran: `rm_error_bin(bins, ulps, present, bin)`. It returns a status. `present` is `.false.` when there is no distance. `bin` counts from 0.

**In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

**Inputs:** `bins`: the number of groups, from 3 to 66. `ulps`: the ULP distance, a whole number, or `None` when there is no distance.

**Result:** the group number from 0 to `bins - 1`. A distance of 0 goes in group 0. A distance of 1 goes in group 1, a distance of 2 or 3 in group 2, and so on. Large distances go in group `bins - 2`. `None` goes in group `bins - 1`.

**It fails when:** `bins` is below 3 or above 66 (`InvalidInput`, name `bins`).

**Method:** the group is the number of bits of the distance, with an upper limit.

### list

Fortran: `rm_list(text, separator, items, count)`. It returns a status. `items` is a character array that you give. The status is not 0 when it has too few elements.

**In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

**Inputs:** `text`: the items with a separator between them. The text `-` is the empty list. `separator`: the character `,` or `;`.

**Result:** the items, one by one, as text.

**It fails when:** `separator` is not `,` or `;` (`InvalidInput`, name `separator`). An item is empty (`InvalidInput`, name `text`).

**Method:** it splits the text at the separator.

### parse_expect

Fortran: `rm_parse_expect(text, kind, name, line)`. It returns a status. `kind` is 0 for a value, 1 for `NoValue`, 2 for `InvalidInput`, 3 for `Format` and 4 for `Io`.

**In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

**Inputs:** `text`: one of `-` (no error), `NoValue`, `Io`, `InvalidInput:<name>` (the name has letters, digits and `_`) or `Format:<line>` (a whole number without a leading 0).

**Result:** the matching `Expect` value.

**It fails when:** the text is none of these forms (`InvalidInput`, name `text`).

**Method:** it compares the text with each form.

### merge_histograms

Fortran: `rm_merge_histograms(axis, cases, from, from_cases, counts)` and `rm_merge_histograms_f32`. They return a status. `cases` and `from_cases` are arrays of `rm_hist_case`: `x` is the input, `ulps` is the ULP distance (an `int64` that holds the bits of an unsigned number), and `present` is 1 when there is a distance, 0 when there is none.

**In plain words:** Builds two histograms of errors, each with 4 rows and 8 columns, and adds the counts of the second into the first.

**Result:** `counts` has 35 values: the 32 cells row by row, then the counts under, over and NaN.

**It fails when:** the two axes are not equal (`InvalidInput`, name `from`).

### histogram_total

Fortran: `rm_histogram_total(axis, cases, total)` and `rm_histogram_total_f32`. They return a status.

**In plain words:** Builds a histogram from a list of cases and gives the total of all its counts.

**Result:** `total` is the total. It stops at the largest value of 64 bits.

### error_quantile

Fortran: `rm_error_quantile(axis, cases, num, den, bin, present)` and `rm_error_quantile_f32`. They return a status. `present` is `.false.` when there is no bin.

**In plain words:** Builds a histogram from a list of cases and finds the error group that holds a given share of the cases.

**Result:** `bin` is the first error group at rank max(1, ceil(num * n / den)).

**It fails when:** `den` is 0 (`InvalidInput`, name `den`) or `num` is more than `den` (`InvalidInput`, name `num`).

### parse_f32

Fortran: `rm_parse_f32(text, value)`. It returns a status. `value` is `real(c_float)`.

**In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

**Inputs:** `text`: a number in the same forms as for `parse_f64`.

**Result:** the nearest `f32` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

**Method:** it uses the number reader of the Rust standard library.

### parse_table

Fortran: `rm_parse_table(text, columns, header, records)`. It returns a status. You get the number of columns, header lines and records.

**In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

**Inputs:** `text`: the text of the table. Lines that start with `#` at the top are the header. The next line names the columns. The names must not be empty or repeated. Each later line is a record with the same number of fields. A `#` line after the column line is a comment.

**Result:** a `Table` that points into `text`. It gives the header lines, the columns and the records.

**It fails when:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`Format`, with the line number).

**Method:** it reads the text line by line and checks each line.

### read_file

Fortran: `rm_read_file(path, buffer, length)`. It returns a status. `buffer` is a character variable that you give. The status is not 0 when the file does not fit.

**In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

**Inputs:** `path`: the path of the file. The file must be UTF-8 text.

**Result:** the text of the file.

**It fails when:** the file cannot be read or is not UTF-8 text (`Io`).

**Method:** it calls the file reader of the Rust standard library.

### write_markdown

Fortran: `rm_write_markdown(title, tiers, axis, cases, text)`. It returns a status. `tiers` holds three `rm_tolerance`, `axis` is an `rm_axis`, `cases` is an array of `rm_case`, and `text` is an allocatable character variable.

**In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

**Inputs:** `w`: where to write the text. `title`: the name of the table. `score`: the score to write.

**Result:** a Markdown table with the cases, the passes of each tier, the fails, the worst errors and the histogram.

**It fails when:** the writer `w` gives an error.

**Method:** it writes one table row for each measure.

### write_repr_f64

Fortran: `rm_write_repr_f64(x, text)`. It returns a status. `text` is an allocatable character variable.

**In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

**Inputs:** `w`: where to write the text. `x`: any `f64`.

**Result:** text in the form of Python `repr`, for example `0.1`, `100.0`, `1e-05`, `nan` or `-inf`.

**It fails when:** the writer `w` gives an error.

**Method:** it takes the shortest digits that give `x` back and sets the decimal point.

### write_summary

Fortran: `rm_write_summary(tiers, axis, cases, text)`. It returns a status. The arguments are as for `rm_write_markdown`.

**In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

**Inputs:** `w`: where to write the text (anything that takes text). `score`: the score to write.

**Result:** the line has the counts, the worst errors and the histogram, with `;` between the parts.

**It fails when:** the writer `w` gives an error.

**Method:** it writes each count in a fixed order.

### x_bin

Fortran: `rm_x_bin(axis, bins, x, kind, index)`. It returns a status. `axis` is `rm_axis(0, lo, hi)` for a linear scale or `rm_axis(1, lo, hi)` for log10. `kind` is 0 for a group, 1 for under, 2 for over and 3 for NaN. `index` counts from 0.

**In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

**Inputs:** `axis`: `Linear { lo, hi }` or `Log10 { lo, hi }`. `lo` and `hi` are finite, and `hi` is larger than `lo`. For `Linear`, `hi - lo` is finite. For `Log10`, `lo` is larger than 0. `bins`: the number of groups, from 1 to 65536. `x`: the input value, any `f64`.

**Result:** `Bin(i)` with `i` from 0 to `bins - 1`, or `Under` (below `lo`), `Over` (above `hi`) or `Nan`. The value `hi` goes in the last bin.

**It fails when:** `lo`, `hi` or `bins` is outside its range (`InvalidInput`, name `lo`, `hi` or `bins`).

**Method:** it scales `x` to a position from 0 to 1 on the axis and multiplies by `bins`.

## Other names

For `real(c_float)`, add `_f32` to the name, for example `rm_abs_error_f32`. `rm_ulp_error_f32` and the related functions take a `real(c_double)` oracle and a `real(c_float)` result. `rm_max_ulp_distance` gives the largest ULP distance of two arrays and its index. `rm_error_kind` and `rm_error_kind_name` give the kind of a status and its name. `rm_version` gives the version of the library.

## Release notes

Newest first.

- **0.1.0:** the first Fortran release. It has the module `ricemath_verify` with the functions above, for `real(c_double)` and `real(c_float)`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

