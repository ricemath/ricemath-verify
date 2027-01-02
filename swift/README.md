# ricemath-verify for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

This package checks a floating-point result against a known value. It measures absolute error, relative error and ULP error. It checks a tolerance, scores a list of cases and writes a report. The arithmetic runs in the C library.

This page is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

Build the C library with cargo. Then use a path dependency on the `swift/` folder of this repository. Point the linker at the folder that holds `libricemath_verify_capi.so`.

```sh
cargo build --offline --locked --release -p ricemath-verify-capi
swift run --package-path swift -Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release" RiceMathVerifyExample
```

In your package manifest, depend on the folder by path:

```text
dependencies: [
    .package(path: "swift")
]
```

The product name is `RiceMathVerify`. Pass the same `-Xlinker -L` and `-Xlinker -rpath` flags when you build your program.

## Example

Save this complete program as `Example.swift` in an executable target that depends on `RiceMathVerify`:

```swift
import RiceMathVerify

let absolute = try RiceMathVerify.absError(expected: 1.0, got: 1.5)
print("absolute error: \(absolute)")
let steps = try RiceMathVerify.ulpDistance(1.0, 1.0.nextUp)
print("ULP steps: \(steps!)")
do {
    _ = try RiceMathVerify.relError(expected: 0.0, got: 1.0)
} catch let error as VerifyError {
    print("\(error.kind.name): \(error.field)")
}
```

Output:

```text
absolute error: 0.5
ULP steps: 1
INVALID_INPUT: expected
```

## Errors and data

A failed call throws `VerifyError`. `kind` is one of `ok`, `invalidInput`, `noValue`, `format`, `io`, `nullPointer`, `panic` and `unknownError`. `kind.name` is the short text, for example `INVALID_INPUT`. `field` names the bad argument. `reason` says why. For a format error, `index` is the line number. `code` holds the full C code. `setBits` holds the presence bits of the numeric detail.

A result with parts is a struct. `maxAbsError(expected:got:)` returns `value` and `index`. Read them as `result.value` and `result.index`. A distance that can be absent is `UInt64?`. `nil` means that the C result is absent. `ulpDistance` of a NaN is `nil`.

A tolerance is `RiceMathVerify.absRel(abs:rel:)` or `RiceMathVerify.ulps(_:)`. The `Float` forms are `absRelF32(abs:rel:)` and `ulpsF32(_:)`. An axis is `linearAxis(lo:hi:)` or `log10Axis(lo:hi:)`. A score takes exactly three tiers, an axis and a list of cases.

This library has no call that returns a value with a standard deviation and a note.

A writer is a function `([UInt8]) -> Int32`. Return 0 when the write succeeds. Any other code makes the call fail.

## Pending table batch calls

These C calls have no wrapper in this package yet. Use the scalar calls for now.
Their buffer wrappers remain open work in `not-in-this-package.tsv`.

- `rm_verify_abs_error_batch`
- `rm_verify_rel_error_batch`
- `rm_verify_signed_ulp_error_batch`
- `rm_verify_ulp_error_batch`
- `rm_verify_ulp_size_batch`

## Functions

### abs_error

**In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

**Inputs:** `expected` and `got`: two finite floats of the same type.

**Result:** `|got - expected|`, in the same type, rounded once.

**It fails when:** `expected` or `got` is NaN or infinite (`InvalidInput`, name `expected` or `got`). The error is larger than the largest finite float (`NoValue`).

Swift call: `absError(expected:got:)` for `Double` and `Float`.

### check

**In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

**Inputs:** `tolerance`: a `Tolerance`. `expected` and `got`: two floats of the same type. NaN and infinity are allowed.

**Result:** `true` when the case passes, else `false`. When a value is NaN or infinite, the answer is the result of `class_match`.

**It fails when:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`InvalidInput`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`InvalidInput`, name `expected`).

Swift call: `check(_:expected:got:)` for `Double` and `Float`.

### class

**In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

**Inputs:** `x`: a float of type `f32` or `f64`. Any value is allowed.

**Result:** one of `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`.

**It fails when:** it never fails.

