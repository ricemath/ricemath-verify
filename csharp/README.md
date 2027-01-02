# ricemath-verify for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

Check floating-point answers against known values. Measure absolute, relative and ULP errors.
Compare tolerances, score lists of results and write reports. The arithmetic runs in the C library.
The assembly `RiceMath.Verify` calls it with source-generated P/Invoke (`LibraryImport`).
No third-party package is needed. It targets `net10.0`.

## Install

Use a 64-bit .NET 10 SDK. Install the package from NuGet:

```sh
dotnet add package RiceMath.Verify --version 0.1.2
```

If the registry does not have this version, build it from the source:
Run these steps in a clone of the repository:

```sh
cargo build --release -p ricemath-verify-capi
dotnet build csharp/src/RiceMath.Verify.csproj -c Release
dotnet add reference csharp/src/RiceMath.Verify.csproj
```

The first step builds the C library in `target/release/`. The second step builds the assembly.
The third step adds it to your project: run it in the folder of your project file.
Set the environment variable `RICEMATH_VERIFY_LIB` to the full path of the C library file, for example
`target/release/libricemath_verify_capi.so` on Linux:

```sh
export RICEMATH_VERIFY_LIB="$PWD/target/release/libricemath_verify_capi.so"
```

The package carries the C library in `runtimes/<rid>/native/` for these platforms: linux-x64, linux-arm64,
osx-x64, osx-arm64, win-x64 and win-arm64. Every one of them is built on a real runner by `.github/workflows/nuget.yml`.
No platform is left out. On any other platform the load fails with an error that names the file it expected.

The library finds the C library in this order:

1. The file named by the environment variable `RICEMATH_VERIFY_LIB`.
2. The file `runtimes/<rid>/native/<file>` next to your program (the package puts it there).
3. The system search path.

When none works, the error names `RICEMATH_VERIFY_LIB` and the file name it expected.

## Example

This program checks one number against its expected value:

```csharp
double expected = 1.0;
double got = 1.0000000000000004;
Console.WriteLine("ULP distance: " + Verify.UlpDistance(expected, got));
Console.WriteLine("class of zero: " + Verify.Class(0.0));
Console.WriteLine("passes 2 ULPs: " + Verify.Check(Tolerance.FromUlps(2), expected, got));
Console.WriteLine("passes 1 ULP: " + Verify.Check(Tolerance.FromUlps(1), expected, got));
```

Output:

```text
ULP distance: 2
class of zero: PositiveZero
passes 2 ULPs: True
passes 1 ULP: False
```

## Errors

A call that the C library rejects throws one `VerifyException`. A status code never reaches you as a number.
`Kind` is an enum: `InvalidInput`, `NoValue`, `Format`, `Io`, `NullPointer`, `Panic` or `UnknownError`.
`Position` is the number of the argument at fault (1 is the first), or 0. `Field` is its name and `Reason` says why.
`Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` are set only when the library gives them (they are `null` otherwise).
The process goes on after an error. Here the number of bins is below the least that a histogram needs:

```csharp
try
{
    Verify.ErrorBin(2, null);
}
catch (VerifyException e)
{
    Console.WriteLine($"kind: {e.Kind}");
    Console.WriteLine($"argument: {e.Field} (number {e.Position})");
    Console.WriteLine($"reason: {e.Reason}");
}
```

Output:

```text
kind: InvalidInput
argument: bins (number 1)
reason: must be from 3 to 66
```

A `Writer` that throws stops the report. The same exception then comes out of the method that you called.

## F# example

```fsharp
open RiceMath.Verify

let distance = Verify.UlpDistance(1.0, 1.0000000000000004)
printfn "ULP distance: %A" distance
printfn "class of zero: %A" (Verify.Class 0.0)
```

## Visual Basic example

```vb
Imports RiceMath.Verify

Module Example
    Sub Main()
        Console.WriteLine("ULP distance: " & Verify.UlpDistance(1.0, 1.0000000000000004).ToString())
        Console.WriteLine("class of zero: " & Verify.Class(0.0).ToString())
    End Sub
End Module
```

