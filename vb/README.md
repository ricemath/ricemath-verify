# ricemath-verify for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

Check floating-point answers against known values. Measure absolute, relative and ULP errors.
Compare tolerances, score lists of results and write reports. The arithmetic runs in the C library.
A Visual Basic program calls the assembly `RiceMath.Verify`, the same assembly that the page
[C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) describes.
There is no second wrapper.

This page is for VB.NET, with .NET 10 or newer. It does not cover VBA in Office. For Excel, use the page
[Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md).

## Install

Use a 64-bit .NET 10 SDK. Install the package from NuGet:

```sh
dotnet add package RiceMath.Verify --version 0.1.2
```

If the registry does not have this version, build it from the source:
Run these steps in a clone of the repository:

```sh
cargo build --release -p ricemath-verify-capi
export RICEMATH_VERIFY_LIB="$PWD/target/release/libricemath_verify_capi.so"
```

The first step builds the C library in `target/release/`. The second step gives its full path to the assembly.
Then add a project reference to `csharp/src/RiceMath.Verify.csproj` in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="../csharp/src/RiceMath.Verify.csproj" />
</ItemGroup>
```

Change the path to fit the place of your project. Set `Option Strict On` in your project, as the tests of this library do.

## Example

This program checks one number against its expected value. It also shows a rejected input:

```vb
Imports RiceMath.Verify

Module Example
    Sub Main()
        Dim expected As Double = 1.0
        Dim got As Double = 1.0000000000000004
        Console.WriteLine("ULP distance: " & Verify.UlpDistance(expected, got).ToString())
        Console.WriteLine("class of zero: " & Verify.Class(0.0).ToString())
        Console.WriteLine("passes 2 ULPs: " & Verify.Check(Tolerance.FromUlps(2UL), expected, got).ToString())
        Console.WriteLine("passes 1 ULP: " & Verify.Check(Tolerance.FromUlps(1UL), expected, got).ToString())
        Try
            Verify.ErrorBin(2, Nothing)
        Catch e As VerifyException
            Console.WriteLine("kind: " & e.Kind.ToString())
            Console.WriteLine("argument: " & e.Field & " (number " & e.Position.ToString() & ")")
            Console.WriteLine("reason: " & e.Reason)
        End Try
    End Sub
