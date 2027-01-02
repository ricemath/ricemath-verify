# ricemath-verify for Blood

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

**Blood itself is pre-alpha. It changes often and is not for production use. This package is tested with Blood 0.0.25 only.**

This library measures how far your computed numbers are from the right numbers.
It gives errors in ULPs, absolute errors and relative errors, checks tolerances, sorts errors into histograms, and writes reports.
This package is written in Blood only. It calls no C library and no Rust library.

## Install

Blood has no package registry. You add the package from its Git repository with `blood pkg add`.
Give the Git address, a tag or a full commit, and `--path blood/verify` (see `blood guide packages`):

```sh
blood pkg add https://github.com/ricemath/ricemath-verify.git --rev FULL_COMMIT_HASH --path blood/verify
```

Use `--tag NAME` instead of `--rev` when the repository has a tag for the release that you want.
`blood pkg add` takes one of `--tag`, `--branch` or `--rev` for a Git address.
Then run `blood pkg lock`. The package needs no access rights: its `caps` list is empty.
Use it with Blood 0.0.25.

## Example

This program is in `blood/example/main.blood`. It compares two numbers in ULPs, checks a tolerance, and shows an error.

```blood
namespace example

priv fn show() -> bool needs { std.sys.Stdio } fails { std.sys.IoError } {
    let expected: f64 = 1.0
    let got: f64 = 1.0000000000000002
    let ulps = ricemath_verify.ulp_distance(expected, got) ?? 0
    std.sys.Stdio.write_out("ulp distance: ${ulps}\n")?
    let tier = ricemath_verify.ulps(2)
    let ok = ricemath_verify.check(tier, expected, got) catch {
        ricemath_verify.Error.InvalidInput { name, reason } => { return false },
        ricemath_verify.Error.NoValue { reason } => { return false },
        ricemath_verify.Error.Format { line, reason } => { return false },
        ricemath_verify.Error.Io { reason } => { return false }
    }
    std.sys.Stdio.write_out("within 2 ulps: ${ok}\n")?
    let bad = ricemath_verify.abs_error(expected, std.f64.from_bits(0x7ff8000000000000)) catch {
        ricemath_verify.Error.InvalidInput { name, reason } => {
            std.sys.Stdio.write_out("error: input ${name} ${reason}\n")?
            return true
        },
        ricemath_verify.Error.NoValue { reason } => { return false },
        ricemath_verify.Error.Format { line, reason } => { return false },
        ricemath_verify.Error.Io { reason } => { return false }
    }
    std.sys.Stdio.write_out("unexpected ${bad}\n")?
    false
}

pub fn main() -> u8 needs { std.sys.Stdio } {
    let done = show() catch { std.sys.IoError => { return 1 } }
    if done { 0 } else { 1 }
}
```

Its output:

```text
ulp distance: 1
within 2 ulps: true
error: input got must be finite
```

## How to read an error

A function that can refuse its input has `fails { Error }` in its signature. `Error` has four kinds:

- `InvalidInput { name, reason }`: the input called `name` is not allowed, for example a NaN or infinite value. The example above shows this kind.
- `NoValue { reason }`: the result is not a finite value of the type.
- `Format { line, reason }`: a text or a table has a fault at line `line`.
- `Io { reason }`: a read or write failed.

Handle each kind with `catch`, as the example does.
Writing functions also fail with `WriteError`.

## Functions

Each function with a name that ends in `_f32` does the same work in f32, with each step rounded in f32.
The texts below are the same as in the function list of the other languages.

### abs_error

**In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

**Inputs:** `expected` and `got`: two finite floats of the same type.

**Result:** `|got - expected|`, in the same type, rounded once.

**It fails when:** `expected` or `got` is NaN or infinite (`InvalidInput`, name `expected` or `got`). The error is larger than the largest finite float (`NoValue`).

**In Blood:** `pub fn abs_error(expected: f64, got: f64) -> f64 fails { Error }`. The `_f32` twin rounds each step in f32.

### check

**In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

**Inputs:** `tolerance`: a `Tolerance`. `expected` and `got`: two floats of the same type. NaN and infinity are allowed.