## Types

Methods take `double` or `float`. A list is a `ReadOnlySpan<double>` or `ReadOnlySpan<float>`.
A result with two parts is a `readonly record struct`: `UlpMaximum`, `AbsMaximum`, `AbsMaximumF32`, `DistanceMaximum`,
`Growth`, `GrowthF32`, `Table`, `XBinResult` and `Expect`. A tolerance is `Tolerance.FromAbsRel(abs, rel)` or `Tolerance.FromUlps(count)`
(`ToleranceF32` for float). A score is `Score` or `ScoreF32`: exactly three tolerances, an axis, and the cases.
A report method takes a `Writer`, a delegate that receives the bytes of the report.

## Functions

All methods are static members of `Verify`. A class of numbers is the enum `FloatClass`.

### ulp_distance

**In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

**C#:**

```csharp
ulong? UlpDistance(double a, double b)
ulong? UlpDistance(float a, float b)
```

**Inputs:** `a` and `b`: two floats of the same type (`f32` or `f64`). Any value is allowed, also NaN and infinity.

**Result:** the number of floats between `a` and `b`, as a whole number from 0 up. No result (`None`) when a value is NaN, or when exactly one value is infinite, or when the two infinities have opposite signs. The values +0 and -0 count as the same number.

**It fails when:** it never fails. It gives no result in the cases above.

### ulp_size

**In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

**C#:**

```csharp
double UlpSize(double x)
float UlpSize(float x)
```

**Inputs:** `x`: a float of type `f32` or `f64`. It must be finite (not NaN, not infinity). The sign does not change the result.

**Result:** the distance from `|x|` to the next larger float, in the type of `x`. At 0 it is the smallest positive float.

**It fails when:** `x` is NaN or infinite (`InvalidInput`, name `x`).

### ulp_error

**In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

**C#:**

```csharp
double UlpError(double oracle, double got)
double UlpError(double oracle, float got)
```

**Inputs:** `oracle`: the exact answer, as `f64`. It must be finite and not larger than the largest value of the type of `got`. `got`: the result to check, `f32` or `f64`. It must be finite.

**Result:** `|got - oracle|` divided by the size of one step of the type at `|oracle|`, as `f64`.

**It fails when:** `oracle` is NaN, infinite or too large for the type (`InvalidInput`, name `oracle`). `got` is NaN or infinite (`InvalidInput`, name `got`). The result is too large for `f64` (`NoValue`).

### signed_ulp_error

**In plain words:** Tells you the error of a result in ULPs, with its sign.

**C#:**

```csharp
double SignedUlpError(double oracle, double got)
double SignedUlpError(double oracle, float got)
```

**Inputs:** the exact value `oracle` (always double) and your value `got`.

**Result:** the error in fractional ULPs. It is positive when `got` is above `oracle` and negative when it is below.

**It fails when:** the C library rejects an input. You get a `VerifyException` (see Errors).

### max_ulp_error

**In plain words:** Finds the largest ULP error in a list of results.

**C#:**

```csharp
UlpMaximum MaxUlpError(ReadOnlySpan<double> oracle, ReadOnlySpan<double> got)
UlpMaximum MaxUlpError(ReadOnlySpan<double> oracle, ReadOnlySpan<float> got)
```

**Inputs:** two lists of the same length, the exact values (double) and your values.

**Result:** `UlpMaximum`, the largest fractional ULP error and the first index where it occurs.

**It fails when:** the C library rejects an input. You get a `VerifyException` (see Errors).

### class

**In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

**C#:**

```csharp
FloatClass Class(double x)
FloatClass Class(float x)
```

**Inputs:** `x`: a float of type `f32` or `f64`. Any value is allowed.

**Result:** one of `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`.

**It fails when:** it never fails.

### class_match

**In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

**C#:**

```csharp
bool ClassMatch(double expected, double got)
bool ClassMatch(float expected, float got)
```

**Inputs:** `expected` and `got`: two floats of the same type. Any value is allowed.

