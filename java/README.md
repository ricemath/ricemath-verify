# ricemath-verify for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

Check floating-point answers against known values. Measure absolute, relative and ULP errors.
Compare tolerances, score vectors and write reports. The arithmetic runs in the C library.
Java uses the Foreign Function and Memory API. No JNI or third-party Java package is needed.

## Install

Use a 64-bit JDK 22 or later and the matching 64-bit C library.
The native file is `libricemath_verify_capi.so` on Linux,
`libricemath_verify_capi.dylib` on macOS, or `ricemath_verify_capi.dll` on Windows.
Build the C library and compile the Java package from the source distribution:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-verify-capi
mkdir -p target/java
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/verify/*.java
```

Put `target/java` on your class path. Set `-Dricemath.verify.lib` to the full native file path.
The loader tries that property first, then `RICEMATH_VERIFY_LIB`, then a bundled library,
then `java.library.path` and the system library loader. A failed candidate permits the next choice.
A bundled library belongs at `/com/ricemath/verify/native/<os>-<arch>/<file>` in the jar.
The operating system is `linux`, `macos` or `windows`; the architecture is Java's `os.arch`
(such as `amd64` or `aarch64`). If loading fails, the error names the property and native file.

Run with `--enable-native-access=ALL-UNNAMED`. Each call copies its inputs into a confined arena.
Results and text are copied before it closes. Calls can run on multiple threads.
Do not change an input array during a call. A callback runs synchronously on the calling thread.
Throwing from it stops the C writer and rethrows the same exception or error in Java.
Earlier chunks can already have been written.

Source and updates: [Java package](https://github.com/ricemath/ricemath-verify/tree/main/java).

## Example

Save this complete program as `Example.java`:

```java
import com.ricemath.verify.Verify;
import com.ricemath.verify.VerifyException;

public class Example {
    public static void main(String[] args) {
        System.out.println("absolute error: " + Verify.absError(1.0, 1.5));
        System.out.println("ULP steps: " + Verify.ulpDistance(1.0, Math.nextUp(1.0)).orElseThrow());
        try {
            Verify.relError(0.0, 1.0);
        } catch (VerifyException error) {
            System.out.println(error.kind() + ": " + error.field());
        }
    }
}
```

```sh
javac --release 22 -cp target/java Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.verify.lib=/full/path/libricemath_verify_capi.so -cp target/java:. Example
```

Output:

```text
absolute error: 0.5
ULP steps: 1
INVALID_INPUT: expected
```

## Errors and data

`VerifyException` is unchecked. `kind()` is one of `OK`, `INVALID_INPUT`, `NO_VALUE`,
`FORMAT`, `IO`, `NULL_POINTER`, `PANIC` and `UNKNOWN_ERROR`.
`field()` names the bad argument and `reason()` explains the failure.
`code()` holds the full C code for diagnosis; methods never return a status number.
`set()` holds numeric presence bits: 1 for `expected()`, 2 for `found()`, 4 for `index()`,
8 for `expectedValue()` and 16 for `foundValue()`. Unset fields are zero.
For a format error, `index()` is the line number. Every detail belongs to that exception.

C structs become immutable nested records in `Verify`. `Tolerance` and `ToleranceF32`
have `kind`, `abs`, `rel` and `ulps`: kind 0 selects absolute plus relative bounds;
kind 1 selects ULPs. `Axis(kind, lo, hi)` uses kind 0 for linear or 1 for log10.
`Score` and `ScoreF32` take exactly three tiers, an axis kind, double endpoints,
and a list of `Case` or `CaseF32` records (index, double input coordinate, expected, got).
Lists in score records are copied. The histogram has 4 input bins and 8 error bins.
`Tier(value, present)` represents an optional first passing tier.
`UlpMaximum`, `AbsMaximum`, `AbsMaximumF32` and `DistanceMaximum` contain `value` and
its first zero-based `index`. `Growth` and `GrowthF32` contain exponent and intercept.
`Table` contains column, header-line and record counts. `Expect` contains a kind,
copied argument name and line number. `XBin` contains kind (0 bin, 1 under, 2 over, 3 NaN)
and index. `Writer.write(byte[])` receives one copied UTF-8 chunk.

A Java `long` carries unsigned C 64-bit bits without loss. For distances larger than
`Long.MAX_VALUE`, use `Long.toUnsignedString` and unsigned comparison.
`OptionalLong.empty()` means the C result is absent. Float overloads use the C f32 functions.
`classify` replaces the reserved Java word `class`. Functions with no float arguments
use an `F32` suffix for the C alias. Parsing and repr keep `F64` or `F32` in their names.

## Pending table batch calls

The C and Python packages expose caller-owned table batch buffers. Java currently
provides the scalar calls; Java batch wrappers remain open work and are listed in
`tools/language_gaps/java.txt`.

Pending: `rm_verify_abs_error_batch` — the Java caller-owned table buffer wrapper is not implemented.

Pending: `rm_verify_rel_error_batch` — the Java caller-owned table buffer wrapper is not implemented.

Pending: `rm_verify_signed_ulp_error_batch` — the Java caller-owned table buffer wrapper is not implemented.

Pending: `rm_verify_ulp_error_batch` — the Java caller-owned table buffer wrapper is not implemented.

Pending: `rm_verify_ulp_size_batch` — the Java caller-owned table buffer wrapper is not implemented.

## Functions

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

**Result:** `Verify.Tier(value, present)`. When `present` is true, `value` is the zero-based position of the first passing tier. Otherwise no tier passed.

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

**Result:** `Verify.AbsMaximum(value, index)` or `Verify.AbsMaximumF32(value, index)`: the largest `|got_i - expected_i|` in input units and its first zero-based position.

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

**Result:** a copied `Verify.Table(columns, header, records)` record. These are counts; no native text pointer escapes.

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

**Result:** the number of floats between `a` and `b`, as a whole number from 0 up. No result (`OptionalLong.empty()`) when a value is NaN, or when exactly one value is infinite, or when the two infinities have opposite signs. The values +0 and -0 count as the same number.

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

**Inputs:** `axis`: `Linear { lo, hi }` or `Log10 { lo, hi }`. `lo` and `hi` are finite, and `hi` is larger than `lo`. For `Linear`, `hi - lo` is finite. For `Log10`, `lo` is larger than 0. `bins`: the number of groups, from 1 to 65536. `x`: the input value, any `f64`.

**Result:** `Bin(i)` with `i` from 0 to `bins - 1`, or `Under` (below `lo`), `Over` (above `hi`) or `Nan`. The value `hi` goes in the last bin.

**It fails when:** `lo`, `hi` or `bins` is outside its range (`InvalidInput`, name `lo`, `hi` or `bins`).

### Additional C functions

`signedUlpError(oracle, got)` returns the signed fractional ULP error as double;
`maxUlpError(double[] oracle, double[]/float[] got)` returns `UlpMaximum` in fractional ULPs.
`maxUlpDistance(expected, got)` takes two arrays of the same type and returns
`DistanceMaximum` in whole ULPs. Ties retain the first index.
`minAbs(expected, got)` returns the least passing absolute bound in input units;
`minRel(expected, got)` returns the least passing dimensionless relative bound.
Both have double and float overloads.
`l1Norm(double[]/float[] values)` returns the sum of magnitudes, in input units.
`relL1Error(expected, got)` takes arrays of the same type and returns a dimensionless ratio.
`growthFit(sizes, errors)` takes two positive finite arrays of the same type and returns
`Growth` or `GrowthF32`, the exponent and intercept of the log2 fit.
`version()` returns the core version string. `errorKind(code)` returns the error enum;
`errorKindName(code)` returns the C name. These diagnostic functions accept the full C code.

### Java signatures and C exports

All header functions are available. There are no unsupported C functions.
The text APIs return copied strings, string lists, expectation records or table counts.
`readFile` grows its native buffer when needed. Report and repr writers return the byte count.
`classify` returns the class tag in this order: NaN, negative infinity, negative normal,
negative subnormal, negative zero, positive zero, positive subnormal, positive normal,
positive infinity.

| C function | Java method |
|---|---|
| `rm_verify_class` | `int classify(double x)` |
| `rm_verify_class_f32` | `int classify(float x)` |
| `rm_verify_class_match` | `boolean classMatch(double expected, double got)` |
| `rm_verify_class_match_f32` | `boolean classMatch(float expected, float got)` |
| `rm_verify_abs_error` | `double absError(double expected, double got)` |
| `rm_verify_abs_error_f32` | `float absError(float expected, float got)` |
| `rm_verify_rel_error` | `double relError(double expected, double got)` |
| `rm_verify_rel_error_f32` | `float relError(float expected, float got)` |
| `rm_verify_ulp_distance` | `OptionalLong ulpDistance(double left, double right)` |
| `rm_verify_ulp_distance_f32` | `OptionalLong ulpDistance(float left, float right)` |
| `rm_verify_ulp_size` | `double ulpSize(double x)` |
| `rm_verify_ulp_size_f32` | `float ulpSize(float x)` |
| `rm_verify_parse_f64` | `double parseF64(String value)` |
| `rm_verify_parse_f32` | `float parseF32(String value)` |
| `rm_verify_ulp_error` | `double ulpError(double oracle, double got)` |
| `rm_verify_ulp_error_f32` | `double ulpError(double oracle, float got)` |
| `rm_verify_signed_ulp_error` | `double signedUlpError(double oracle, double got)` |
| `rm_verify_signed_ulp_error_f32` | `double signedUlpError(double oracle, float got)` |
| `rm_verify_max_ulp_error` | `UlpMaximum maxUlpError(double[] expected, double[] got)` |
| `rm_verify_max_ulp_error_f32` | `UlpMaximum maxUlpError(double[] expected, float[] got)` |
| `rm_verify_parse_expect` | `Expect parseExpect(String value)` |
| `rm_verify_parse_expect_f32` | `Expect parseExpectF32(String value)` |
| `rm_verify_list` | `List<String> list(String value, int separator)` |
| `rm_verify_list_f32` | `List<String> listF32(String value, int separator)` |
| `rm_verify_write_repr_f64` | `long writeReprF64(Writer writer, double value)` |
| `rm_verify_write_repr_f32` | `long writeReprF32(Writer writer, float value)` |
| `rm_verify_x_bin` | `XBin xBin(Axis axis, long bins, double x)` |
| `rm_verify_x_bin_f32` | `XBin xBinF32(Axis axis, long bins, double x)` |
| `rm_verify_error_bin` | `long errorBin(long bins, OptionalLong ulps)` |
| `rm_verify_error_bin_f32` | `long errorBinF32(long bins, OptionalLong ulps)` |
| `rm_verify_merge_histograms` | `long[] mergeHistograms(Axis axis, HistCase[] cases, Axis from, HistCase[] fromCases)` |
| `rm_verify_merge_histograms_f32` | `long[] mergeHistogramsF32(Axis axis, HistCase[] cases, Axis from, HistCase[] fromCases)` |
| `rm_verify_histogram_total` | `long histogramTotal(Axis axis, HistCase[] cases)` |
| `rm_verify_histogram_total_f32` | `long histogramTotalF32(Axis axis, HistCase[] cases)` |
| `rm_verify_error_quantile` | `Tier errorQuantile(Axis axis, HistCase[] cases, long num, long den)` |
| `rm_verify_error_quantile_f32` | `Tier errorQuantileF32(Axis axis, HistCase[] cases, long num, long den)` |
| `rm_verify_parse_table` | `Table parseTable(String value)` |
| `rm_verify_parse_table_f32` | `Table parseTableF32(String value)` |
| `rm_verify_read_file` | `String readFile(String path)` |
| `rm_verify_read_file_f32` | `String readFileF32(String path)` |
| `rm_verify_check` | `boolean check(Tolerance tolerance, double expected, double got)` |
| `rm_verify_check_f32` | `boolean check(ToleranceF32 tolerance, float expected, float got)` |
| `rm_verify_first_passing` | `Tier firstPassing(Tolerance[] tiers, double expected, double got)` |
| `rm_verify_first_passing_f32` | `Tier firstPassing(ToleranceF32[] tiers, float expected, float got)` |
| `rm_verify_min_abs` | `double minAbs(double expected, double got)` |
| `rm_verify_min_abs_f32` | `float minAbs(float expected, float got)` |
| `rm_verify_min_rel` | `double minRel(double expected, double got)` |
| `rm_verify_min_rel_f32` | `float minRel(float expected, float got)` |
| `rm_verify_growth_fit` | `Growth growthFit(double[] expected, double[] got)` |
| `rm_verify_growth_fit_f32` | `GrowthF32 growthFit(float[] expected, float[] got)` |
| `rm_verify_write_summary` | `long writeSummary(Writer writer, Score value)` |
| `rm_verify_write_summary_f32` | `long writeSummary(Writer writer, ScoreF32 value)` |
| `rm_verify_write_markdown` | `long writeMarkdown(Writer writer, String title, Score value)` |
| `rm_verify_write_markdown_f32` | `long writeMarkdown(Writer writer, String title, ScoreF32 value)` |
| `rm_verify_l2_norm` | `double l2Norm(double[] values)` |
| `rm_verify_l2_norm_f32` | `float l2Norm(float[] values)` |
| `rm_verify_l1_norm` | `double l1Norm(double[] values)` |
| `rm_verify_l1_norm_f32` | `float l1Norm(float[] values)` |
| `rm_verify_rel_l2_error` | `double relL2Error(double[] expected, double[] got)` |
| `rm_verify_rel_l2_error_f32` | `float relL2Error(float[] expected, float[] got)` |
| `rm_verify_rel_max_error` | `double relMaxError(double[] expected, double[] got)` |
| `rm_verify_rel_max_error_f32` | `float relMaxError(float[] expected, float[] got)` |
| `rm_verify_max_abs_error` | `AbsMaximum maxAbsError(double[] expected, double[] got)` |
| `rm_verify_max_abs_error_f32` | `AbsMaximumF32 maxAbsError(float[] expected, float[] got)` |
| `rm_verify_rel_l1_error` | `double relL1Error(double[] expected, double[] got)` |
| `rm_verify_rel_l1_error_f32` | `float relL1Error(float[] expected, float[] got)` |
| `rm_verify_max_ulp_distance` | `DistanceMaximum maxUlpDistance(double[] expected, double[] got)` |
| `rm_verify_max_ulp_distance_f32` | `DistanceMaximum maxUlpDistance(float[] expected, float[] got)` |
| `rm_verify_error_kind` | `VerifyException.Kind errorKind(int code)` |
| `rm_verify_error_kind_name` | `String errorKindName(int code)` |
| `rm_verify_version` | `String version()` |

## Release notes

### 0.1.2

Java 22 interface to the C accuracy scoring library. Includes double and float calls,
text readers, tolerance checks, vector metrics and callback report writers.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Unsupported: `rm_verify_ulp_error_ratio` — the forms of this language come with its own task.

Unsupported: `rm_verify_ulp_error_i64` — the forms of this language come with its own task.

Unsupported: `rm_verify_signed_ulp_error_ratio` — the forms of this language come with its own task.

Unsupported: `rm_verify_signed_ulp_error_i64` — the forms of this language come with its own task.

Unsupported: `rm_verify_class_match_ratio` — the forms of this language come with its own task.

Unsupported: `rm_verify_class_match_i64` — the forms of this language come with its own task.

Unsupported: `rm_verify_abs_error_ratio` — the forms of this language come with its own task.

Unsupported: `rm_verify_abs_error_i64` — the forms of this language come with its own task.

Unsupported: `rm_verify_rel_error_ratio` — the forms of this language come with its own task.

Unsupported: `rm_verify_rel_error_i64` — the forms of this language come with its own task.

Unsupported: `rm_verify_min_abs_ratio` — the forms of this language come with its own task.

Unsupported: `rm_verify_min_abs_i64` — the forms of this language come with its own task.

Unsupported: `rm_verify_min_rel_ratio` — the forms of this language come with its own task.

Unsupported: `rm_verify_min_rel_i64` — the forms of this language come with its own task.

Unsupported: `rm_verify_ulp_distance_ratio` — the forms of this language come with its own task.

Unsupported: `rm_verify_ulp_distance_i64` — the forms of this language come with its own task.

Unsupported: `rm_verify_ulp_size_ratio` — the forms of this language come with its own task.

Unsupported: `rm_verify_ulp_size_i64` — the forms of this language come with its own task.
