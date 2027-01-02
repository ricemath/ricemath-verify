# ricemath-verify for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

## In plain words

`ricemath-verify` for Ada is a native Ada 2022 port. It tells you how far a computer's answer is from the right answer, and if that error is small enough for your purpose. It has no dependency.

## Install

The package is `ricemath_verify`, version 0.1.2, in the `ada/` folder of the repository. Build the library with the project file `ada/ricemath_verify.gpr`, or add that project file to your own project with `with "ricemath_verify.gpr";`. Use GNAT with Ada 2022 support.

## Example

The example in `ada/examples/ricemath_example.adb` is this program. Its output is the block below.

```ada
--  Example of the Ada package ricemath_verify: the main functions and one error.
--  The output of this program is the example block of docs/ada.md; the gate compares them.

with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;
with Ricemath_Verify.Double;
with Ricemath_Verify.Errors;

procedure Ricemath_Example is

   use Ricemath_Verify.Double;

   procedure Put_Real (Label : String; X : Long_Float) is
   begin
      Ada.Text_IO.Put (Label & " ");
      Ada.Long_Float_Text_IO.Put (X, Fore => 1, Aft => 6, Exp => 0);
      Ada.Text_IO.New_Line;
   end Put_Real;

   Expected : constant Long_Float := 2.0;
   Got      : constant Long_Float := 2.5;
   A        : constant Real_Result := Abs_Error (Expected, Got);
   R        : constant Real_Result := Rel_Error (Expected, Got);
   D        : constant Distance_Result := Ulp_Distance (1.0, Long_Float'Succ (1.0));
   Inf      : Long_Float := Long_Float'Last;
begin
   Inf := Inf * 2.0;
   declare
      Bad : constant Real_Result := Abs_Error (Expected, Inf);
   begin
   Put_Real ("abs_error", A.Value);
   Put_Real ("rel_error", R.Value);
   Ada.Text_IO.Put_Line ("ulp_distance " & Ada.Strings.Fixed.Trim (Interfaces.Unsigned_64'Image (D.Value), Ada.Strings.Left));
   Ada.Text_IO.Put_Line ("class " & Name (Class (Got)));
   if Bad.Ok then
      Put_Real ("abs_error", Bad.Value);
   else
      Ada.Text_IO.Put_Line ("error " & Ricemath_Verify.Errors.Message (Bad.Failure));
   end if;
   end;
end Ricemath_Example;
```

<!-- ada-example-output -->

```text
abs_error 0.500000
rel_error 0.250000
ulp_distance 1
class +normal
error invalid input got: must be finite
```

## Reading an error

Every function returns a record with a discriminant `Ok`. When `Ok` is `True`, the field `Value` holds the result. When it is `False`, the field `Failure` holds an `Error` value, and `Ricemath_Verify.Errors.Message` gives its text. The example above prints the text `invalid input got: must be finite` for an infinite input. No function raises an exception for bad input.

## Functions

Each function is in the package `Ricemath_Verify.Double` for `Long_Float` (IEEE binary64), or in `Ricemath_Verify.Single` for `Float`. Inputs are in the units of the numbers you pass. The results and their units are:

| Ada function | Result units |
|---|---|
| `Class` | classification |
| `Class_Match` | boolean |
| `Abs_Error` | input units |
| `Rel_Error` | dimensionless ratio |
| `Ulp_Distance` | representable ULP steps |
| `Ulp_Size` | input units |
| `Ulp_Error` | fractional ULPs at the oracle |

### ulp_distance

**In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

### ulp_size

**In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

### ulp_error

**In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

### class

**In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

### class_match

**In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

### abs_error

**In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

### rel_error

**In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

### merge_histograms

**In plain words:** Adds the counts of one error histogram to another. Use it to join the results of two runs.

### histogram_total

**In plain words:** Tells you how many cases a histogram holds, in all cells and in the `under`, `over` and `nan` counts.

### error_quantile

**In plain words:** Tells you the first error group at a given share of the cases. Use it to say that half, or 99 in 100, of the cases are in group 3 or lower.

Not in this language: check, error_bin, first_passing, l2_norm, list, max_abs_error, parse_expect, parse_f32, parse_f64, parse_table, read_file, rel_l2_error, rel_max_error, write_markdown, write_repr_f64, write_summary, x_bin

## Additional numeric functions

The generic packages provide these functions for both precisions. Replace `Double` with `Single` in each package name for binary32.

| Ada function | Binary64 package | Result |
| --- | --- | --- |
| `Growth_Fit` | `Ricemath_Verify.Double_Vector` | `P` and `C` for log2(error) = P * log2(size) + C |
| `L1_Norm` | `Ricemath_Verify.Double_Vector` | Sum of absolute values |
| `Rel_L1_Error` | `Ricemath_Verify.Double_Vector` | L1 of differences divided by L1 of expected |
| `Max_Ulp_Distance` | `Ricemath_Verify.Double_Vector` | Largest integer ULP distance and first zero-based position |
| `Max_Ulp_Error` | `Ricemath_Verify.Double_Vector` | Largest fractional ULP error and first zero-based position |
| `Min_Abs` | `Ricemath_Verify.Double_Tolerance` | Smallest passing absolute bound |
| `Min_Rel` | `Ricemath_Verify.Double_Tolerance` | Smallest passing relative bound with absolute bound zero |
| `Signed_Ulp_Error` | `Ricemath_Verify.Double` | Signed fractional ULP error at the oracle |

`Max_Ulp_Error` accepts binary64 oracles in an `Oracle_Vector` for either precision. The maximum records return `Position` counted from zero, and keep the first position on ties. `Growth_Fit` uses centered sums in binary64 and returns coefficients in the input precision. Each result has an `Ok` discriminant and returns an error value on invalid inputs or a nonfinite result.

## Release notes

Version 0.1.2 adds the Ada port with the functions above and the checked example.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