**Result:** `true` or `false`. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.

**It fails when:** it never fails.

### abs_error

**In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

**C#:**

```csharp
double AbsError(double expected, double got)
float AbsError(float expected, float got)
```

**Inputs:** `expected` and `got`: two finite floats of the same type.

**Result:** `|got - expected|`, in the same type, rounded once.

**It fails when:** `expected` or `got` is NaN or infinite (`InvalidInput`, name `expected` or `got`). The error is larger than the largest finite float (`NoValue`).

### rel_error

**In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

**C#:**

```csharp
double RelError(double expected, double got)
float RelError(float expected, float got)
```

**Inputs:** `expected` and `got`: two finite floats of the same type. `expected` must not be 0.

**Result:** `|got - expected| / |expected|`, in the same type.

**It fails when:** a value is NaN or infinite (`InvalidInput`, name `expected` or `got`). `expected` is 0 (`InvalidInput`, name `expected`). The result is too large (`NoValue`).

### min_abs

**In plain words:** Tells you the smallest absolute bound that a result passes.

**C#:**

```csharp
double MinAbs(double expected, double got)
float MinAbs(float expected, float got)
```

**Inputs:** `expected` and `got`, two floats of the same type.

**Result:** the smallest absolute bound, in the units of the input, that the pair passes.

**It fails when:** the C library rejects an input. You get a `VerifyException` (see Errors).

### min_rel

**In plain words:** Tells you the smallest relative bound that a result passes.

**C#:**

```csharp
double MinRel(double expected, double got)
float MinRel(float expected, float got)
```

**Inputs:** `expected` and `got`, two floats of the same type.

**Result:** the smallest relative bound, without a unit, that the pair passes.

**It fails when:** the C library rejects an input. You get a `VerifyException` (see Errors).

### check

**In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

**C#:**

```csharp
bool Check(Tolerance tolerance, double expected, double got)
bool Check(ToleranceF32 tolerance, float expected, float got)
```

**Inputs:** `tolerance`: a `Tolerance`. `expected` and `got`: two floats of the same type. NaN and infinity are allowed.

**Result:** `true` when the case passes, else `false`. When a value is NaN or infinite, the answer is the result of `class_match`.

**It fails when:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`InvalidInput`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`InvalidInput`, name `expected`).

### first_passing

**In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

**C#:**

```csharp
long? FirstPassing(ReadOnlySpan<Tolerance> tiers, double expected, double got)
long? FirstPassing(ReadOnlySpan<ToleranceF32> tiers, float expected, float got)
```

**Inputs:** `tiers`: a list of tolerances that is not empty. `expected` and `got`: two floats of the same type.

**Result:** the position of the first tier that passes (the first tier is 0), or `None` when no tier passes.

**It fails when:** the list is empty (`InvalidInput`, name `tiers`). A tier fails in `check`. The first such error is returned at once.

### l2_norm

**In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

**C#:**

```csharp
double L2Norm(ReadOnlySpan<double> x)
float L2Norm(ReadOnlySpan<float> x)
```

**Inputs:** `x`: a list of floats that is not empty. Each value must be finite. For a complex list, give the real and imaginary parts one after the other.

**Result:** the square root of the sum of the squares of the values, in the type of the list.

**It fails when:** the list is empty, or a value is NaN or infinite (`InvalidInput`, name `x`). The norm is too large for the type (`NoValue`).

### l1_norm

**In plain words:** Adds the sizes of the numbers in a list.

**C#:**

```csharp
double L1Norm(ReadOnlySpan<double> x)
float L1Norm(ReadOnlySpan<float> x)
```

**Inputs:** a list of finite numbers, not empty.

**Result:** the sum of the absolute values, in the units of the input.

**It fails when:** the C library rejects an input. You get a `VerifyException` (see Errors).

### rel_l2_error

**In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

**C#:**

```csharp
double RelL2Error(ReadOnlySpan<double> expected, ReadOnlySpan<double> got)
float RelL2Error(ReadOnlySpan<float> expected, ReadOnlySpan<float> got)
```

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the l2 norm of `got - expected` divided by the l2 norm of `expected`.