End Module
```

Output:

```text
ULP distance: 2
class of zero: PositiveZero
passes 2 ULPs: True
passes 1 ULP: False
kind: InvalidInput
argument: bins (number 1)
reason: must be from 3 to 66
```

## Errors

A call that the C library rejects throws one `VerifyException`. A status code never reaches you as a number.
`Kind` tells the kind of the fault: `InvalidInput`, `NoValue`, `Format`, `Io`, `NullPointer`, `Panic` or `UnknownError`.
`Position` is the number of the argument at fault (1 is the first), or 0. `Field` is its name and `Reason` says why.
`Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` have a value only when the library gives one.
The program goes on after you catch the exception. The example above shows the catch.

## Results with two parts

Some calls give a structure with two parts, for example `AbsMaximum` (`Value` and `Index`) from `MaxAbsError`.
This library has no call that gives a measured number with a standard deviation.
A list is a `Double()` or `Single()` array. Methods take `Double` or `Single`.

## Functions

All functions are shared members of `Verify`. Each function has one form for `Double` and one for `Single`
when the C# page shows both. The table gives the call and the result type. The sections below say what each function does.

The table has one line for each function. The `Single` forms have the same name.

| Function | Visual Basic call | Result |
|---|---|---|
| `abs_error` | `Verify.AbsError` | `Double` |
| `check` | `Verify.Check` | `Boolean` |
| `class` | `Verify.Class` | `FloatClass` |
| `class_match` | `Verify.ClassMatch` | `Boolean` |
| `error_bin` | `Verify.ErrorBin` | `Long` |
| `first_passing` | `Verify.FirstPassing` | `Long?` |
| `l2_norm` | `Verify.L2Norm` | `Double` |
| `list` | `Verify.List` | `String()` |
| `max_abs_error` | `Verify.MaxAbsError` | `AbsMaximum` |
| `parse_expect` | `Verify.ParseExpect` | `Expect` |
| `parse_f32` | `Verify.ParseF32` | `Single` |
| `parse_f64` | `Verify.ParseF64` | `Double` |
| `parse_table` | `Verify.ParseTable` | `Table` |
| `read_file` | `Verify.ReadFile` | `String` |
| `rel_error` | `Verify.RelError` | `Double` |
| `rel_l2_error` | `Verify.RelL2Error` | `Double` |
| `rel_max_error` | `Verify.RelMaxError` | `Double` |
| `ulp_distance` | `Verify.UlpDistance` | `ULong?` |
| `ulp_error` | `Verify.UlpError` | `Double` |
| `ulp_size` | `Verify.UlpSize` | `Double` |
| `write_markdown` | `Verify.WriteMarkdown` | `Long` |
| `write_repr_f64` | `Verify.WriteReprF64` | `Long` |
| `write_summary` | `Verify.WriteSummary` | `Long` |
| `x_bin` | `Verify.XBin` | `XBinResult` |

### abs_error

**In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

**Visual Basic:**

```vb
Function Verify.AbsError(expected As Double, got As Double) As Double
Function Verify.AbsError(expected As Single, got As Single) As Single
```

**Inputs:** `expected` and `got`: two finite floats of the same type.

**Result:** `|got - expected|`, in the same type, rounded once.

**It fails when:** `expected` or `got` is NaN or infinite (`InvalidInput`, name `expected` or `got`). The error is larger than the largest finite float (`NoValue`).

### check

**In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

**Visual Basic:**

```vb
Function Verify.Check(tolerance As Tolerance, expected As Double, got As Double) As Boolean
Function Verify.Check(tolerance As ToleranceF32, expected As Single, got As Single) As Boolean
```

**Inputs:** `tolerance`: a `Tolerance`. `expected` and `got`: two floats of the same type. NaN and infinity are allowed.

**Result:** `true` when the case passes, else `false`. When a value is NaN or infinite, the answer is the result of `class_match`.

**It fails when:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`InvalidInput`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`InvalidInput`, name `expected`).

### class

**In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

**Visual Basic:**

```vb
Function Verify.Class(x As Double) As FloatClass
Function Verify.Class(x As Single) As FloatClass
```

**Inputs:** `x`: a float of type `f32` or `f64`. Any value is allowed.

**Result:** one of `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`.

**It fails when:** it never fails.

### class_match

**In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

**Visual Basic:**

```vb
Function Verify.ClassMatch(expected As Double, got As Double) As Boolean
Function Verify.ClassMatch(expected As Single, got As Single) As Boolean
```

**Inputs:** `expected` and `got`: two floats of the same type. Any value is allowed.

**Result:** `true` or `false`. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.

**It fails when:** it never fails.

### error_bin

**In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

**Visual Basic:**

```vb
Function Verify.ErrorBin(bins As Long, ulps As ULong?) As Long
```

**Inputs:** `bins`: the number of groups, from 3 to 66. `ulps`: the ULP distance, a whole number, or `None` when there is no distance.

**Result:** the group number from 0 to `bins - 1`. A distance of 0 goes in group 0. A distance of 1 goes in group 1, a distance of 2 or 3 in group 2, and so on. Large distances go in group `bins - 2`. `None` goes in group `bins - 1`.

**It fails when:** `bins` is below 3 or above 66 (`InvalidInput`, name `bins`).

### first_passing

**In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

**Visual Basic:**

```vb
Function Verify.FirstPassing(tiers As ReadOnlySpan(Of Tolerance), expected As Double, got As Double) As Long?
Function Verify.FirstPassing(tiers As ReadOnlySpan(Of ToleranceF32), expected As Single, got As Single) As Long?
```

**Inputs:** `tiers`: a list of tolerances that is not empty. `expected` and `got`: two floats of the same type.

**Result:** the position of the first tier that passes (the first tier is 0), or `None` when no tier passes.

**It fails when:** the list is empty (`InvalidInput`, name `tiers`). A tier fails in `check`. The first such error is returned at once.

### l2_norm

**In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

**Visual Basic:**

```vb
Function Verify.L2Norm(x As ReadOnlySpan(Of Double)) As Double
Function Verify.L2Norm(x As ReadOnlySpan(Of Single)) As Single
```

**Inputs:** `x`: a list of floats that is not empty. Each value must be finite. For a complex list, give the real and imaginary parts one after the other.

**Result:** the square root of the sum of the squares of the values, in the type of the list.

**It fails when:** the list is empty, or a value is NaN or infinite (`InvalidInput`, name `x`). The norm is too large for the type (`NoValue`).

### list

**In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

**Visual Basic:**

```vb
Function Verify.List(text As String, separator As Char) As String()
Function Verify.List(text As String, separator As Rune) As String()
```

**Inputs:** `text`: the items with a separator between them. The text `-` is the empty list. `separator`: the character `,` or `;`.

**Result:** the items, one by one, as text.

**It fails when:** `separator` is not `,` or `;` (`InvalidInput`, name `separator`). An item is empty (`InvalidInput`, name `text`).

### max_abs_error

**In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

**Visual Basic:**

```vb
Function Verify.MaxAbsError(expected As ReadOnlySpan(Of Double), got As ReadOnlySpan(Of Double)) As AbsMaximum
Function Verify.MaxAbsError(expected As ReadOnlySpan(Of Single), got As ReadOnlySpan(Of Single)) As AbsMaximumF32
```

**Inputs:** `expected`: the right values, finite and not empty. They may all be 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** a pair: the largest `|got_i - expected_i|` and the first position (from 0) where it occurs.

**It fails when:** `expected` is empty or not finite, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A difference is too large (`NoValue`).

### parse_expect

**In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

**Visual Basic:**

```vb
Function Verify.ParseExpect(text As String) As Expect
```

**Inputs:** `text`: one of `-` (no error), `NoValue`, `Io`, `InvalidInput:<name>` (the name has letters, digits and `_`) or `Format:<line>` (a whole number without a leading 0).

**Result:** the matching `Expect` value.

**It fails when:** the text is none of these forms (`InvalidInput`, name `text`).

### parse_f32

**In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

**Visual Basic:**

```vb
Function Verify.ParseF32(text As String) As Single
```

**Inputs:** `text`: a number in the same forms as for `parse_f64`.

**Result:** the nearest `f32` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

### parse_f64

**In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

**Visual Basic:**

```vb
Function Verify.ParseF64(text As String) As Double
```

**Inputs:** `text`: a number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. Upper and lower case are both allowed.

**Result:** the nearest `f64` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

### parse_table

**In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

**Visual Basic:**

```vb
Function Verify.ParseTable(text As String) As Table
```

**Inputs:** `text`: the text of the table. Lines that start with `#` at the top are the header. The next line names the columns. The names must not be empty or repeated. Each later line is a record with the same number of fields. A `#` line after the column line is a comment.

