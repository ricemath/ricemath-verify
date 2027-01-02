# ricemath-verify for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)
Check floating-point answers against known values. Measure absolute, relative and ULP errors.
Compare tolerances, score lists of numbers and write reports. The arithmetic runs in the C library.
PHP calls it with the FFI extension. No other PHP package is needed.

## Install

Use PHP 8.2 or later with the `ffi` extension, and the matching 64-bit C library.
The native file is `libricemath_verify_capi.so` on Linux, `libricemath_verify_capi.dylib` on macOS,
or `ricemath_verify_capi.dll` on Windows.
This package is not on Packagist. Copy the `php/` folder of the source distribution into your project
and build the C library with cargo:

```sh
cargo build --release --offline --locked -p ricemath-verify-capi
mkdir -p php/lib
cp target/release/libricemath_verify_capi.so php/lib/
```

Then add a Composer path repository to the `composer.json` of your project. The `url` is the path of
the copied `php/` folder:

```json
{
    "repositories": [{"type": "path", "url": "vendor-src/ricemath-verify/php"}],
    "require": {"ricemath/verify": "*"}
}
```

Run `composer update ricemath/verify`. Composer then makes `vendor/autoload.php`.
The package has no other Composer dependency.

The loader looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_VERIFY_LIB`.
2. The folder `php/lib/` of the package.
3. The system search of the operating system (the library path).

If no place works, `VerifyException` has the kind `Load` and its message names each place that was tried.

### The ffi.enable setting

PHP allows FFI only when the setting `ffi.enable` allows it. The default value `preload` allows FFI
only in a script that is loaded by `opcache.preload`. For the command line, run
`php -d ffi.enable=1 script.php`. For a web server, do one of these:

- Set `ffi.enable=1` in `php.ini`. Then every script of that server can use FFI. Use this only when
  no untrusted PHP code runs on the server.
- Keep the default `ffi.enable=preload` and set `opcache.preload` to a script that loads
  `vendor/autoload.php` and then calls `RiceMath\Verify\Library::ffi()`. The library stays loaded for
  all requests of the worker. Preloading needs a restart of the server after each change of the package.

Source and updates: [PHP package](https://github.com/ricemath/ricemath-verify/tree/main/php).

## Example

Save this complete program as `example.php` in your project, next to `vendor/`:

```php
<?php

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Verify\Verify;
use RiceMath\Verify\VerifyException;