**It fails when:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A norm or the quotient is too large (`NoValue`).

### rel_max_error

**In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

**C#:**

```csharp
double RelMaxError(ReadOnlySpan<double> expected, ReadOnlySpan<double> got)
float RelMaxError(ReadOnlySpan<float> expected, ReadOnlySpan<float> got)
```

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the largest `|got_i - expected_i|` divided by the largest `|expected_i|`.

**It fails when:** the same input rules fail as for `rel_l2_error` (`InvalidInput`). A difference or the quotient is too large (`NoValue`).

### rel_l1_error

**In plain words:** Tells you how far a list of results is from the expected list, as a share of the expected list.

**C#:**

```csharp
double RelL1Error(ReadOnlySpan<double> expected, ReadOnlySpan<double> got)
float RelL1Error(ReadOnlySpan<float> expected, ReadOnlySpan<float> got)
```

**Inputs:** two lists of the same length.

**Result:** the relative error in the 1-norm, without a unit.

**It fails when:** the C library rejects an input. You get a `VerifyException` (see Errors).

### max_abs_error

**In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

**C#:**

```csharp
AbsMaximum MaxAbsError(ReadOnlySpan<double> expected, ReadOnlySpan<double> got)
AbsMaximumF32 MaxAbsError(ReadOnlySpan<float> expected, ReadOnlySpan<float> got)
```

**Inputs:** `expected`: the right values, finite and not empty. They may all be 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** a pair: the largest `|got_i - expected_i|` and the first position (from 0) where it occurs.

**It fails when:** `expected` is empty or not finite, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A difference is too large (`NoValue`).

### max_ulp_distance

**In plain words:** Finds the largest ULP distance in a list of results.

**C#:**

```csharp
DistanceMaximum MaxUlpDistance(ReadOnlySpan<double> expected, ReadOnlySpan<double> got)
DistanceMaximum MaxUlpDistance(ReadOnlySpan<float> expected, ReadOnlySpan<float> got)
```

**Inputs:** two lists of the same length.

**Result:** `DistanceMaximum`, the largest distance in whole ULPs and the first index where it occurs.

**It fails when:** the C library rejects an input. You get a `VerifyException` (see Errors).

### growth_fit

**In plain words:** Tells you how fast an error grows when the size of the problem grows.

**C#:**

```csharp
Growth GrowthFit(ReadOnlySpan<double> sizes, ReadOnlySpan<double> errors)
GrowthF32 GrowthFit(ReadOnlySpan<float> sizes, ReadOnlySpan<float> errors)
```

**Inputs:** two lists of the same length, the sizes and the errors. All values are finite and above 0.

**Result:** `Growth`, the exponent and the intercept of a straight line through the log2 of the errors against the log2 of the sizes.

**It fails when:** the C library rejects an input. You get a `VerifyException` (see Errors).

### x_bin

**In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

**C#:**

```csharp
XBinResult XBin(Axis axis, long bins, double x)
```

**Inputs:** `axis`: `Linear { lo, hi }` or `Log10 { lo, hi }`. `lo` and `hi` are finite, and `hi` is larger than `lo`. For `Linear`, `hi - lo` is finite. For `Log10`, `lo` is larger than 0. `bins`: the number of groups, from 1 to 65536. `x`: the input value, any `f64`.

**Result:** `Bin(i)` with `i` from 0 to `bins - 1`, or `Under` (below `lo`), `Over` (above `hi`) or `Nan`. The value `hi` goes in the last bin.

**It fails when:** `lo`, `hi` or `bins` is outside its range (`InvalidInput`, name `lo`, `hi` or `bins`).

### error_bin

**In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

**C#:**

```csharp
long ErrorBin(long bins, ulong? ulps)
```

**Inputs:** `bins`: the number of groups, from 3 to 66. `ulps`: the ULP distance, a whole number, or `None` when there is no distance.