**Result:** `true` when the case passes, else `false`. When a value is NaN or infinite, the answer is the result of `class_match`.

**It fails when:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`InvalidInput`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`InvalidInput`, name `expected`).

**In Blood:** `pub fn check(tolerance: Tolerance<f64>, expected: f64, got: f64) -> bool fails { Error }`. The `_f32` twin rounds each step in f32.

### class

**In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

**Inputs:** `x`: a float of type `f32` or `f64`. Any value is allowed.

**Result:** one of `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`.

**It fails when:** it never fails.

**In Blood:** `pub fn class(x: f64) -> Class`. The `_f32` twin rounds each step in f32.

### class_match

**In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

**Inputs:** `expected` and `got`: two floats of the same type. Any value is allowed.

**Result:** `true` or `false`. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.

**It fails when:** it never fails.

**In Blood:** `pub fn class_match(expected: f64, got: f64) -> bool`. The `_f32` twin rounds each step in f32.

### error_bin

**In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

**Inputs:** `bins`: the number of groups, from 3 to 66. `ulps`: the ULP distance, a whole number, or `None` when there is no distance.

**Result:** the group number from 0 to `bins - 1`. A distance of 0 goes in group 0. A distance of 1 goes in group 1, a distance of 2 or 3 in group 2, and so on. Large distances go in group `bins - 2`. `None` goes in group `bins - 1`.

**It fails when:** `bins` is below 3 or above 66 (`InvalidInput`, name `bins`).

**In Blood:** `pub fn error_bin(bins: u64, ulps: Option<u64>) -> u64 fails { Error }`. The `_f32` twin rounds each step in f32.

### first_passing

**In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

**Inputs:** `tiers`: a list of tolerances that is not empty. `expected` and `got`: two floats of the same type.

**Result:** the position of the first tier that passes (the first tier is 0), or `None` when no tier passes.

**It fails when:** the list is empty (`InvalidInput`, name `tiers`). A tier fails in `check`. The first such error is returned at once.

**In Blood:** `pub fn first_passing(tiers: [Tolerance<f64>], expected: f64, got: f64) -> Option<u64> fails { Error }`. The `_f32` twin rounds each step in f32.

### l2_norm

**In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

**Inputs:** `x`: a list of floats that is not empty. Each value must be finite. For a complex list, give the real and imaginary parts one after the other.

**Result:** the square root of the sum of the squares of the values, in the type of the list.

**It fails when:** the list is empty, or a value is NaN or infinite (`InvalidInput`, name `x`). The norm is too large for the type (`NoValue`).

**In Blood:** `pub fn l2_norm(x: [f64]) -> f64 fails { Error }`. The `_f32` twin rounds each step in f32.

### list

**In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

**Inputs:** `text`: the items with a separator between them. The text `-` is the empty list. `separator`: the character `,` or `;`.

**Result:** the items, one by one, as text.

**It fails when:** `separator` is not `,` or `;` (`InvalidInput`, name `separator`). An item is empty (`InvalidInput`, name `text`).

**In Blood:** `pub fn list(text: str, separator: u32) -> List fails { Error }`. The `_f32` twin rounds each step in f32.

### max_abs_error

**In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

**Inputs:** `expected`: the right values, finite and not empty. They may all be 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** a pair: the largest `|got_i - expected_i|` and the first position (from 0) where it occurs.

**It fails when:** `expected` is empty or not finite, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A difference is too large (`NoValue`).

**In Blood:** `pub fn max_abs_error(expected: [f64], got: [f64]) -> (f64, u64) fails { Error }`. The `_f32` twin rounds each step in f32.

### parse_expect

**In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

**Inputs:** `text`: one of `-` (no error), `NoValue`, `Io`, `InvalidInput:<name>` (the name has letters, digits and `_`) or `Format:<line>` (a whole number without a leading 0).

**Result:** the matching `Expect` value.

**It fails when:** the text is none of these forms (`InvalidInput`, name `text`).