echo 'absolute error: ', Verify::absError(1.0, 1.5), "\n";
echo 'ULP steps: ', Verify::ulpDistance(1.0, 1.0000000000000002), "\n";
try {
    Verify::relError(0.0, 1.0);
} catch (VerifyException $error) {
    echo $error->kind->name, ': ', $error->field, "\n";
}
```

```sh
RICEMATH_VERIFY_LIB=/full/path/libricemath_verify_capi.so php -d ffi.enable=1 example.php
```

Output:

```text
absolute error: 0.5
ULP steps: 1
InvalidInput: expected
```

## Errors and data

A failed call throws `RiceMath\Verify\VerifyException`. It has these read-only fields:

- `kind`: an `ErrorKind` value: `Ok`, `InvalidInput`, `NoValue`, `Format`, `Io`, `NullPointer`, `Panic`,
  `UnknownError`, or `Load` (the C library did not load).
- `field`: the name of the bad argument, for example `expected`. It is an empty string when no argument is named.
- `reason`: the reason in words.
- `fullCode`: the full C code. The low 8 bits are the kind. The upper bits are the one-based position of the bad argument.
- `set`: presence bits for the numbers below: 1 for `expected`, 2 for `found`, 4 for `index`,
  8 for `expectedValue` and 16 for `foundValue`. A number that is not set is 0.
- `expected`, `found`, `index`, `expectedValue`, `foundValue`: the numbers. For a `Format` error, `index` is the line number.

To read an error, look at `kind` first, then at `field` and `reason`. A method never returns a status number.

A call returns a PHP `float` or `int`, or a read-only object: `Tier` (`value`, `present`),
`UlpMaximum`, `AbsMaximum` and `DistanceMaximum` (`value` and the first zero-based `index`), `Growth`
(`exponent`, `intercept`), `Table` (`columns`, `header`, `records`), `Expect` (`kind`, `name`, `line`) and
`XBin` (`kind`: 0 bin, 1 under, 2 over, 3 NaN; and `index`). Inputs are `Tolerance` (`kind` 0 for absolute and
relative limits, `kind` 1 for ULPs; use `Tolerance::absRel($abs, $rel)` or `Tolerance::ulps($count)`),
`Axis` (`kind` 0 linear, 1 log10; `lo`, `hi`), `HistCase`, `ScoreCase` and `Score` (exactly three tolerances,
an axis kind, the axis ends and the cases).

A name that ends in `F32` calls the C function for the 32-bit float. PHP floats have 64 bits, so a value is
rounded to the nearest 32-bit float before the call. A 64-bit unsigned count (a ULP distance) is a PHP `int` with
the same 64 bits. For a count above 2^63 - 1, print it with `sprintf('%u', $count)`.
A writer is a PHP callable that gets each part of the text as a string. If it throws, the C writer stops
and the same exception is thrown from the call. Parts that were written before can already be output.
Do not change an input list during a call.

## Standard deviation and its note

No call of this library returns a standard deviation or a note about one. A result is the value of the
function and, for a list function, the first index of the largest error. Nothing else needs to be read.

## Pending table batch calls

These C calls have no wrapper in this package yet. Use the scalar calls for now.
Their buffer wrappers remain open work in `not-in-this-package.tsv`.

- `rm_verify_abs_error_batch`
- `rm_verify_rel_error_batch`
- `rm_verify_signed_ulp_error_batch`
- `rm_verify_ulp_error_batch`
- `rm_verify_ulp_size_batch`

## Functions

Each section below tells what the function does. The PHP call is in the table at the end of this page.

### abs_error

**In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

**Inputs:** `expected` and `got`: two finite floats of the same type.

**Result:** `|got - expected|`, in the same type, rounded once.

**It fails when:** `expected` or `got` is NaN or infinite (`InvalidInput`, name `expected` or `got`). The error is larger than the largest finite float (`NoValue`).

### check

**In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

**Inputs:** `tolerance`: a `Tolerance`. `expected` and `got`: two floats of the same type. NaN and infinity are allowed.

**Result:** `true` when the case passes, else `false`. When a value is NaN or infinite, the answer is the result of `class_match`.

**It fails when:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`InvalidInput`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`InvalidInput`, name `expected`).

### class

**In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

**Inputs:** `x`: a float of type `f32` or `f64`. Any value is allowed.

**Result:** one of `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`.

**It fails when:** it never fails.

### class_match

**In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

**Inputs:** `expected` and `got`: two floats of the same type. Any value is allowed.

**Result:** `true` or `false`. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.

**It fails when:** it never fails.

### error_bin

**In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

**Inputs:** `bins`: the number of groups, from 3 to 66. `ulps`: the ULP distance, a whole number, or `None` when there is no distance.

**Result:** the group number from 0 to `bins - 1`. A distance of 0 goes in group 0. A distance of 1 goes in group 1, a distance of 2 or 3 in group 2, and so on. Large distances go in group `bins - 2`. `None` goes in group `bins - 1`.

**It fails when:** `bins` is below 3 or above 66 (`InvalidInput`, name `bins`).

### first_passing

**In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

**Inputs:** `tiers`: a list of tolerances that is not empty. `expected` and `got`: two floats of the same type.

**Result:** a `Tier` with `value` and `present`. When `present` is true, `value` is the zero-based position of the first passing tier. Otherwise no tier passed.

**It fails when:** the list is empty (`InvalidInput`, name `tiers`). A tier fails in `check`. The first such error is returned at once.

### l2_norm

**In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

**Inputs:** `x`: a list of floats that is not empty. Each value must be finite. For a complex list, give the real and imaginary parts one after the other.

**Result:** the square root of the sum of the squares of the values, in the type of the list.

**It fails when:** the list is empty, or a value is NaN or infinite (`InvalidInput`, name `x`). The norm is too large for the type (`NoValue`).

### list

**In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

**Inputs:** `text`: the items with a separator between them. The text `-` is the empty list. `separator`: the character `,` or `;`.

**Result:** the items, one by one, as text.

**It fails when:** `separator` is not `,` or `;` (`InvalidInput`, name `separator`). An item is empty (`InvalidInput`, name `text`).

### max_abs_error

**In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

**Inputs:** `expected`: the right values, finite and not empty. They may all be 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** an `AbsMaximum` with `value` and `index`: the largest `|got_i - expected_i|` in input units and its first zero-based position.

**It fails when:** `expected` is empty or not finite, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A difference is too large (`NoValue`).

### parse_expect

**In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

**Inputs:** `text`: one of `-` (no error), `NoValue`, `Io`, `InvalidInput:<name>` (the name has letters, digits and `_`) or `Format:<line>` (a whole number without a leading 0).

**Result:** the matching `Expect` value.

**It fails when:** the text is none of these forms (`InvalidInput`, name `text`).

### parse_f32

**In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

**Inputs:** `text`: a number in the same forms as for `parse_f64`.

**Result:** the nearest `f32` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

### parse_f64

**In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

**Inputs:** `text`: a number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. Upper and lower case are both allowed.

**Result:** the nearest `f64` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

### parse_table

**In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

**Inputs:** `text`: the text of the table. Lines that start with `#` at the top are the header. The next line names the columns. The names must not be empty or repeated. Each later line is a record with the same number of fields. A `#` line after the column line is a comment.