**Result:** a `Table` that points into `text`. It gives the header lines, the columns and the records.

**It fails when:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`Format`, with the line number).

### read_file

**In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

**Visual Basic:**

```vb
Function Verify.ReadFile(path As String) As String
```

**Inputs:** `path`: the path of the file. The file must be UTF-8 text.

**Result:** the text of the file.

**It fails when:** the file cannot be read or is not UTF-8 text (`Io`).

### rel_error

**In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

**Visual Basic:**

```vb
Function Verify.RelError(expected As Double, got As Double) As Double
Function Verify.RelError(expected As Single, got As Single) As Single
```

**Inputs:** `expected` and `got`: two finite floats of the same type. `expected` must not be 0.

**Result:** `|got - expected| / |expected|`, in the same type.

**It fails when:** a value is NaN or infinite (`InvalidInput`, name `expected` or `got`). `expected` is 0 (`InvalidInput`, name `expected`). The result is too large (`NoValue`).

### rel_l2_error

**In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

**Visual Basic:**

```vb
Function Verify.RelL2Error(expected As ReadOnlySpan(Of Double), got As ReadOnlySpan(Of Double)) As Double
Function Verify.RelL2Error(expected As ReadOnlySpan(Of Single), got As ReadOnlySpan(Of Single)) As Single
```

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the l2 norm of `got - expected` divided by the l2 norm of `expected`.

**It fails when:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A norm or the quotient is too large (`NoValue`).

### rel_max_error

**In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

**Visual Basic:**

```vb
Function Verify.RelMaxError(expected As ReadOnlySpan(Of Double), got As ReadOnlySpan(Of Double)) As Double
Function Verify.RelMaxError(expected As ReadOnlySpan(Of Single), got As ReadOnlySpan(Of Single)) As Single
```

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the largest `|got_i - expected_i|` divided by the largest `|expected_i|`.

