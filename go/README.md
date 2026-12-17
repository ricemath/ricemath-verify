# verify, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md)

`ricemath-verify` is a small library that helps you check a number that a program gives you. A program that does maths on a computer often gives an answer that is a little wrong. The error is small, because a computer keeps only a limited number of digits. This library tells you how big the error is, and if the error is small enough for your purpose. Test writers use it to check maths code, for example a library that computes square roots or Fourier transforms. Here is an example. You write a function that must give 2.0, and it gives 2.0000000000000004. The library tells you that the two numbers are 2 steps apart, and that the answer passes a limit of 4 steps.

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/verify.svg)](https://pkg.go.dev/ricemath.com/verify)

This page is for the Go package `verify` (module `ricemath.com/verify`). It is a port of the Rust crate `ricemath-verify` of this repository. It calculates the error of a computed number: absolute error, relative error and ULP distance. It also has tolerances, histograms, test tables and reports. It has every function of the library, 36 in all.

## Install

Run this command in your module:

```sh
go get ricemath.com/verify@latest
```

- Use Go 1.24 or newer. This is the `go` line of `go.mod`.
- The package is pure Go. It needs no cgo and no other module. It uses only the Go standard library.
- It runs on every platform that Go supports. The project builds it for `linux/arm64`, `darwin/arm64`, `windows/amd64`, `js/wasm` and `linux/s390x`.
- Import the package with this line:

```text
import verify "ricemath.com/verify"
```

See [INSTALL.md](INSTALL.md) for a fixed version, offline builds and work from a clone.

## Quick start

A program that gets a result:

```go
package main

import (
	"fmt"
	"log"

	verify "ricemath.com/verify"
)

func main() {
	expected, got := 1.0, 1.0000000000000002
	abs, err := verify.AbsError(expected, got)
	if err != nil {
		log.Fatal(err)
	}
	distance, _ := verify.UlpDistance(expected, got)
	fmt.Printf("abs_error = %.10g, ulp_distance = %d\n", abs, distance)
}
```

Output:

```text
abs_error = 2.220446049e-16, ulp_distance = 1
```

A program that classifies a float:

```go
package main

import (
	"fmt"

	verify "ricemath.com/verify"
)

func main() {
	x := 0.0
	fmt.Printf("class(%.10g) = %s\n", x, verify.NewClass(x))
}
```

Output:

```text
class(0) = +zero
```

A program that shows an error:

```go
package main

import (
	"errors"
	"fmt"
	"math"

	verify "ricemath.com/verify"
)

func main() {
	_, err := verify.UlpSize(math.Inf(1))
	fmt.Printf("invalid input = %t\n", errors.Is(err, verify.ErrInvalidInput))
	var invalid *verify.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("argument = %s, reason = %s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("%v\n", err)
}
```

Output:

```text
invalid input = true
argument = x, reason = must be finite
invalid input x: must be finite
```

## Functions

Words to know:

- **Float:** a number that a computer stores with a fixed number of digits. This library uses the two common sizes: 32 bits (`f32`) and 64 bits (`f64`).
- **Expected value:** the answer that you know is right.
- **Got value:** the answer that your program gave.
- **Absolute error:** the distance between the expected value and the got value.
- **Relative error:** the absolute error divided by the size of the expected value. It shows the error as a share of the answer.
- **ULP:** "unit in the last place". It is the distance from one float to the next float. It is a natural ruler for float errors.
- **ULP distance:** the number of floats between two values. A distance of 0 means the two values are equal.
- **Tolerance:** the error that you accept. A tolerance can be an absolute and relative limit, or a number of ULPs.
- **Tier:** one tolerance in a list. A list of tiers goes from strict to loose.
- **Class:** the kind of a float: zero, normal, subnormal (very small), infinite or NaN ("not a number").
- **NaN:** the value that a computer gives for a result that has no number, for example 0 divided by 0.
- **Norm:** one number that gives the size of a list of numbers (a vector).
- **Vector:** a list of numbers.
- **Histogram:** a table of counts. This library counts how many test cases fall in each group of input value and error size.
- **Bin:** one group in a histogram.
- **Axis:** the scale of the input values of a histogram. It is linear (equal steps) or logarithmic (equal steps of the power of 10).

| Function | What it does |
|---|---|
| [`NewClass`](#newclass) | Tells you what kind of number a float is. |
| [`ClassMatch`](#classmatch) | Tells you if the got value is the right kind of number. |
| [`AbsError`](#abserror) | Tells you how far the got value is from the expected value. |
| [`RelError`](#relerror) | Tells you the error as a share of the expected value. |
| [`UlpDistance`](#ulpdistance) | Tells you how many steps lie between two floats. |
| [`UlpSize`](#ulpsize) | Tells you the size of one step at a number. |
| [`UlpError`](#ulperror) | Tells you the error of a result in steps, with a fraction. |
| [`SignedUlpError`](#signedulperror) | Tells you the error of a result in steps, with a fraction and a sign. |
| [`MaxUlpError`](#maxulperror) | Tells you the largest error of a list of results in steps, with a fraction, and where it is. |
| [`NewAbsRel`](#newabsrel) | Builds a tolerance from an absolute limit and a relative limit. |
| [`NewUlps`](#newulps) | Builds a tolerance from a number of steps. |
| [`Check`](#check) | Tells you if a result is close enough to the expected value. |
| [`FirstPassing`](#firstpassing) | Tells you the first tolerance in a list that accepts a result. |
| [`MinAbs`](#minabs) | Tells you the smallest absolute limit that accepts a result. |
| [`MinRel`](#minrel) | Tells you the smallest relative limit that accepts a result. |
| [`L2Norm`](#l2norm) | Tells you the length of a list of numbers. |
| [`L1Norm`](#l1norm) | Tells you the size of a list of numbers as the sum of the absolute values. |
| [`RelL2Error`](#rell2error) | Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. |
| [`RelL1Error`](#rell1error) | Tells you the error of a list of results as a share of the size of the right list, using the sum of the absolute values. |
| [`RelMaxError`](#relmaxerror) | Tells you the worst single error in a list, as a share of the largest right answer. |
| [`MaxAbsError`](#maxabserror) | Tells you the largest plain error in a list and where it is. |
| [`MaxUlpDistance`](#maxulpdistance) | Tells you the largest ULP distance in a list of results, and where it is. |
| [`NewXBin`](#newxbin) | Tells you in which group an input value falls. |
| [`ErrorBin`](#errorbin) | Tells you in which group an error size falls. |
| [`NewHistogram`](#newhistogram) | Makes an empty histogram. |
| [`MergeHistograms`](#mergehistograms) | Adds the counts of one histogram to another histogram of the same shape. |
| [`HistogramTotal`](#histogramtotal) | Tells you how many cases a histogram holds, with the cases below, above and not a number. |
| [`ErrorQuantile`](#errorquantile) | Tells you the error bin that holds a given share of the cases. |
| [`NewScore`](#newscore) | Makes an empty score for a set of test cases. |
| [`WriteSummary`](#writesummary) | Writes the score as one short line of text. |
| [`WriteMarkdown`](#writemarkdown) | Writes the score as a table for a person to read. |
| [`ParseTable`](#parsetable) | Reads a table of test data from text. |
| [`ReadFile`](#readfile) | Reads a file into text. |
| [`ParseF64`](#parsef64) | Reads a decimal number from text and gives a 64-bit float. |
| [`ParseF32`](#parsef32) | Reads a decimal number from text and gives a 32-bit float. |
| [`ParseExpect`](#parseexpect) | Reads the word that tells which error a test case must give. |
| [`NewList`](#newlist) | Splits a text that holds a list into its items. |
| [`WriteReprF64`](#writereprf64) | Writes a float as the shortest text that gives the same float back. |
| [`WriteReprF32`](#writereprf32) | Writes a single-precision number as the shortest text that gives the same number back. |
| [`GrowthFit`](#growthfit) | Fits a line to the error of a function against the size of the problem, on a log scale. |

### `NewClass`

**In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

- **Call:** `func NewClass[T Float](x T) Class`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | none | the float to classify | any value |

- **Result:** `Class`, a whole-number type from 0 (`ClassNan`) to 8 (`ClassPosInfinite`). `Class.String` gives the name.
- **Errors:**

- None. This function gives no error.

- **Example:**

```go
fmt.Printf("class = %s\n", verify.NewClass(0.0))
```

Output:

```text
class = +zero
```

- **Method:** It reads the sign, exponent and fraction bits of `x`.

### `ClassMatch`

**In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

- **Call:** `func ClassMatch[T Float](expected, got T) bool`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | `T` (`float32` or `float64`) | none | the right value | any value |
| `got` | `T` (`float32` or `float64`) | none | the value to check | any value |

- **Result:** `bool`: `true` when the classes match. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.
- **Errors:**

- None. This function gives no error.

- **Example:**

```go
fmt.Printf("match = %t\n", verify.ClassMatch(1.0, 2.5))
```

Output:

```text
match = true
```

- **Method:** It compares the classes of the two values.

### `AbsError`

**In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

- **Call:** `func AbsError[T Float](expected, got T) (T, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | `T` (`float32` or `float64`) | input units | the right value | finite |
| `got` | `T` (`float32` or `float64`) | input units | the value to check | finite |

- **Result:** `T`, in input units: `|got - expected|`, rounded once.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `expected or got`): The value is NaN or infinite. Give a finite value.
- `ErrNoValue` (`*NoValueError`): The error is larger than the largest finite float. Use smaller values.

- **Example:**

```go
v, err := verify.AbsError(1.0, 1.25)
if err != nil {
	log.Fatal(err)
}
fmt.Printf("abs_error = %.10g\n", v)
```

Output:

```text
abs_error = 0.25
```

- **Method:** One subtraction, then the absolute value.

### `RelError`

**In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

- **Call:** `func RelError[T Float](expected, got T) (T, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | `T` (`float32` or `float64`) | input units | the right value | finite, not 0 |
| `got` | `T` (`float32` or `float64`) | input units | the value to check | finite |

- **Result:** `T`, no unit: `|got - expected| / |expected|`.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `expected or got`): The value is NaN or infinite, or `expected` is 0. Give finite values, and a non-zero `expected`.
- `ErrNoValue` (`*NoValueError`): The result is too large for the type. Use smaller differences.

- **Example:**

```go
v, err := verify.RelError(2.0, 2.5)
if err != nil {
	log.Fatal(err)
}
fmt.Printf("rel_error = %.10g\n", v)
```

Output:

```text
rel_error = 0.25
```

- **Method:** One subtraction and one division. It halves the values first when the difference would overflow.

### `UlpDistance`

**In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

- **Call:** `func UlpDistance[T Float](a, b T) (uint64, bool)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`float32` or `float64`) | none | the first float | any value |
| `b` | `T` (`float32` or `float64`) | none | the second float | any value |

- **Result:** `uint64` in ULP steps, and a `bool`. The `bool` is `false` when a value is NaN, when exactly one value is infinite, or when the infinities have opposite signs. The values +0 and -0 count as the same number.
- **Errors:**

- None. This function gives no error.

- **Example:**

```go
distance, ok := verify.UlpDistance(1.0, math.Nextafter(1.0, 2.0))
fmt.Printf("distance = %d, defined = %t\n", distance, ok)
```

Output:

```text
distance = 1, defined = true
```

- **Method:** It puts the floats in one order by their bit patterns, and it subtracts the two positions.

### `UlpSize`

**In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

- **Call:** `func UlpSize[T Float](x T) (T, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | input units | the float to measure at | finite; the sign does not matter |

- **Result:** `T`, in input units: the distance from `|x|` to the next larger float. At 0 it is the smallest positive float.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `x`): `x` is NaN or infinite. Give a finite value.

- **Example:**

```go
size, err := verify.UlpSize(1.0)
if err != nil {
	log.Fatal(err)
}
fmt.Printf("ulp_size = %.10g\n", size)
```

Output:

```text
ulp_size = 2.220446049e-16
```

- **Method:** It reads the exponent of `x` from its bit pattern and builds the power of two that is the step.

### `UlpError`

**In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

- **Call:** `func UlpError[T Float](oracle float64, got T) (float64, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `oracle` | `float64` | input units | the exact answer | finite, not larger than the largest value of the type of `got` |
| `got` | `T` (`float32` or `float64`) | input units | the result to check | finite |

- **Result:** `float64`, in fractional ULPs: `|got - oracle|` divided by the size of one step at `|oracle|`.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `oracle`): `oracle` is NaN, infinite or too large for the type. Give a finite value in range.
- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `got`): `got` is NaN or infinite. Give a finite value.
- `ErrNoValue` (`*NoValueError`): The result is too large for `float64`.

- **Example:**

```go
e, err := verify.UlpError(1.0, math.Nextafter(1.0, 2.0))
if err != nil {
	log.Fatal(err)
}
fmt.Printf("ulp_error = %.10g\n", e)
```

Output:

```text
ulp_error = 1
```

- **Method:** It divides the difference by the exact power of two that is the step at the oracle.

### `SignedUlpError`

**In plain words:** Tells you the error of a result in steps, with a fraction and a sign. Use it when you want to know if the result is above or below the exact answer.

- **Call:** `func SignedUlpError[T Float](oracle float64, got T) (float64, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `oracle` | `float64` | input units | the exact answer | finite, not larger than the largest value of the type of `got` |
| `got` | `T` (`float32` or `float64`) | input units | the result to check | finite |

- **Result:** `float64`, in fractional ULPs. It is the error of `UlpError` with a sign (the sign of `got - oracle`).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `oracle or got`): The value is NaN, infinite or (for `oracle`) too large for the type. Give a finite value in range.
- `ErrNoValue` (`*NoValueError`): The result is too large for `float64`.

- **Example:**

```go
e, err := verify.SignedUlpError(1.0, 0.9999999999999999)
if err != nil {
	log.Fatal(err)
}
fmt.Printf("signed_ulp_error = %.10g\n", e)
```

Output:

```text
signed_ulp_error = -0.5
```

- **Method:** It divides the signed difference by the exact power of two that is the step at the oracle.

### `MaxUlpError`

**In plain words:** Tells you the largest error of a list of results in steps, with a fraction, and where it is.

- **Call:** `func MaxUlpError[T Float](oracle []float64, got []T) (worst float64, at int, err error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `oracle` | `[]float64` | input units | the exact answers | finite; same length as `got` |
| `got` | `[]T` | input units | the results to check | finite |

- **Result:** `worst` (`float64`, fractional ULPs) and `at` (`int`, zero-based index of the first case with the largest error).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `oracle or got`): The lengths differ, or a value is NaN, infinite or out of range. Give lists of the same length with finite values.

- **Example:**

```go
worst, at, err := verify.MaxUlpError([]float64{1, 2, 4}, []float64{1, 2.0000000000000004, 4})
if err != nil {
	log.Fatal(err)
}
fmt.Printf("max_ulp_error = %.10g at %d\n", worst, at)
```

Output:

```text
max_ulp_error = 1 at 1
```

- **Method:** It calls `UlpError` on each pair and keeps the largest.

### `NewAbsRel`

**In plain words:** Builds a tolerance from an absolute limit and a relative limit. Use it when you accept a small error that can grow with the size of the answer.

- **Call:** `func NewAbsRel[T Float](abs, rel T) (Tolerance[T], error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `abs` | `T` (`float32` or `float64`) | input units | the absolute limit | finite, 0 or more |
| `rel` | `T` (`float32` or `float64`) | none | the relative limit | finite, 0 or more |

- **Result:** `Tolerance[T]` that passes when `|got - expected| <= abs + rel * |expected|`.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `abs or rel`): The limit is NaN, infinite or below 0. Give a finite limit of 0 or more.

- **Example:**

```go
tol, err := verify.NewAbsRel(1e-9, 1e-9)
if err != nil {
	log.Fatal(err)
}
fmt.Printf("kind is abs/rel = %t\n", tol.Kind == verify.ToleranceAbsRel)
```

Output:

```text
kind is abs/rel = true
```

- **Method:** It checks the two limits and stores them.

### `NewUlps`

**In plain words:** Builds a tolerance from a number of steps. Use it when you accept an error of some ULPs.

- **Call:** `func NewUlps[T Float](n uint64) Tolerance[T]`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint64` | ULP steps | the largest accepted ULP distance | 0 to 2^64 - 1 |

- **Result:** `Tolerance[T]` that passes when the ULP distance is `n` or less.
- **Errors:**

- None. This function gives no error.

- **Example:**

```go
tol := verify.NewUlps[float64](4)
fmt.Printf("ulps = %d\n", tol.Ulps)
```

Output:

```text
ulps = 4
```

- **Method:** It stores `n`.

### `Check`

**In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

- **Call:** `func Check[T Float](tolerance Tolerance[T], expected, got T) (bool, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tolerance` | `Tolerance[T]` | - | the accepted error | from `NewAbsRel` or `NewUlps`; in Perl a hash ref with `kind`, `abs`, `rel`, `ulps` |
| `expected` | `T` (`float32` or `float64`) | input units | the right value | NaN and infinity are allowed |
| `got` | `T` (`float32` or `float64`) | input units | the value to check | NaN and infinity are allowed |

- **Result:** `bool`: `true` when the case passes. When a value is NaN or infinite, the answer is the result of `ClassMatch`.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `abs or rel`): The tolerance has a limit that is NaN, infinite or below 0. Fix the tolerance.
- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `expected`): The tolerance has only a relative limit and `expected` is 0. Add an absolute limit.

- **Example:**

```go
tol, err := verify.NewAbsRel(1e-9, 1e-9)
if err != nil {
	log.Fatal(err)
}
ok, err := verify.Check(tol, 1.0, 1.0000000001)
if err != nil {
	log.Fatal(err)
}
fmt.Printf("pass = %t\n", ok)
```

Output:

```text
pass = true
```

- **Method:** It compares the ULP distance with `n`, or the error with `abs + rel * |expected|`.

### `FirstPassing`

**In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

- **Call:** `func FirstPassing[T Float](tiers []Tolerance[T], expected, got T) (index int, found bool, err error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tiers` | `[]Tolerance[T]` | - | tolerances from strict to loose | not empty |
| `expected` | `T` (`float32` or `float64`) | input units | the right value | any value |
| `got` | `T` (`float32` or `float64`) | input units | the value to check | any value |

- **Result:** `index` (`int`, the first tier is 0) and `found` (`bool`; `false` when no tier passes).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `tiers`): The list is empty. Give at least one tier.
- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `abs, rel or expected`): A tier fails in `Check`. The first such error is returned at once. Fix that tier.

- **Example:**

```go
tiers := []verify.Tolerance[float64]{verify.NewUlps[float64](0), verify.NewUlps[float64](4)}
index, found, err := verify.FirstPassing(tiers, 1.0, 1.0000000000000007)
if err != nil {
	log.Fatal(err)
}
fmt.Printf("first passing tier = %d, found = %t\n", index, found)
```

Output:

```text
first passing tier = 1, found = true
```

- **Method:** It calls `Check` for each tier in order and stops at the first pass.

### `MinAbs`

**In plain words:** Tells you the smallest absolute limit that accepts a result. It is the same as the absolute error.

- **Call:** `func MinAbs[T Float](expected, got T) (T, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | `T` (`float32` or `float64`) | input units | the right value | finite |
| `got` | `T` (`float32` or `float64`) | input units | the value to check | finite |

- **Result:** `T`, in input units: the smallest `abs` limit for which `Check` passes.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `expected or got`): The value is NaN or infinite. Give a finite value.
- `ErrNoValue` (`*NoValueError`): The error is too large for the type.

- **Example:**

```go
v, err := verify.MinAbs(1.0, 1.25)
if err != nil {
	log.Fatal(err)
}
fmt.Printf("min_abs = %.10g\n", v)
```

Output:

```text
min_abs = 0.25
```

- **Method:** It calls `AbsError`.

### `MinRel`

**In plain words:** Tells you the smallest relative limit that accepts a result. It is the same as the relative error.

- **Call:** `func MinRel[T Float](expected, got T) (T, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | `T` (`float32` or `float64`) | input units | the right value | finite |
| `got` | `T` (`float32` or `float64`) | input units | the value to check | finite |

- **Result:** `T`, no unit: the smallest `rel` limit for which `Check` passes.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `expected or got`): A value is NaN or infinite. Give a finite value.
- `ErrNoValue` (`*NoValueError`): The result is too large for the type.

- **Example:**

```go
v, err := verify.MinRel(2.0, 2.5)
if err != nil {
	log.Fatal(err)
}
fmt.Printf("min_rel = %.10g\n", v)
```

Output:

```text
min_rel = 0.25
```

- **Method:** It calls `RelError` for a non-zero `expected`.

### `L2Norm`

**In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

- **Call:** `func L2Norm[T Float](x []T) (T, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | input units | the list of values | finite, not empty |

- **Result:** `T`, in input units: the square root of the sum of the squares of the values.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `x`): The list is empty, or a value is NaN or infinite. Give a finite, non-empty list.
- `ErrNoValue` (`*NoValueError`): The norm is too large for the type.

- **Example:**

```go
v, err := verify.L2Norm([]float64{3, 4})
if err != nil {
	log.Fatal(err)
}
fmt.Printf("l2_norm = %.10g\n", v)
```

Output:

```text
l2_norm = 5
```

- **Method:** It sums the squares, then takes the square root.

### `L1Norm`

**In plain words:** Tells you the size of a list of numbers as the sum of the absolute values.

- **Call:** `func L1Norm[T Float](x []T) (T, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | input units | the list of values | finite, not empty |

- **Result:** `T`, in input units: the sum of the absolute values of the values.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `x`): The list is empty, or a value is NaN or infinite. Give a finite, non-empty list.
- `ErrNoValue` (`*NoValueError`): The norm is too large for the type.

- **Example:**

```go
v, err := verify.L1Norm([]float64{3, -4})
if err != nil {
	log.Fatal(err)
}
fmt.Printf("l1_norm = %.10g\n", v)
```

Output:

```text
l1_norm = 7
```

- **Method:** It sums the absolute values.

### `RelL2Error`

**In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

- **Call:** `func RelL2Error[T Float](expected, got []T) (T, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | `[]T` | input units | the right values | finite, not empty, not all 0 |
| `got` | `[]T` | input units | the values to check | finite; same length as `expected` |

- **Result:** `T`, no unit: the l2 norm of `got - expected` divided by the l2 norm of `expected`.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `expected or got`): `expected` is empty, not finite or all 0, or `got` has another length or is not finite. Fix the lists.
- `ErrNoValue` (`*NoValueError`): A norm or the quotient is too large for the type.

- **Example:**

```go
v, err := verify.RelL2Error([]float64{3, 4}, []float64{3, 4.5})
if err != nil {
	log.Fatal(err)
}
fmt.Printf("rel_l2_error = %.10g\n", v)
```

Output:

```text
rel_l2_error = 0.1
```

- **Method:** It takes the l2 norm of the difference and divides by the l2 norm of `expected`.

### `RelL1Error`

**In plain words:** Tells you the error of a list of results as a share of the size of the right list, using the sum of the absolute values.

- **Call:** `func RelL1Error[T Float](expected, got []T) (T, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | `[]T` | input units | the right values | finite, not empty, not all 0 |
| `got` | `[]T` | input units | the values to check | finite; same length as `expected` |

- **Result:** `T`, no unit: the l1 norm of `got - expected` divided by the l1 norm of `expected`.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `expected or got`): `expected` is empty, not finite or all 0, or `got` has another length or is not finite. Fix the lists.
- `ErrNoValue` (`*NoValueError`): A norm or the quotient is too large for the type.

- **Example:**

```go
v, err := verify.RelL1Error([]float64{2, 2}, []float64{2, 2.5})
if err != nil {
	log.Fatal(err)
}
fmt.Printf("rel_l1_error = %.10g\n", v)
```

Output:

```text
rel_l1_error = 0.125
```

- **Method:** It takes the l1 norm of the difference and divides by the l1 norm of `expected`.

### `RelMaxError`

**In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

- **Call:** `func RelMaxError[T Float](expected, got []T) (T, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | `[]T` | input units | the right values | finite, not empty, not all 0 |
| `got` | `[]T` | input units | the values to check | finite; same length as `expected` |

- **Result:** `T`, no unit: the largest `|got_i - expected_i|` divided by the largest `|expected_i|`.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `expected or got`): `expected` is empty, not finite or all 0, or `got` has another length or is not finite. Fix the lists.
- `ErrNoValue` (`*NoValueError`): A norm or the quotient is too large for the type.

- **Example:**

```go
v, err := verify.RelMaxError([]float64{1, 2}, []float64{1, 2.5})
if err != nil {
	log.Fatal(err)
}
fmt.Printf("rel_max_error = %.10g\n", v)
```

Output:

```text
rel_max_error = 0.25
```

- **Method:** It divides the largest difference by the largest expected magnitude.

### `MaxAbsError`

**In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

- **Call:** `func MaxAbsError[T Float](expected, got []T) (worst T, at int, err error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | `[]T` | input units | the right values | finite, not empty; may all be 0 |
| `got` | `[]T` | input units | the values to check | finite; same length as `expected` |

- **Result:** `worst` (`T`, in input units: the largest `|got_i - expected_i|`) and `at` (`int`, zero-based index of its first place).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `expected or got`): `expected` is empty or not finite, or `got` has another length or is not finite. Fix the lists.
- `ErrNoValue` (`*NoValueError`): A difference is too large for the type.

- **Example:**

```go
worst, at, err := verify.MaxAbsError([]float64{1, 2, 3}, []float64{1, 2.5, 3})
if err != nil {
	log.Fatal(err)
}
fmt.Printf("max_abs_error = %.10g at %d\n", worst, at)
```

Output:

```text
max_abs_error = 0.5 at 1
```

- **Method:** It scans the pairs and keeps the largest difference.

### `MaxUlpDistance`

**In plain words:** Tells you the largest ULP distance in a list of results, and where it is.

- **Call:** `func MaxUlpDistance[T Float](expected, got []T) (worst uint64, at int, err error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | `[]T` | input units | the right values | same length as `got` |
| `got` | `[]T` | input units | the values to check | same length as `expected` |

- **Result:** `worst` (`uint64`, ULP steps) and `at` (`int`, zero-based index of its first place).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `expected or got`): The lists have different lengths, or a pair has no ULP distance (for example a NaN). Fix the lists.

- **Example:**

```go
worst, at, err := verify.MaxUlpDistance([]float64{1, 2, 3}, []float64{1, math.Nextafter(2, 3), 3})
if err != nil {
	log.Fatal(err)
}
fmt.Printf("max_ulp_distance = %d at %d\n", worst, at)
```

Output:

```text
max_ulp_distance = 1 at 1
```

- **Method:** It calls `UlpDistance` on each pair and keeps the largest.

### `NewXBin`

**In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

- **Call:** `func NewXBin(axis Axis, bins int, x float64) (XBin, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `axis` | `Axis` | input units | the scale of the input values | from `NewLinearAxis` or `NewLog10Axis`; `lo` and `hi` finite, `hi` above `lo`; for log10, `lo` above 0 |
| `bins` | `int` | bins | the number of groups | 1 to 65536 |
| `x` | `float64` | input units | the input value | any value |

- **Result:** `XBin`: `Kind` is `XBinBin` (with `Index` from 0 to `bins - 1`), `XBinUnder` (below `lo`), `XBinOver` (above `hi`) or `XBinNan`. The value `hi` goes in the last bin.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `lo, hi or bins`): A value is outside its range. Fix the axis or the number of bins.

- **Example:**

```go
bin, err := verify.NewXBin(verify.NewLinearAxis(0, 10), 5, 7.5)
if err != nil {
	log.Fatal(err)
}
fmt.Printf("in a bin = %t, index = %d\n", bin.Kind == verify.XBinBin, bin.Index)
```

Output:

```text
in a bin = true, index = 3
```

- **Method:** It maps `x` to an equal-width bin on the linear or log10 scale.

### `ErrorBin`

**In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

- **Call:** `func ErrorBin(bins int, ulps *uint64) (int, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bins` | `int` | bins | the number of error groups | 3 to 66 |
| `ulps` | `*uint64` | ULP steps | the ULP distance, or `nil` when there is none | any |

- **Result:** `int`, the group number from 0 to `bins - 1`. A distance of 0 goes in group 0, 1 in group 1, 2 or 3 in group 2, and so on. Large distances go in group `bins - 2`. `nil` goes in group `bins - 1`.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `bins`): `bins` is below 3 or above 66. Use a value from 3 to 66.

- **Example:**

```go
ulps := uint64(3)
bin, err := verify.ErrorBin(8, &ulps)
if err != nil {
	log.Fatal(err)
}
fmt.Printf("error bin = %d\n", bin)
```

Output:

```text
error bin = 2
```

- **Method:** It uses the base-2 logarithm of the distance as the group number.

### `NewHistogram`

**In plain words:** Makes an empty histogram. Use it before you count test cases.

- **Call:** `func NewHistogram[T Float](axis Axis, xBins, yBins int) (*Histogram[T], error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `axis` | `Axis` | input units | the scale of the input values | the rules of `NewXBin` |
| `xBins` | `int` | bins | the number of input bins | 1 to 65536 |
| `yBins` | `int` | bins | the number of error bins | 3 to 66 |

- **Result:** `*Histogram[T]` with all counts at 0. Its methods are `Add`, `Axis`, `Cell`, `Under`, `Over` and `Nan`.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `lo, hi, xBins or yBins`): A value is outside its range. Fix the axis or a size.

- **Example:**

```go
h, err := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)
if err != nil {
	log.Fatal(err)
}
ulps := uint64(1)
h.Add(3.0, &ulps)
fmt.Printf("cell(1, 1) = %d, under = %d\n", h.Cell(1, 1), h.Under())
```

Output:

```text
cell(1, 1) = 1, under = 0
```

- **Method:** It checks the axis and the sizes and makes a zero grid.

### `MergeHistograms`

**In plain words:** Adds the counts of one histogram to another histogram of the same shape.

- **Call:** `func MergeHistograms[T Float](into, from *Histogram[T]) error`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `into` | `*Histogram[T]` | cases | the histogram that receives the counts | same axis and sizes as `from` |
| `from` | `*Histogram[T]` | cases | the histogram to add | same axis and sizes as `into` |

- **Result:** none. `into` holds the sum of the counts.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `axis or sizes`): The two histograms have a different axis or different sizes. Make them with the same arguments.

- **Example:**

```go
a, _ := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)
b, _ := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)
zero := uint64(0)
a.Add(1.0, &zero)
b.Add(9.0, &zero)
if err := verify.MergeHistograms(a, b); err != nil {
	log.Fatal(err)
}
fmt.Printf("total = %d\n", verify.HistogramTotal(a))
```

Output:

```text
total = 2
```

- **Method:** It adds each count of `from` to the same count of `into`.

### `HistogramTotal`

**In plain words:** Tells you how many cases a histogram holds, with the cases below, above and not a number.

- **Call:** `func HistogramTotal[T Float](h *Histogram[T]) uint64`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | `*Histogram[T]` | cases | the histogram | not nil |

- **Result:** `uint64`: the sum of all cells and of the under, over and NaN counts.
- **Errors:**

- None. This function gives no error.

- **Example:**

```go
h, _ := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)
zero := uint64(0)
h.Add(1.0, &zero)
h.Add(20.0, &zero)
fmt.Printf("total = %d\n", verify.HistogramTotal(h))
```

Output:

```text
total = 2
```

- **Method:** It adds all counts.

### `ErrorQuantile`

**In plain words:** Tells you the error bin that holds a given share of the cases. For example, the bin of the median.

- **Call:** `func ErrorQuantile[T Float](h *Histogram[T], num, den uint64) (bin int, ok bool, err error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | `*Histogram[T]` | cases | the histogram | not nil |
| `num` | `uint64` | none | the numerator of the share | `num` not above `den` |
| `den` | `uint64` | none | the denominator of the share | above 0 |

- **Result:** `bin` (`int`, zero-based error bin) and `ok` (`bool`, `false` when the histogram has no cases).
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `num or den`): The share is not between 0 and 1. Give `den` above 0 and `num` not above `den`.

- **Example:**

```go
h, _ := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)
for _, n := range []uint64{0, 0, 1, 3} {
	u := n
	h.Add(1.0, &u)
}
bin, ok, err := verify.ErrorQuantile(h, 1, 2)
if err != nil {
	log.Fatal(err)
}
fmt.Printf("median error bin = %d, ok = %t\n", bin, ok)
```

Output:

```text
median error bin = 0, ok = true
```

- **Method:** It walks the error bins in order until their sum reaches the share.

### `NewScore`

**In plain words:** Makes an empty score for a set of test cases. Use it before you add cases. A score keeps the counts of passes and fails, the worst errors and a histogram.

- **Call:** `func NewScore[T Float](tiers []Tolerance[T], histogram *Histogram[T]) (*Score[T], error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tiers` | `[]Tolerance[T]` | - | tolerances from strict to loose | at least one; finite limits of 0 or more |
| `histogram` | `*Histogram[T]` | - | the histogram that the score fills | not nil |

- **Result:** `*Score[T]`. Its methods are `Add`, `Cases`, `Passed`, `Failed`, `ClassMismatches`, `Unscored`, `MaxUlps`, `MaxAbs`, `Tiers` and `Histogram`.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `tiers`): The list is empty or a tolerance is not valid. Fix the tiers.

- **Example:**

```go
h, _ := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)
score, err := verify.NewScore([]verify.Tolerance[float64]{verify.NewUlps[float64](0)}, h)
if err != nil {
	log.Fatal(err)
}
score.Add(0, 1.0, 1.0, 1.0)
fmt.Printf("cases = %d, passed = %d\n", score.Cases(), score.Passed(0))
```

Output:

```text
cases = 1, passed = 1
```

- **Method:** It checks the tiers and stores them with the histogram.

### `WriteSummary`

**In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

- **Call:** `func WriteSummary[T Float](w io.Writer, score *Score[T]) error`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w` | `io.Writer` | - | where to write the text | a Perl writer receives byte chunks |
| `score` | `*Score[T]` | - | the score to write | in Perl: `tiers` (three tolerances), `axis`, `lo`, `hi` and `cases` |

- **Result:** none. One line of text goes to `w`: the counts, the worst errors and the histogram, with `;` between the parts.
- **Errors:**

- `ErrIo` (`*IoError`): The writer gave an error. Go returns that error as the writer gave it, not as one of the four kinds. In Perl it is an `Io` error.
- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `score`): The score is not valid. Fix its fields.

- **Example:**

```go
h, _ := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)
tiers := []verify.Tolerance[float64]{verify.NewUlps[float64](0), verify.NewUlps[float64](2)}
score, _ := verify.NewScore(tiers, h)
score.Add(0, 1.0, 1.0, 1.0)
score.Add(1, 2.0, 2.0, math.Nextafter(2.0, 3.0))
var buf bytes.Buffer
if err := verify.WriteSummary(&buf, score); err != nil {
	log.Fatal(err)
}
fmt.Println(buf.String())
```

Output:

```text
cases=2;passed=1,1;failed=0;class=0;unscored=0;max_ulps=1@1;max_abs=0x3cc0000000000000@1;cells=0:0:1,1:1:1;under=0;over=0;nan=0
```

- **Method:** It writes each count in a fixed order.

### `WriteMarkdown`

**In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

- **Call:** `func WriteMarkdown[T Float](w io.Writer, title string, score *Score[T]) error`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w` | `io.Writer` | - | where to write the text | a Perl writer receives byte chunks |
| `title` | `string` | - | the name of the table | any text |
| `score` | `*Score[T]` | - | the score to write | as for `write_summary` |

- **Result:** none. A Markdown table goes to `w`.
- **Errors:**

- `ErrIo` (`*IoError`): The writer gave an error. Go returns that error as the writer gave it. In Perl it is an `Io` error.
- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `score`): The score is not valid. Fix its fields.

- **Example:**

```go
h, _ := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)
tiers := []verify.Tolerance[float64]{verify.NewUlps[float64](0), verify.NewUlps[float64](2)}
score, _ := verify.NewScore(tiers, h)
score.Add(0, 1.0, 1.0, 1.0)
score.Add(1, 2.0, 2.0, math.Nextafter(2.0, 3.0))
var buf bytes.Buffer
if err := verify.WriteMarkdown(&buf, "demo", score); err != nil {
	log.Fatal(err)
}
fmt.Println(buf.String())
```

Output:

```text
## demo

| measure | value |
|---|---|
| cases | 2 |
| tier 1: 0 ULP | 1 |
| tier 2: 2 ULP | 1 |
| failed | 0 |
| class mismatch | 0 |
| no verdict | 0 |
| largest ULP distance | 1 (case 1) |
| largest absolute error | 4.440892098500626e-16 (case 1) |

| input bin | e0 | e1 | e2 | e3 |
|---|---|---|---|---|
| 0 | 1 | 0 | 0 | 0 |
| 1 | 0 | 1 | 0 | 0 |
| 2 | 0 | 0 | 0 | 0 |
| 3 | 0 | 0 | 0 | 0 |
| 4 | 0 | 0 | 0 | 0 |

outside the input range: under 0, over 0, NaN 0

```

- **Method:** It writes one table row for each measure.

### `ParseTable`

**In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

- **Call:** `func ParseTable[T Float](text string) (Table[T], error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `string` | - | the text of the table | `#` lines at the top are the header; then one line of column names (not empty, not repeated); then records with tab-separated fields |

- **Result:** `Table[T]` with `HeaderLines`, `Header`, `ColumnCount`, `Column`, `ColumnName`, `RecordCount` and `Records`.
- **Errors:**

- `ErrFormat` (`*FormatError`, `Line` = the line of the fault): A line has a wrong form: no column line, an empty or repeated column name, or a record with the wrong number of fields. Fix the text at that line.

- **Example:**

```go
table, err := verify.ParseTable[float64]("# demo\nx\ty\n1\t2\n3\t4\n")
if err != nil {
	log.Fatal(err)
}
fmt.Printf("columns = %d, records = %d\n", table.ColumnCount(), table.RecordCount())
```

Output:

```text
columns = 2, records = 2
```

- **Method:** It reads the text line by line and checks each line.

### `ReadFile`

**In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

- **Call:** `func ReadFile(path string) (string, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `path` | `string` | - | the path of the file | UTF-8 text |

- **Result:** `string`, the file text.
- **Errors:**

- `ErrIo` (`*IoError`): The file is missing, unreadable or not UTF-8. Check the path and the file.

- **Example:**

```go
f, err := os.CreateTemp("", "demo-*.tsv")
if err != nil {
	log.Fatal(err)
}
defer os.Remove(f.Name())
_, _ = f.WriteString("x\n1\n")
_ = f.Close()
text, err := verify.ReadFile(f.Name())
if err != nil {
	log.Fatal(err)
}
fmt.Printf("%d bytes\n", len(text))
```

Output:

```text
4 bytes
```

- **Method:** It reads the whole file and checks that it is UTF-8.

### `ParseF64`

**In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

- **Call:** `func ParseF64(text string) (float64, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `string` | - | a number in the usual form | for example `1.5`, `-2e10`, `inf` or `nan`; upper and lower case are allowed |

- **Result:** `float64`: the nearest float64 to the number. A number that is too large gives infinity.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `text`): The text is not a number. Fix the text.

- **Example:**

```go
v, err := verify.ParseF64("2.5")
if err != nil {
	log.Fatal(err)
}
fmt.Printf("parse_f64 = %.10g\n", v)
```

Output:

```text
parse_f64 = 2.5
```

- **Method:** It uses the number reader of the Go standard library for float64.

### `ParseF32`

**In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

- **Call:** `func ParseF32(text string) (float32, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `string` | - | a number in the usual form | for example `1.5`, `-2e10`, `inf` or `nan`; upper and lower case are allowed |

- **Result:** `float32`: the nearest float32 to the number. A number that is too large gives infinity.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `text`): The text is not a number. Fix the text.

- **Example:**

```go
v, err := verify.ParseF32("2.5")
if err != nil {
	log.Fatal(err)
}
fmt.Printf("parse_f32 = %.10g\n", v)
```

Output:

```text
parse_f32 = 2.5
```

- **Method:** It uses the number reader of the Go standard library for float32.

### `ParseExpect`

**In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

- **Call:** `func ParseExpect(text string) (Expect, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `string` | - | the expectation token | `-`, `NoValue`, `Io`, `InvalidInput:<name>` or `Format:<line>` |

- **Result:** `Expect` with `Kind`, `Name` and `Line`. The kind is `ExpectValue`, `ExpectNoValue`, `ExpectInvalidInput`, `ExpectFormat` or `ExpectIo`.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `text`): The text is none of the forms. Use one of the forms.

- **Example:**

```go
e, err := verify.ParseExpect("Format:12")
if err != nil {
	log.Fatal(err)
}
fmt.Printf("format = %t, line = %d\n", e.Kind == verify.ExpectFormat, e.Line)
```

Output:

```text
format = true, line = 12
```

- **Method:** It compares the text with each form.

### `NewList`

**In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

- **Call:** `func NewList(text string, separator rune) (List, error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | `string` | - | the items with a separator between them | `-` is the empty list; no empty item |
| `separator` | `rune` | - | the separator character | `,` or `;` |

- **Result:** `List`. Call `Next` to get each item as a `string` and a `bool` that is `false` at the end.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `separator or text`): The separator is not `,` or `;`, or an item is empty. Fix the argument.

- **Example:**

```go
list, err := verify.NewList("a,b,c", ',')
if err != nil {
	log.Fatal(err)
}
for item, ok := list.Next(); ok; item, ok = list.Next() {
	fmt.Println(item)
}
```

Output:

```text
a
b
c
```

- **Method:** It splits the text at the separator.

### `WriteReprF64`

**In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

- **Call:** `func WriteReprF64(w io.Writer, x float64) error`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w` | `io.Writer` | - | where to write the text | any writer |
| `x` | `float64` | input units | the number to write | any value |

- **Result:** none. The text goes to `w`, in the form of Python `repr`, for example `0.1`, `100.0`, `1e-05`, `nan` or `-inf`.
- **Errors:**

- `ErrIo` (`*IoError`): The writer gave an error. Go returns it as the writer gave it.

- **Example:**

```go
var buf bytes.Buffer
if err := verify.WriteReprF64(&buf, 1e-5); err != nil {
	log.Fatal(err)
}
fmt.Println(buf.String())
```

Output:

```text
1e-05
```

- **Method:** It takes the shortest digits that give `x` back and sets the decimal point.

### `WriteReprF32`

**In plain words:** Writes a single-precision number as the shortest text that gives the same number back.

- **Call:** `func WriteReprF32(w io.Writer, x float32) error`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w` | `io.Writer` | - | where to write the text | any writer |
| `x` | `float32` | input units | the number to write | any value |

- **Result:** none. The text goes to `w`, in the form of Python `repr` for a single-precision number.
- **Errors:**

- `ErrIo` (`*IoError`): The writer gave an error. Go returns it as the writer gave it.

- **Example:**

```go
var buf bytes.Buffer
if err := verify.WriteReprF32(&buf, 0.1); err != nil {
	log.Fatal(err)
}
fmt.Println(buf.String())
```

Output:

```text
0.1
```

- **Method:** It takes the shortest digits that give `x` back as a `float32`.

### `GrowthFit`

**In plain words:** Fits a line to the error of a function against the size of the problem, on a log scale. The slope tells you how fast the error grows.

- **Call:** `func GrowthFit[T Float](sizes, errors []T) (slope, intercept T, err error)`. The same function accepts `float32` and `float64`; single precision uses the same call with `float32` values.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sizes` | `[]T` | problem size | the sizes of the problems | finite, above 0; same length as `errors` |
| `errors` | `[]T` | input units | the measured errors | finite, above 0 |

- **Result:** `slope` and `intercept` (`T`, no unit): the fit in log2 space.
- **Errors:**

- `ErrInvalidInput` (`*InvalidInputError`, `Name` = `sizes or errors`): A list is too short, has another length, or has a value that is not finite or not above 0. Fix the lists.
- `ErrNoValue` (`*NoValueError`): The fit is not finite.

- **Example:**

```go
slope, intercept, err := verify.GrowthFit([]float64{1, 2, 4, 8}, []float64{2, 4, 8, 16})
if err != nil {
	log.Fatal(err)
}
fmt.Printf("slope = %.6g, intercept = %.6g\n", slope, intercept)
```

Output:

```text
slope = 1, intercept = 1
```

- **Method:** It makes a least-squares line through the points (log2 size, log2 error).

## Errors

A function that can fail returns an `error` as its last result. The error is nil when the call worked. There are four kinds of error. Test the kind with `errors.Is`. Read the fields with `errors.As`. Both work through wrapping with `%w`.

| Kind to test with `errors.Is` | Type for `errors.As` | Fields | Text of the error | Cause |
|---|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` | An argument is outside its range. |
| `ErrNoValue` | `*NoValueError` | `Reason` | `no value: {reason}` | The arguments are valid, but the result is not finite. |
| `ErrFormat` | `*FormatError` | `Line`, `Reason` | `format error on line {line}: {reason}` | Table text is malformed. `Line` starts at 1. |
| `ErrIo` | `*IoError` | `Reason` | `input or output error: {reason}` | A file cannot be read, or it is not UTF-8. |

An error that a writer returns passes through unchanged. It is not one of these four kinds.

## Number types

- `Float` is the type set `~float32 | ~float64`. A generic function takes both widths, and each type with one of these underlying types. `float32` is single precision and `float64` is double precision.
- Go can not infer the type in some calls. Give the type then, for example `ParseTable[float64]`.
- `UlpDistance` gives a count of ULP steps as `uint64`. `Check` and `ClassMatch` give a `bool`. A list index is an `int` that starts at 0. Only the line numbers of a table start at 1.
- A result that may be missing has a `bool` next to it. `UlpDistance` returns `false` for a NaN or for unequal infinities. `FirstPassing` and `ErrorQuantile` return an index, a `bool` and an `error`.
- `Class` has nine values, from `ClassNan` to `ClassPosInfinite`. `Tolerance[T]` comes from `NewAbsRel` or `NewUlps`. `Axis` comes from `NewLinearAxis` or `NewLog10Axis`. `XBin`, `Expect` and `List` are small value types of the same package.
- A function that writes takes an `io.Writer` and returns its error.

## Accuracy

The functions follow the steps of the Rust code of this project. Go computes some operations in a different way, so a result can differ from the Rust result in the last bits. The results are not bit for bit the same.

The Go tests replay the reference rows of the project through the Go functions. Each result must stay within the bound of its row, with the same bounds as the Rust tests. A row that needs an exact result gets an exact result. The test files do not record a largest error. They check each result against its bound. These bounds hold for the tested inputs, not for every input.

## Release notes

Newest first. The full list is in [CHANGELOG.md](CHANGELOG.md).

- **0.1.1:** the first Go release. Install it with `go get ricemath.com/verify@latest`.
- **Tags:** each Go release is the git tag `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. Version 0 makes no promise of a stable API.
- **0.1.1 (number):** the version number is 0.1.1 in all packages. The constant `Version` of the Go package has this number.
- **0.1.0:** first release of the library, as the Rust crate `ricemath-verify`. The Go package has the same functions.

## Help

Read the documentation at [pkg.go.dev](https://pkg.go.dev/ricemath.com/verify) and in [docs/go.md](https://github.com/ricemath/ricemath-verify/blob/HEAD/docs/go.md).

The licence is MIT OR Apache-2.0. The texts are in [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-verify/issues).

## Technical notes

This part is for people who work on the package.

- The Go package covers every public Rust function. The Rust names, the Go names and the units are in [docs/go.md](https://github.com/ricemath/ricemath-verify/blob/main/docs/go.md).
- The tests replay the reference tables of the project and run every example of this page. `go/pages_test.go` runs each example block with `go run` and compares its output with the block after it.
- The gate runs `go build`, `go vet`, the formatters and linters, and `go test` (with the race detector when a C compiler exists). It builds for five other targets. It checks that the package has no third-party dependency.
- Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product before the addition, so no processor fuses them.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