**In Blood:** `pub fn parse_expect(text: str) -> Expect fails { Error }`. The `_f32` twin rounds each step in f32.

### parse_f32

**In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

**Inputs:** `text`: a number in the same forms as for `parse_f64`.

**Result:** the nearest `f32` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

**In Blood:** `pub fn parse_f32(text: str) -> f32 fails { Error }`. The `_f32` twin rounds each step in f32.

### parse_f64

**In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

**Inputs:** `text`: a number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. Upper and lower case are both allowed.

**Result:** the nearest `f64` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

**In Blood:** `pub fn parse_f64(text: str) -> f64 fails { Error }`. The `_f32` twin rounds each step in f32.

### parse_table

**In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

**Inputs:** `text`: the text of the table. Lines that start with `#` at the top are the header. The next line names the columns. The names must not be empty or repeated. Each later line is a record with the same number of fields. A `#` line after the column line is a comment.

**Result:** a `Table` that points into `text`. It gives the header lines, the columns and the records.

**It fails when:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`Format`, with the line number).

**In Blood:** `pub fn parse_table(text: str) -> Table fails { Error }`. The `_f32` twin rounds each step in f32.

### rel_error

**In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

**Inputs:** `expected` and `got`: two finite floats of the same type. `expected` must not be 0.

**Result:** `|got - expected| / |expected|`, in the same type.

**It fails when:** a value is NaN or infinite (`InvalidInput`, name `expected` or `got`). `expected` is 0 (`InvalidInput`, name `expected`). The result is too large (`NoValue`).

**In Blood:** `pub fn rel_error(expected: f64, got: f64) -> f64 fails { Error }`. The `_f32` twin rounds each step in f32.

### rel_l2_error

**In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the l2 norm of `got - expected` divided by the l2 norm of `expected`.

**It fails when:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A norm or the quotient is too large (`NoValue`).

**In Blood:** `pub fn rel_l2_error(expected: [f64], got: [f64]) -> f64 fails { Error }`. The `_f32` twin rounds each step in f32.

### rel_max_error

**In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the largest `|got_i - expected_i|` divided by the largest `|expected_i|`.

**It fails when:** the same input rules fail as for `rel_l2_error` (`InvalidInput`). A difference or the quotient is too large (`NoValue`).

**In Blood:** `pub fn rel_max_error(expected: [f64], got: [f64]) -> f64 fails { Error }`. The `_f32` twin rounds each step in f32.

### ulp_distance

**In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

**Inputs:** `a` and `b`: two floats of the same type (`f32` or `f64`). Any value is allowed, also NaN and infinity.

**Result:** the number of floats between `a` and `b`, as a whole number from 0 up. No result (`None`) when a value is NaN, or when exactly one value is infinite, or when the two infinities have opposite signs. The values +0 and -0 count as the same number.

**It fails when:** it never fails. It gives no result in the cases above.

**In Blood:** `pub fn ulp_distance(a: f64, b: f64) -> Option<u64>`. The `_f32` twin rounds each step in f32.

### ulp_error

**In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

**Inputs:** `oracle`: the exact answer, as `f64`. It must be finite and not larger than the largest value of the type of `got`. `got`: the result to check, `f32` or `f64`. It must be finite.

**Result:** `|got - oracle|` divided by the size of one step of the type at `|oracle|`, as `f64`.

**It fails when:** `oracle` is NaN, infinite or too large for the type (`InvalidInput`, name `oracle`). `got` is NaN or infinite (`InvalidInput`, name `got`). The result is too large for `f64` (`NoValue`).

**In Blood:** `pub fn ulp_error(oracle: f64, got: f64) -> f64 fails { Error }`. The `_f32` twin rounds each step in f32.

### ulp_size

**In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

**Inputs:** `x`: a float of type `f32` or `f64`. It must be finite (not NaN, not infinity). The sign does not change the result.

**Result:** the distance from `|x|` to the next larger float, in the type of `x`. At 0 it is the smallest positive float.

**It fails when:** `x` is NaN or infinite (`InvalidInput`, name `x`).