Swift call: `classify(_:)` for `Double` and `Float`.

### class_match

**In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

**Inputs:** `expected` and `got`: two floats of the same type. Any value is allowed.

**Result:** `true` or `false`. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.

**It fails when:** it never fails.

Swift call: `classMatch(expected:got:)` for `Double` and `Float`.

### error_bin

**In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

**Inputs:** `bins`: the number of groups, from 3 to 66. `ulps`: the ULP distance, a whole number, or `None` when there is no distance.

**Result:** the group number from 0 to `bins - 1`. A distance of 0 goes in group 0. A distance of 1 goes in group 1, a distance of 2 or 3 in group 2, and so on. Large distances go in group `bins - 2`. `None` goes in group `bins - 1`.

**It fails when:** `bins` is below 3 or above 66 (`InvalidInput`, name `bins`).

Swift call: `errorBin(bins:ulps:)` and `errorBinF32(bins:ulps:)`.

### first_passing

**In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

**Inputs:** `tiers`: a list of tolerances that is not empty. `expected` and `got`: two floats of the same type.

**Result:** the position of the first tier that passes (the first tier is 0), or `None` when no tier passes.

**It fails when:** the list is empty (`InvalidInput`, name `tiers`). A tier fails in `check`. The first such error is returned at once.

Swift call: `firstPassing(_:expected:got:)` for `Double` and `Float`.

### l2_norm

**In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

**Inputs:** `x`: a list of floats that is not empty. Each value must be finite. For a complex list, give the real and imaginary parts one after the other.

**Result:** the square root of the sum of the squares of the values, in the type of the list.

**It fails when:** the list is empty, or a value is NaN or infinite (`InvalidInput`, name `x`). The norm is too large for the type (`NoValue`).

Swift call: `l2Norm(_:)` for `Double` and `Float`.

### list

**In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

**Inputs:** `text`: the items with a separator between them. The text `-` is the empty list. `separator`: the character `,` or `;`.

**Result:** the items, one by one, as text.

**It fails when:** `separator` is not `,` or `;` (`InvalidInput`, name `separator`). An item is empty (`InvalidInput`, name `text`).

Swift call: `list(_:separator:)` and `listF32(_:separator:)`.

### max_abs_error

**In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

**Inputs:** `expected`: the right values, finite and not empty. They may all be 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** a pair: the largest `|got_i - expected_i|` and the first position (from 0) where it occurs.

**It fails when:** `expected` is empty or not finite, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A difference is too large (`NoValue`).

Swift call: `maxAbsError(expected:got:)` for `Double` and `Float`.

### parse_expect

**In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

**Inputs:** `text`: one of `-` (no error), `NoValue`, `Io`, `InvalidInput:<name>` (the name has letters, digits and `_`) or `Format:<line>` (a whole number without a leading 0).

**Result:** the matching `Expect` value.

**It fails when:** the text is none of these forms (`InvalidInput`, name `text`).

Swift call: `parseExpect(_:)` and `parseExpectF32(_:)`.

### parse_f32

**In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

**Inputs:** `text`: a number in the same forms as for `parse_f64`.

**Result:** the nearest `f32` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

Swift call: `parseF32(_:)`.

### parse_f64

**In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

**Inputs:** `text`: a number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. Upper and lower case are both allowed.

**Result:** the nearest `f64` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

Swift call: `parseF64(_:)`.

### parse_table

**In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

**Inputs:** `text`: the text of the table. Lines that start with `#` at the top are the header. The next line names the columns. The names must not be empty or repeated. Each later line is a record with the same number of fields. A `#` line after the column line is a comment.

**Result:** a `Table` that points into `text`. It gives the header lines, the columns and the records.

**It fails when:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`Format`, with the line number).

Swift call: `parseTable(_:)` and `parseTableF32(_:)`.

### read_file

**In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

**Inputs:** `path`: the path of the file. The file must be UTF-8 text.

**Result:** the text of the file.

**It fails when:** the file cannot be read or is not UTF-8 text (`Io`).

Swift call: `readFile(_:)` and `readFileF32(_:)`.