**Result:** the group number from 0 to `bins - 1`. A distance of 0 goes in group 0. A distance of 1 goes in group 1, a distance of 2 or 3 in group 2, and so on. Large distances go in group `bins - 2`. `None` goes in group `bins - 1`.

**It fails when:** `bins` is below 3 or above 66 (`InvalidInput`, name `bins`).

### merge_histograms

**In plain words:** Builds two histograms of errors from two lists of cases, and adds the counts of the second into the first.

**C#:**

```csharp
ulong[] MergeHistograms(Axis axis, ReadOnlySpan<HistCase> cases, Axis from, ReadOnlySpan<HistCase> fromCases)
```

**Inputs:** the axis and the cases of the first histogram, then the axis and the cases of the second. A `HistCase` has the input `X` and the ULP distance `Ulps`, or `null` when there is no distance. Each histogram has 4 rows and 8 columns.

**Result:** 35 counts: the 32 cells row by row, then the counts under, over and NaN.

**It fails when:** the two axes are not equal (`InvalidInput`, name `from`).

### histogram_total

**In plain words:** Builds a histogram from a list of cases and gives the total of all its counts.

**C#:**

```csharp
ulong HistogramTotal(Axis axis, ReadOnlySpan<HistCase> cases)
```

**Inputs:** the axis and the cases.

**Result:** the total of all counts. The total stops at the largest `ulong`.

**It fails when:** the axis is not valid (`InvalidInput`).

### error_quantile

**In plain words:** Builds a histogram from a list of cases and finds the error group that holds a given share of the cases.

**C#:**

```csharp
long? ErrorQuantile(Axis axis, ReadOnlySpan<HistCase> cases, ulong num, ulong den)
```

**Inputs:** the axis, the cases, and the share as `num` over `den`.

**Result:** the first error group at rank max(1, ceil(num * n / den)), or `null` when there are no cases.

**It fails when:** `den` is 0 (`InvalidInput`, name `den`) or `num` is more than `den` (`InvalidInput`, name `num`).

### parse_f64

**In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

**C#:**

```csharp
double ParseF64(string text)
```

**Inputs:** `text`: a number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. Upper and lower case are both allowed.

**Result:** the nearest `f64` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

### parse_f32

**In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

**C#:**

```csharp
float ParseF32(string text)
```

**Inputs:** `text`: a number in the same forms as for `parse_f64`.

**Result:** the nearest `f32` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

### parse_expect

**In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

**C#:**

```csharp
Expect ParseExpect(string text)
```

**Inputs:** `text`: one of `-` (no error), `NoValue`, `Io`, `InvalidInput:<name>` (the name has letters, digits and `_`) or `Format:<line>` (a whole number without a leading 0).

**Result:** the matching `Expect` value.

**It fails when:** the text is none of these forms (`InvalidInput`, name `text`).

### list

**In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

**C#:**

```csharp
string[] List(string text, char separator)
string[] List(string text, Rune separator)
```

**Inputs:** `text`: the items with a separator between them. The text `-` is the empty list. `separator`: the character `,` or `;`.

**Result:** the items, one by one, as text.

**It fails when:** `separator` is not `,` or `;` (`InvalidInput`, name `separator`). An item is empty (`InvalidInput`, name `text`).

### parse_table

**In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

**C#:**

```csharp
Table ParseTable(string text)
```

**Inputs:** `text`: the text of the table. Lines that start with `#` at the top are the header. The next line names the columns. The names must not be empty or repeated. Each later line is a record with the same number of fields. A `#` line after the column line is a comment.

**Result:** a `Table` that points into `text`. It gives the header lines, the columns and the records.

**It fails when:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`Format`, with the line number).

### read_file

**In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

**C#:**

```csharp
string ReadFile(string path)
```

**Inputs:** `path`: the path of the file. The file must be UTF-8 text.

**Result:** the text of the file.

**It fails when:** the file cannot be read or is not UTF-8 text (`Io`).

### write_repr_f64

**In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

**C#:**

```csharp
long WriteReprF64(Writer writer, double x)
```

**Inputs:** `w`: where to write the text. `x`: any `f64`.