**In Blood:** `pub fn ulp_size(x: f64) -> f64 fails { Error }`. The `_f32` twin rounds each step in f32.

### write_markdown

**In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

**Inputs:** `w`: where to write the text. `title`: the name of the table. `score`: the score to write.

**Result:** a Markdown table with the cases, the passes of each tier, the fails, the worst errors and the histogram.

**It fails when:** the writer `w` gives an error.

**In Blood:** `pub fn write_markdown<W: Write>(mut w: W, title: str, score: Score) fails { WriteError }`. The `_f32` twin rounds each step in f32.

### write_repr_f64

**In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

**Inputs:** `w`: where to write the text. `x`: any `f64`.

**Result:** text in the form of Python `repr`, for example `0.1`, `100.0`, `1e-05`, `nan` or `-inf`.

**It fails when:** the writer `w` gives an error.

**In Blood:** `pub fn write_repr_f64<W: Write>(mut w: W, x: f64) fails { WriteError }`. The `_f32` twin rounds each step in f32.

### write_summary

**In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

**Inputs:** `w`: where to write the text (anything that takes text). `score`: the score to write.

**Result:** the line has the counts, the worst errors and the histogram, with `;` between the parts.

**It fails when:** the writer `w` gives an error.

**In Blood:** `pub fn write_summary<W: Write>(mut w: W, score: Score) fails { WriteError }`. The `_f32` twin rounds each step in f32.

### x_bin

**In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

**Inputs:** `axis`: `Linear { lo, hi }` or `Log10 { lo, hi }`. `lo` and `hi` are finite, and `hi` is larger than `lo`. For `Linear`, `hi - lo` is finite. For `Log10`, `lo` is larger than 0. `bins`: the number of groups, from 1 to 65536. `x`: the input value, any `f64`.

**Result:** `Bin(i)` with `i` from 0 to `bins - 1`, or `Under` (below `lo`), `Over` (above `hi`) or `Nan`. The value `hi` goes in the last bin.

**It fails when:** `lo`, `hi` or `bins` is outside its range (`InvalidInput`, name `lo`, `hi` or `bins`).

**In Blood:** `pub fn x_bin(axis: Axis, bins: u64, x: f64) -> XBin fails { Error }`. The `_f32` twin rounds each step in f32.

## Other names

The package also has these types and functions, which have no own section here: `Tolerance`, `abs_rel`, `ulps`, `Score`, `ScoreF32`, `Histogram`, `Axis`, `XBin`, `Table`, `Record`, `Records`, `List`, `Expect`, `Class`, the batch functions (`abs_error_batch`, `rel_error_batch`, `ulp_error_batch`, `signed_ulp_error_batch`, `ulp_size_batch`), `growth_fit`, `max_ulp_error`, `signed_ulp_error`, `merge_histograms`, `histogram_total`, `error_quantile` and `write_markdown_f32`.
Run `blood map 'ricemath_verify.*' --docs` to see them all.

Not in this language: read_file (it reads a file through the file capability; the Blood library takes its text as an argument), x_bin_ratio, growth_fit_ratio, abs_error_ratio, check_ratio, class_match_ratio, first_passing_ratio, l1_norm_ratio, l2_norm_ratio, max_abs_error_ratio, max_ulp_distance_ratio, max_ulp_error_ratio, min_abs_ratio, min_rel_ratio, rel_error_ratio, rel_l1_error_ratio, rel_l2_error_ratio, rel_max_error_ratio, signed_ulp_error_ratio, ulp_distance_ratio, ulp_error_ratio, ulp_size_ratio

The number forms with the endings `_ratio`, `_i64`, `_u` and `_propagate` need the shared number types as a Blood package, which does not exist yet.
The line that starts with `Not in this language:` is checked by the gate against the public functions of the Rust library.

## Known faults of the compiler

`blood/COMPILER-BUGS.md` lists the faults of the Blood compiler that this package works around.

## Release notes

- First Blood release: the package `ricemath_verify` in `blood/verify` with a tested example.

## Source

The source is in [the folder blood/](https://github.com/ricemath/ricemath-verify/tree/main/blood).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