### rel_error

**In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

**Inputs:** `expected` and `got`: two finite floats of the same type. `expected` must not be 0.

**Result:** `|got - expected| / |expected|`, in the same type.

**It fails when:** a value is NaN or infinite (`InvalidInput`, name `expected` or `got`). `expected` is 0 (`InvalidInput`, name `expected`). The result is too large (`NoValue`).

Swift call: `relError(expected:got:)` for `Double` and `Float`.

### rel_l2_error

**In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the l2 norm of `got - expected` divided by the l2 norm of `expected`.

**It fails when:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A norm or the quotient is too large (`NoValue`).

Swift call: `relL2Error(expected:got:)` for `Double` and `Float`.

### rel_max_error

**In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the largest `|got_i - expected_i|` divided by the largest `|expected_i|`.

**It fails when:** the same input rules fail as for `rel_l2_error` (`InvalidInput`). A difference or the quotient is too large (`NoValue`).

Swift call: `relMaxError(expected:got:)` for `Double` and `Float`.

### ulp_distance

**In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

**Inputs:** `a` and `b`: two floats of the same type (`f32` or `f64`). Any value is allowed, also NaN and infinity.

**Result:** the number of floats between `a` and `b`, as a whole number from 0 up. No result (`None`) when a value is NaN, or when exactly one value is infinite, or when the two infinities have opposite signs. The values +0 and -0 count as the same number.

**It fails when:** it never fails. It gives no result in the cases above.

Swift call: `ulpDistance(_:_:)` for `Double` and `Float`.

### ulp_error

**In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

**Inputs:** `oracle`: the exact answer, as `f64`. It must be finite and not larger than the largest value of the type of `got`. `got`: the result to check, `f32` or `f64`. It must be finite.

**Result:** `|got - oracle|` divided by the size of one step of the type at `|oracle|`, as `f64`.

**It fails when:** `oracle` is NaN, infinite or too large for the type (`InvalidInput`, name `oracle`). `got` is NaN or infinite (`InvalidInput`, name `got`). The result is too large for `f64` (`NoValue`).

Swift call: `ulpError(oracle:got:)` for `Double` and `Float`.

### ulp_size

**In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

**Inputs:** `x`: a float of type `f32` or `f64`. It must be finite (not NaN, not infinity). The sign does not change the result.

**Result:** the distance from `|x|` to the next larger float, in the type of `x`. At 0 it is the smallest positive float.

**It fails when:** `x` is NaN or infinite (`InvalidInput`, name `x`).

Swift call: `ulpSize(_:)` for `Double` and `Float`.

### write_markdown

**In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

**Inputs:** `w`: where to write the text. `title`: the name of the table. `score`: the score to write.

**Result:** a Markdown table with the cases, the passes of each tier, the fails, the worst errors and the histogram.

**It fails when:** the writer `w` gives an error.

Swift call: `writeMarkdown(title:score:writer:)` for `Double` and `Float`.

### write_repr_f64

**In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

**Inputs:** `w`: where to write the text. `x`: any `f64`.

**Result:** text in the form of Python `repr`, for example `0.1`, `100.0`, `1e-05`, `nan` or `-inf`.

**It fails when:** the writer `w` gives an error.

Swift call: `writeRepr(_:writer:)` for `Double` and `Float`.

### write_summary

**In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

**Inputs:** `w`: where to write the text (anything that takes text). `score`: the score to write.

**Result:** the line has the counts, the worst errors and the histogram, with `;` between the parts.

**It fails when:** the writer `w` gives an error.

Swift call: `writeSummary(_:writer:)` for `Double` and `Float`.

### x_bin

**In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

**Inputs:** `axis`: `Linear { lo, hi }` or `Log10 { lo, hi }`. `lo` and `hi` are finite, and `hi` is larger than `lo`. For `Linear`, `hi - lo` is finite. For `Log10`, `lo` is larger than 0. `bins`: the number of groups, from 1 to 65536. `x`: the input value, any `f64`.

**Result:** `Bin(i)` with `i` from 0 to `bins - 1`, or `Under` (below `lo`), `Over` (above `hi`) or `Nan`. The value `hi` goes in the last bin.