**Result:** text in the form of Python `repr`, for example `0.1`, `100.0`, `1e-05`, `nan` or `-inf`.

**It fails when:** the writer `w` gives an error.

### write_repr_f32

**In plain words:** Writes a float as text, in the form that Python shows it.

**C#:**

```csharp
long WriteReprF32(Writer writer, float x)
```

**Inputs:** a `Writer` that receives the bytes, and a float.

**Result:** the number of bytes written.

**It fails when:** the C library rejects an input. You get a `VerifyException` (see Errors).

### write_summary

**In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

**C#:**

```csharp
long WriteSummary(Writer writer, Score score)
long WriteSummary(Writer writer, ScoreF32 score)
```

**Inputs:** `w`: where to write the text (anything that takes text). `score`: the score to write.

**Result:** the line has the counts, the worst errors and the histogram, with `;` between the parts.

**It fails when:** the writer `w` gives an error.

### write_markdown

**In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

**C#:**

```csharp
long WriteMarkdown(Writer writer, string title, Score score)
long WriteMarkdown(Writer writer, string title, ScoreF32 score)
```

**Inputs:** `w`: where to write the text. `title`: the name of the table. `score`: the score to write.

**Result:** a Markdown table with the cases, the passes of each tier, the fails, the worst errors and the histogram.

**It fails when:** the writer `w` gives an error.

### version

**In plain words:** Tells you the version of the C library.

**C#:**

```csharp
string Version()
```

**Result:** the version of the C library, as text.

**It fails when:** the C library rejects an input. You get a `VerifyException` (see Errors).

## Functions without a method

These table batch wrappers remain open work in `tools/language_gaps/csharp.txt`:

- `rm_verify_abs_error_batch` — the C# caller-owned table buffer wrapper is not implemented.
- `rm_verify_rel_error_batch` — the C# caller-owned table buffer wrapper is not implemented.
- `rm_verify_signed_ulp_error_batch` — the C# caller-owned table buffer wrapper is not implemented.
- `rm_verify_ulp_error_batch` — the C# caller-owned table buffer wrapper is not implemented.
- `rm_verify_ulp_size_batch` — the C# caller-owned table buffer wrapper is not implemented.

These functions of the C library have no method of their own:

- `rm_verify_error_kind`: it turns a status code into a kind. A status code never goes back to the caller as a number, so the `Kind` of `VerifyException` replaces it.
- `rm_verify_error_kind_name`: it names the kind of a status code. Use `Kind.ToString()` on the `VerifyException`.
- `rm_verify_parse_expect_f32`: it takes the same text and gives the same result as `rm_verify_parse_expect`. Use `ParseExpect`.
- `rm_verify_list_f32`: it takes the same text and gives the same result as `rm_verify_list`. Use `List`.
- `rm_verify_x_bin_f32`: it takes the same axis and a double coordinate, as `rm_verify_x_bin` does. Use `XBin`.
- `rm_verify_error_bin_f32`: it takes the same distances as `rm_verify_error_bin`. Use `ErrorBin`.
- `rm_verify_merge_histograms_f32`: it takes the same axes and cases as `rm_verify_merge_histograms`, which use double values. Use `MergeHistograms`.
- `rm_verify_histogram_total_f32`: it takes the same axis and cases as `rm_verify_histogram_total`. Use `HistogramTotal`.
- `rm_verify_error_quantile_f32`: it takes the same axis and cases as `rm_verify_error_quantile`. Use `ErrorQuantile`.
- `rm_verify_parse_table_f32`: it takes the same text and gives the same result as `rm_verify_parse_table`. Use `ParseTable`.
- `rm_verify_read_file_f32`: it takes the same path and gives the same result as `rm_verify_read_file`. Use `ReadFile`.

## Release notes

### 0.1.2

C# and .NET interface to the C accuracy scoring library. It has double and float calls, text readers,
tolerance checks, list metrics and report writers that take a delegate.
Find the source at https://github.com/ricemath/ricemath-verify/tree/main/csharp .

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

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