**Result:** a `Table` with `columns`, `header` and `records`. These are counts.

**It fails when:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`Format`, with the line number).

### read_file

**In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

**Inputs:** `path`: the path of the file. The file must be UTF-8 text.

**Result:** the text of the file.

**It fails when:** the file cannot be read or is not UTF-8 text (`Io`).

### rel_error

**In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

**Inputs:** `expected` and `got`: two finite floats of the same type. `expected` must not be 0.

**Result:** `|got - expected| / |expected|`, in the same type.

**It fails when:** a value is NaN or infinite (`InvalidInput`, name `expected` or `got`). `expected` is 0 (`InvalidInput`, name `expected`). The result is too large (`NoValue`).

### rel_l2_error

**In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the l2 norm of `got - expected` divided by the l2 norm of `expected`.

**It fails when:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A norm or the quotient is too large (`NoValue`).

### rel_max_error

**In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the largest `|got_i - expected_i|` divided by the largest `|expected_i|`.

**It fails when:** the same input rules fail as for `rel_l2_error` (`InvalidInput`). A difference or the quotient is too large (`NoValue`).

### ulp_distance

**In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

**Inputs:** `a` and `b`: two floats of the same type (`f32` or `f64`). Any value is allowed, also NaN and infinity.

**Result:** the number of floats between `a` and `b`, as a whole number from 0 up. No result (`null`) when a value is NaN, or when exactly one value is infinite, or when the two infinities have opposite signs. The values +0 and -0 count as the same number.

**It fails when:** it never fails. It gives no result in the cases above.

### ulp_error

**In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

**Inputs:** `oracle`: the exact answer, as `f64`. It must be finite and not larger than the largest value of the type of `got`. `got`: the result to check, `f32` or `f64`. It must be finite.

**Result:** `|got - oracle|` divided by the size of one step of the type at `|oracle|`, as `f64`.

**It fails when:** `oracle` is NaN, infinite or too large for the type (`InvalidInput`, name `oracle`). `got` is NaN or infinite (`InvalidInput`, name `got`). The result is too large for `f64` (`NoValue`).

### ulp_size

**In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

**Inputs:** `x`: a float of type `f32` or `f64`. It must be finite (not NaN, not infinity). The sign does not change the result.

**Result:** the distance from `|x|` to the next larger float, in the type of `x`. At 0 it is the smallest positive float.

**It fails when:** `x` is NaN or infinite (`InvalidInput`, name `x`).

### write_markdown

**In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

**Inputs:** `w`: where to write the text. `title`: the name of the table. `score`: the score to write.

**Result:** a Markdown table with the cases, the passes of each tier, the fails, the worst errors and the histogram.

**It fails when:** the writer `w` gives an error.

### write_repr_f64

**In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

**Inputs:** `w`: where to write the text. `x`: any `f64`.

**Result:** text in the form of Python `repr`, for example `0.1`, `100.0`, `1e-05`, `nan` or `-inf`.

**It fails when:** the writer `w` gives an error.

### write_summary

**In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

**Inputs:** `w`: where to write the text (anything that takes text). `score`: the score to write.

**Result:** the line has the counts, the worst errors and the histogram, with `;` between the parts.

**It fails when:** the writer `w` gives an error.

### x_bin

**In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