**It fails when:** the same input rules fail as for `rel_l2_error` (`InvalidInput`). A difference or the quotient is too large (`NoValue`).

### ulp_distance

**In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

**Visual Basic:**

```vb
Function Verify.UlpDistance(a As Double, b As Double) As ULong?
Function Verify.UlpDistance(a As Single, b As Single) As ULong?
```

**Inputs:** `a` and `b`: two floats of the same type (`f32` or `f64`). Any value is allowed, also NaN and infinity.

**Result:** the number of floats between `a` and `b`, as a whole number from 0 up. No result (`None`) when a value is NaN, or when exactly one value is infinite, or when the two infinities have opposite signs. The values +0 and -0 count as the same number.

**It fails when:** it never fails. It gives no result in the cases above.

### ulp_error

**In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

**Visual Basic:**

```vb
Function Verify.UlpError(oracle As Double, got As Double) As Double
Function Verify.UlpError(oracle As Double, got As Single) As Double
```

**Inputs:** `oracle`: the exact answer, as `f64`. It must be finite and not larger than the largest value of the type of `got`. `got`: the result to check, `f32` or `f64`. It must be finite.

**Result:** `|got - oracle|` divided by the size of one step of the type at `|oracle|`, as `f64`.

**It fails when:** `oracle` is NaN, infinite or too large for the type (`InvalidInput`, name `oracle`). `got` is NaN or infinite (`InvalidInput`, name `got`). The result is too large for `f64` (`NoValue`).

### ulp_size

**In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

**Visual Basic:**

```vb
Function Verify.UlpSize(x As Double) As Double
Function Verify.UlpSize(x As Single) As Single
```

**Inputs:** `x`: a float of type `f32` or `f64`. It must be finite (not NaN, not infinity). The sign does not change the result.

**Result:** the distance from `|x|` to the next larger float, in the type of `x`. At 0 it is the smallest positive float.

**It fails when:** `x` is NaN or infinite (`InvalidInput`, name `x`).

### write_markdown

**In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

**Visual Basic:**

```vb
Function Verify.WriteMarkdown(writer As Writer, title As String, score As Score) As Long
Function Verify.WriteMarkdown(writer As Writer, title As String, score As ScoreF32) As Long
```

**Inputs:** `w`: where to write the text. `title`: the name of the table. `score`: the score to write.

**Result:** a Markdown table with the cases, the passes of each tier, the fails, the worst errors and the histogram.

**It fails when:** the writer `w` gives an error.

### write_repr_f64

**In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

**Visual Basic:**

```vb
Function Verify.WriteReprF64(writer As Writer, x As Double) As Long
```

**Inputs:** `w`: where to write the text. `x`: any `f64`.

**Result:** text in the form of Python `repr`, for example `0.1`, `100.0`, `1e-05`, `nan` or `-inf`.

**It fails when:** the writer `w` gives an error.

### write_summary

**In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

**Visual Basic:**

```vb
Function Verify.WriteSummary(writer As Writer, score As Score) As Long
Function Verify.WriteSummary(writer As Writer, score As ScoreF32) As Long
```

**Inputs:** `w`: where to write the text (anything that takes text). `score`: the score to write.

**Result:** the line has the counts, the worst errors and the histogram, with `;` between the parts.

**It fails when:** the writer `w` gives an error.

### x_bin

**In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

**Visual Basic:**

```vb
Function Verify.XBin(axis As Axis, bins As Long, x As Double) As XBinResult
```

**Inputs:** `axis`: `Linear { lo, hi }` or `Log10 { lo, hi }`. `lo` and `hi` are finite, and `hi` is larger than `lo`. For `Linear`, `hi - lo` is finite. For `Log10`, `lo` is larger than 0. `bins`: the number of groups, from 1 to 65536. `x`: the input value, any `f64`.

**Result:** `Bin(i)` with `i` from 0 to `bins - 1`, or `Under` (below `lo`), `Over` (above `hi`) or `Nan`. The value `hi` goes in the last bin.

**It fails when:** `lo`, `hi` or `bins` is outside its range (`InvalidInput`, name `lo`, `hi` or `bins`).

## Other calls

The assembly has more calls than the table shows, for example `SignedUlpError`, `MinAbs`, `L1Norm` and `GrowthFit`.
They have the same names and the same meaning as in the page
[C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md).

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