**It fails when:** `lo`, `hi` or `bins` is outside its range (`InvalidInput`, name `lo`, `hi` or `bins`).

Swift call: `xBin(_:bins:x:)` and `xBinF32(_:bins:x:)`.

## Calls

Each line is one call. The `Float` form and the `Double` form share the line. A form that can return no value shares that line too. Inputs name the unit. The result names the unit.

| Swift call | C functions | Inputs | Result |
|---|---|---|---|
| `classify(x)` | `rm_verify_class` `rm_verify_class_f32` | `x`: number, input unit | class tag 0 to 8, no unit |
| `classMatch(expected:got:)` | `rm_verify_class_match` `rm_verify_class_match_f32` | two numbers, input unit | `Bool`, no unit |
| `absError(expected:got:)` | `rm_verify_abs_error` `rm_verify_abs_error_f32` | two numbers, input unit | error, input unit |
| `relError(expected:got:)` | `rm_verify_rel_error` `rm_verify_rel_error_f32` | two numbers, input unit | ratio, no unit |
| `ulpDistance(_:_:)` | `rm_verify_ulp_distance` `rm_verify_ulp_distance_f32` | two numbers, input unit | whole ULPs, or no result |
| `ulpSize(_:)` | `rm_verify_ulp_size` `rm_verify_ulp_size_f32` | `x`, input unit | one ULP, input unit |
| `parseF64(_:)` and `parseF32(_:)` | `rm_verify_parse_f64` `rm_verify_parse_f32` | text | `Double` or `Float` |
| `ulpError(oracle:got:)` | `rm_verify_ulp_error` `rm_verify_ulp_error_f32` | `oracle` `Double`, `got` `Double` or `Float`, input unit | error in ULPs, no unit |
| `signedUlpError(oracle:got:)` | `rm_verify_signed_ulp_error` `rm_verify_signed_ulp_error_f32` | `oracle` `Double`, `got` `Double` or `Float`, input unit | signed error in ULPs, no unit |
| `maxUlpError(oracle:got:)` | `rm_verify_max_ulp_error` `rm_verify_max_ulp_error_f32` | `oracle` `[Double]`, `got` `[Double]` or `[Float]`, input unit | `value` in ULPs and `index` |
| `parseExpect(_:)` and `parseExpectF32(_:)` | `rm_verify_parse_expect` `rm_verify_parse_expect_f32` | text | `Expect` |
| `list(_:separator:)` and `listF32(_:separator:)` | `rm_verify_list` `rm_verify_list_f32` | text and a separator scalar | list of text |
| `writeRepr(_:writer:)` | `rm_verify_write_repr_f64` `rm_verify_write_repr_f32` | `Double` or `Float`, writer | byte count |
| `xBin(_:bins:x:)` and `xBinF32(_:bins:x:)` | `rm_verify_x_bin` `rm_verify_x_bin_f32` | axis, bin count, coordinate | `XBin` |
| `errorBin(bins:ulps:)` and `errorBinF32(bins:ulps:)` | `rm_verify_error_bin` `rm_verify_error_bin_f32` | bin count, ULP count or none | bin number, no unit |
| `mergeHistograms(...)` and `mergeHistogramsF32(...)` | `rm_verify_merge_histograms` `rm_verify_merge_histograms_f32` | two axes and two case lists | 35 counts |
| `histogramTotal(...)` and `histogramTotalF32(...)` | `rm_verify_histogram_total` `rm_verify_histogram_total_f32` | axis and cases | count |
| `errorQuantile(...)` and `errorQuantileF32(...)` | `rm_verify_error_quantile` `rm_verify_error_quantile_f32` | axis, cases, fraction `num`/`den` | error bin, or no result |
| `parseTable(_:)` and `parseTableF32(_:)` | `rm_verify_parse_table` `rm_verify_parse_table_f32` | text | `Table` counts |
| `readFile(_:)` and `readFileF32(_:)` | `rm_verify_read_file` `rm_verify_read_file_f32` | file path | text |
| `check(_:expected:got:)` | `rm_verify_check` `rm_verify_check_f32` | tolerance and two numbers, input unit | `Bool` |
| `firstPassing(_:expected:got:)` | `rm_verify_first_passing` `rm_verify_first_passing_f32` | tiers and two numbers, input unit | `Tier` |
| `minAbs(expected:got:)` | `rm_verify_min_abs` `rm_verify_min_abs_f32` | two numbers, input unit | least absolute bound, input unit |
| `minRel(expected:got:)` | `rm_verify_min_rel` `rm_verify_min_rel_f32` | two numbers, input unit | least relative bound, no unit |
| `growthFit(sizes:errors:)` | `rm_verify_growth_fit` `rm_verify_growth_fit_f32` | two positive lists, no unit | `exponent` and `intercept`, no unit |
| `writeSummary(_:writer:)` | `rm_verify_write_summary` `rm_verify_write_summary_f32` | a `Score` or `ScoreF32`, writer | byte count |
| `writeMarkdown(title:score:writer:)` | `rm_verify_write_markdown` `rm_verify_write_markdown_f32` | title, a `Score` or `ScoreF32`, writer | byte count |
| `l2Norm(_:)` | `rm_verify_l2_norm` `rm_verify_l2_norm_f32` | list of numbers, input unit | norm, input unit |
| `l1Norm(_:)` | `rm_verify_l1_norm` `rm_verify_l1_norm_f32` | list of numbers, input unit | sum of magnitudes, input unit |
| `relL2Error(expected:got:)` | `rm_verify_rel_l2_error` `rm_verify_rel_l2_error_f32` | two lists, input unit | ratio, no unit |
| `relMaxError(expected:got:)` | `rm_verify_rel_max_error` `rm_verify_rel_max_error_f32` | two lists, input unit | ratio, no unit |
| `maxAbsError(expected:got:)` | `rm_verify_max_abs_error` `rm_verify_max_abs_error_f32` | two lists, input unit | `value` in input unit and `index` |
| `relL1Error(expected:got:)` | `rm_verify_rel_l1_error` `rm_verify_rel_l1_error_f32` | two lists, input unit | ratio, no unit |
| `maxUlpDistance(expected:got:)` | `rm_verify_max_ulp_distance` `rm_verify_max_ulp_distance_f32` | two lists, input unit | `value` in whole ULPs and `index` |
| `errorKind(_:)` | `rm_verify_error_kind` | C error code | `Kind` |
| `errorKindName(_:)` | `rm_verify_error_kind_name` | C error code | text |
| `version()` | `rm_verify_version` | none | text |

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Numeric forms reserved for a separate language task:

- `rm_verify_ulp_error_ratio`: the forms of this language come with its own task.
- `rm_verify_ulp_error_i64`: the forms of this language come with its own task.
- `rm_verify_signed_ulp_error_ratio`: the forms of this language come with its own task.
- `rm_verify_signed_ulp_error_i64`: the forms of this language come with its own task.
- `rm_verify_class_match_ratio`: the forms of this language come with its own task.
- `rm_verify_class_match_i64`: the forms of this language come with its own task.
- `rm_verify_abs_error_ratio`: the forms of this language come with its own task.
- `rm_verify_abs_error_i64`: the forms of this language come with its own task.
- `rm_verify_rel_error_ratio`: the forms of this language come with its own task.
- `rm_verify_rel_error_i64`: the forms of this language come with its own task.
- `rm_verify_min_abs_ratio`: the forms of this language come with its own task.
- `rm_verify_min_abs_i64`: the forms of this language come with its own task.
- `rm_verify_min_rel_ratio`: the forms of this language come with its own task.
- `rm_verify_min_rel_i64`: the forms of this language come with its own task.
- `rm_verify_ulp_distance_ratio`: the forms of this language come with its own task.
- `rm_verify_ulp_distance_i64`: the forms of this language come with its own task.
- `rm_verify_ulp_size_ratio`: the forms of this language come with its own task.
- `rm_verify_ulp_size_i64`: the forms of this language come with its own task.