**Inputs:** `axis`: an `Axis` with kind 0 (linear) or 1 (log10), `lo` and `hi`. `lo` and `hi` are finite, and `hi` is larger than `lo`. For `Linear`, `hi - lo` is finite. For `Log10`, `lo` is larger than 0. `bins`: the number of groups, from 1 to 65536. `x`: the input value, any `f64`.

**Result:** an `XBin` of kind 0 (bin) with `index` from 0 to `bins - 1`, or kind 1 (below `lo`), kind 2 (above `hi`) or kind 3 (NaN). The value `hi` goes in the last bin.

**It fails when:** `lo`, `hi` or `bins` is outside its range (`InvalidInput`, name `lo`, `hi` or `bins`).

## All C functions

Each line has the C function, the PHP call, the inputs with their units, and the result with its unit.
The `float` form (suffix `_f32` in C, `F32` in PHP) shares the line of the double form. This library has no
`bulk` or `batch` call. Input units are the units of the values that you compare.

| C function | PHP call | Inputs | Result |
|---|---|---|---|
| `rm_verify_class` and `rm_verify_class_f32` | `Verify::classify` (F32 form: `Verify::classifyF32`) | x: float (no unit) | tag 0 to 8 (no unit) |
| `rm_verify_class_match` and `rm_verify_class_match_f32` | `Verify::classMatch` (F32 form: `Verify::classMatchF32`) | expected, got: floats (input units) | true or false |
| `rm_verify_abs_error` and `rm_verify_abs_error_f32` | `Verify::absError` (F32 form: `Verify::absErrorF32`) | expected, got: floats (input units) | float (input units) |
| `rm_verify_rel_error` and `rm_verify_rel_error_f32` | `Verify::relError` (F32 form: `Verify::relErrorF32`) | expected, got: floats (input units) | float (no unit) |
| `rm_verify_ulp_distance` and `rm_verify_ulp_distance_f32` | `Verify::ulpDistance` (F32 form: `Verify::ulpDistanceF32`) | a, b: floats (input units) | int in ULPs, or null |
| `rm_verify_ulp_size` and `rm_verify_ulp_size_f32` | `Verify::ulpSize` (F32 form: `Verify::ulpSizeF32`) | x: float (input units) | float (input units) |
| `rm_verify_parse_f64` and `rm_verify_parse_f32` | `Verify::parseF64` (F32 form: `Verify::parseF32`) | text: string | float |
| `rm_verify_ulp_error` and `rm_verify_ulp_error_f32` | `Verify::ulpError` (F32 form: `Verify::ulpErrorF32`) | oracle: float; got: float (input units) | float in ULPs |
| `rm_verify_signed_ulp_error` and `rm_verify_signed_ulp_error_f32` | `Verify::signedUlpError` (F32 form: `Verify::signedUlpErrorF32`) | oracle: float; got: float (input units) | float in ULPs, with sign |
| `rm_verify_max_ulp_error` and `rm_verify_max_ulp_error_f32` | `Verify::maxUlpError` (F32 form: `Verify::maxUlpErrorF32`) | oracle, got: lists of floats (input units) | UlpMaximum: value in ULPs, index |
| `rm_verify_parse_expect` and `rm_verify_parse_expect_f32` | `Verify::parseExpect` (F32 form: `Verify::parseExpectF32`) | text: string | Expect: kind, name, line |
| `rm_verify_list` and `rm_verify_list_f32` | `Verify::list` (F32 form: `Verify::listF32`) | text: string; separator: `,` or `;` | list of strings |
| `rm_verify_write_repr_f64` and `rm_verify_write_repr_f32` | `Verify::writeReprF64` (F32 form: `Verify::writeReprF32`) | writer: callable; x: float | int, bytes written |
| `rm_verify_x_bin` and `rm_verify_x_bin_f32` | `Verify::xBin` (F32 form: `Verify::xBinF32`) | axis: Axis; bins: int; x: float (input units) | XBin: kind, index |
| `rm_verify_error_bin` and `rm_verify_error_bin_f32` | `Verify::errorBin` (F32 form: `Verify::errorBinF32`) | bins: int; ulps: int in ULPs, or null | int, bin number |
| `rm_verify_merge_histograms` and `rm_verify_merge_histograms_f32` | `Verify::mergeHistograms` (F32 form: `Verify::mergeHistogramsF32`) | axis, from: Axis; cases, fromCases: lists of HistCase | list of 35 counts |
| `rm_verify_histogram_total` and `rm_verify_histogram_total_f32` | `Verify::histogramTotal` (F32 form: `Verify::histogramTotalF32`) | axis: Axis; cases: list of HistCase | int, count |
| `rm_verify_error_quantile` and `rm_verify_error_quantile_f32` | `Verify::errorQuantile` (F32 form: `Verify::errorQuantileF32`) | axis: Axis; cases: list of HistCase; num, den: int | Tier: value is a bin number, present |
| `rm_verify_parse_table` and `rm_verify_parse_table_f32` | `Verify::parseTable` (F32 form: `Verify::parseTableF32`) | text: string | Table: columns, header, records |
| `rm_verify_read_file` and `rm_verify_read_file_f32` | `Verify::readFile` (F32 form: `Verify::readFileF32`) | path: string | string, the text of the file |
| `rm_verify_check` and `rm_verify_check_f32` | `Verify::check` (F32 form: `Verify::checkF32`) | tolerance: Tolerance; expected, got: floats (input units) | true or false |
| `rm_verify_first_passing` and `rm_verify_first_passing_f32` | `Verify::firstPassing` (F32 form: `Verify::firstPassingF32`) | tiers: list of Tolerance; expected, got: floats (input units) | Tier: value is a position, present |
| `rm_verify_min_abs` and `rm_verify_min_abs_f32` | `Verify::minAbs` (F32 form: `Verify::minAbsF32`) | expected, got: floats (input units) | float (input units) |
| `rm_verify_min_rel` and `rm_verify_min_rel_f32` | `Verify::minRel` (F32 form: `Verify::minRelF32`) | expected, got: floats (input units) | float (no unit) |
| `rm_verify_growth_fit` and `rm_verify_growth_fit_f32` | `Verify::growthFit` (F32 form: `Verify::growthFitF32`) | sizes, errors: lists of floats (no unit) | Growth: exponent, intercept (no unit) |
| `rm_verify_write_summary` and `rm_verify_write_summary_f32` | `Verify::writeSummary` (F32 form: `Verify::writeSummaryF32`) | writer: callable; score: Score | int, bytes written |
| `rm_verify_write_markdown` and `rm_verify_write_markdown_f32` | `Verify::writeMarkdown` (F32 form: `Verify::writeMarkdownF32`) | writer: callable; title: string; score: Score | int, bytes written |
| `rm_verify_l2_norm` and `rm_verify_l2_norm_f32` | `Verify::l2Norm` (F32 form: `Verify::l2NormF32`) | x: list of floats (input units) | float (input units) |
| `rm_verify_l1_norm` and `rm_verify_l1_norm_f32` | `Verify::l1Norm` (F32 form: `Verify::l1NormF32`) | x: list of floats (input units) | float (input units) |
| `rm_verify_rel_l2_error` and `rm_verify_rel_l2_error_f32` | `Verify::relL2Error` (F32 form: `Verify::relL2ErrorF32`) | expected, got: lists of floats (input units) | float (no unit) |
| `rm_verify_rel_max_error` and `rm_verify_rel_max_error_f32` | `Verify::relMaxError` (F32 form: `Verify::relMaxErrorF32`) | expected, got: lists of floats (input units) | float (no unit) |
| `rm_verify_max_abs_error` and `rm_verify_max_abs_error_f32` | `Verify::maxAbsError` (F32 form: `Verify::maxAbsErrorF32`) | expected, got: lists of floats (input units) | AbsMaximum: value (input units), index |
| `rm_verify_rel_l1_error` and `rm_verify_rel_l1_error_f32` | `Verify::relL1Error` (F32 form: `Verify::relL1ErrorF32`) | expected, got: lists of floats (input units) | float (no unit) |
| `rm_verify_max_ulp_distance` and `rm_verify_max_ulp_distance_f32` | `Verify::maxUlpDistance` (F32 form: `Verify::maxUlpDistanceF32`) | expected, got: lists of floats (input units) | DistanceMaximum: value in ULPs, index |
| `rm_verify_error_kind` | `Verify::errorKind` | code: int | ErrorKind |
| `rm_verify_error_kind_name` | `Verify::errorKindName` | code: int | string |
| `rm_verify_version` | `Verify::version` | none | string |

## Release notes

### 0.1.2

PHP 8.2 or later interface to the C accuracy scoring library over FFI. Includes double and float calls,
text readers, tolerance checks, list metrics and callback report writers.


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
