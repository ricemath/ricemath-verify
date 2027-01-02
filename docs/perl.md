# Math::RiceMath::Verify, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

`ricemath-verify` is a small library that helps you check a number that a program gives you. A program that does maths on a computer often gives an answer that is a little wrong. The error is small, because a computer keeps only a limited number of digits. This library tells you how big the error is, and if the error is small enough for your purpose. Test writers use it to check maths code, for example a library that computes square roots or Fourier transforms. Here is an example. You write a function that must give 2.0, and it gives 2.0000000000000004. The library tells you that the two numbers are 2 steps apart, and that the answer passes a limit of 4 steps.

This page is for the Perl module `Math::RiceMath::Verify`. It calls the C library of this project through `FFI::Platypus`.

## Install

Install the shared C library before you install the Perl module. Download a release from
[ricemath-verify releases](https://github.com/ricemath/ricemath-verify/releases). Set
`RICEMATH_VERIFY_LIB` to the library path. You can also install the library in a system library folder.

Install the Perl module from CPAN with `cpanm Math::RiceMath::Verify`. See the
[Math::RiceMath::Verify page on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Verify).

- Use Perl 5.20 or newer, with the module `FFI::Platypus` 2.00 or newer. The tests use `Test2::V0`.
- The module calls the shared C library of this project. It works on Linux and macOS.
- To build the C library from source, run this command from the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-verify-capi
```

- The module loads `target/release/libricemath_verify_capi.so` (`.dylib` on macOS). Set `RICEMATH_VERIFY_LIB` to the path of the library to use another file.
- Use the module from your script with `-Iperl/lib`, or add `perl/lib` to `PERL5LIB`. Import the names that you need:

```text
use Math::RiceMath::Verify qw(abs_error ulp_distance);
```

## Quick start

This program gets five results. Then it catches two errors with `eval` and `->isa`. Run it from the repository root, after the build of the Install section:

```sh
perl -Iperl/lib perl/examples/example.pl
```

```perl
#!/usr/bin/env perl
# Copyright (c) 2026 Kevin J. Rice
use 5.020;
use strict;
use warnings;

use Carp qw(croak);

use Math::RiceMath::Verify qw(abs_error ulp_distance l2_norm parse_f64 rel_error_f32 max_abs_error);

printf "abs_error(1, 1.25) = %.15g\n", abs_error( 1.0, 1.25 );
my $distance = ulp_distance( 1.0, 1.0000000000000002 );
printf "ulp_distance(1, 1 + eps) = %s present %d\n", $distance // 'undef',
    defined $distance ? 1 : 0;
printf "l2_norm({3, 4}) = %.15g\n",      l2_norm( [ 3.0, 4.0 ] );
printf "parse_f64(\"2.5\") = %.15g\n",   parse_f64('2.5');
printf "rel_error_f32(1, 1.1) = %.6g\n", rel_error_f32( 1.0, 1.1 );

if ( !eval { parse_f64('2.5x'); 1 } ) {
    my $error = $@;
    croak $error if !( ref $error && $error->isa('Math::RiceMath::Verify::Error') );
    printf "parse_f64(\"2.5x\") code %d kind %d (%s)\n", $error->status, $error->kind,
        $error->kind_name;
    printf "position %d field \"%s\" reason \"%s\"\n", $error->position, $error->field,
        $error->reason;
}
if ( !eval { max_abs_error( [ 3.0, 4.0 ], [ 3.0, 4.0, 5.0 ] ); 1 } ) {
    my $error = $@;
    croak $error if !( ref $error && $error->isa('Math::RiceMath::Verify::Error::InvalidInput') );
    printf "max_abs_error with 2 and 3 values: code %d kind %s position %d field \"%s\"\n",
        $error->status, $error->kind_name, $error->position, $error->field;
}
```

<!-- expected output of perl/examples/example.pl -->
```text
abs_error(1, 1.25) = 0.25
ulp_distance(1, 1 + eps) = 1 present 1
l2_norm({3, 4}) = 5
parse_f64("2.5") = 2.5
rel_error_f32(1, 1.1) = 0.1
parse_f64("2.5x") code 257 kind 1 (invalid_input)
position 1 field "text" reason "invalid f64 text"
max_abs_error with 2 and 3 values: code 769 kind invalid_input position 3 field "got"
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
| [`class`](#class) | Tells you what kind of number a float is. |
| [`class_match`](#class_match) | Tells you if the got value is the right kind of number. |
| [`abs_error`](#abs_error) | Tells you how far the got value is from the expected value. |
| [`rel_error`](#rel_error) | Tells you the error as a share of the expected value. |
| [`ulp_distance`](#ulp_distance) | Tells you how many steps lie between two floats. |
| [`ulp_size`](#ulp_size) | Tells you the size of one step at a number. |
| [`ulp_error`](#ulp_error) | Tells you the error of a result in steps, with a fraction. |
| [`signed_ulp_error`](#signed_ulp_error) | Tells you the error of a result in steps, with a fraction and a sign. |
| [`max_ulp_error`](#max_ulp_error) | Tells you the largest error of a list of results in steps, with a fraction, and where it is. |
| [`check`](#check) | Tells you if a result is close enough to the expected value. |
| [`first_passing`](#first_passing) | Tells you the first tolerance in a list that accepts a result. |
| [`min_abs`](#min_abs) | Tells you the smallest absolute limit that accepts a result. |
| [`min_rel`](#min_rel) | Tells you the smallest relative limit that accepts a result. |
| [`l2_norm`](#l2_norm) | Tells you the length of a list of numbers. |
| [`l1_norm`](#l1_norm) | Tells you the size of a list of numbers as the sum of the absolute values. |
| [`rel_l2_error`](#rel_l2_error) | Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. |
| [`rel_l1_error`](#rel_l1_error) | Tells you the error of a list of results as a share of the size of the right list, using the sum of the absolute values. |
| [`rel_max_error`](#rel_max_error) | Tells you the worst single error in a list, as a share of the largest right answer. |
| [`max_abs_error`](#max_abs_error) | Tells you the largest plain error in a list and where it is. |
| [`max_ulp_distance`](#max_ulp_distance) | Tells you the largest ULP distance in a list of results, and where it is. |
| [`merge_histograms`](#merge_histograms) | Adds the counts of one error histogram to another. |
| [`histogram_total`](#histogram_total) | Tells you how many cases an error histogram holds. |
| [`error_quantile`](#error_quantile) | Tells you the first error bin at a given rank. |
| [`write_summary`](#write_summary) | Writes the score as one short line of text. |
| [`write_markdown`](#write_markdown) | Writes the score as a table for a person to read. |
| [`parse_table`](#parse_table) | Reads a table of test data from text. |
| [`read_file`](#read_file) | Reads a file into text. |
| [`parse_f64`](#parse_f64) | Reads a decimal number from text and gives a 64-bit float. |
| [`parse_f32`](#parse_f32) | Reads a decimal number from text and gives a 32-bit float. |
| [`growth_fit`](#growth_fit) | Fits a line to the error of a function against the size of the problem, on a log scale. |



These five functions have no export in the C library.

### `class`

**In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

- **Call:** `class($x)`. For single precision, call `class_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | the float to classify | any value |

- **Result:** integer code from 0 (NaN) to 8 (positive infinity), in the same order as the Go `Class` values.
- **Errors:**

- None. This function gives no error.

- **Example:**

```perl
use Math::RiceMath::Verify qw(class);
my $c = class(0.0);
print "class = $c\n";
```

Output:

```text
class = 5
```

- **Method:** It reads the sign, exponent and fraction bits of `x`.

### `class_match`

**In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

- **Call:** `class_match($expected, $got)`. For single precision, call `class_match_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | number | none | the right value | any value |
| `got` | number | none | the value to check | any value |

- **Result:** integer: 1 when the classes match, else 0.
- **Errors:**

- None. This function gives no error.

- **Example:**

```perl
use Math::RiceMath::Verify qw(class_match);
printf "match = %s\n", class_match( 1.0, 2.5 ) ? 'true' : 'false';
```

Output:

```text
match = true
```

- **Method:** It compares the classes of the two values.

### `abs_error`

**In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

- **Call:** `abs_error($expected, $got)`. For single precision, call `abs_error_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | number | input units | the right value | finite |
| `got` | number | input units | the value to check | finite |

- **Result:** number, in input units: `|got - expected|`.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `expected or got`: The value is NaN or infinite. Give a finite value.
- `Math::RiceMath::Verify::Error::NoValue`: The error is larger than the largest finite float. Use smaller values.

- **Example:**

```perl
use Math::RiceMath::Verify qw(abs_error);
printf "abs_error = %.10g\n", abs_error( 1.0, 1.25 );
```

Output:

```text
abs_error = 0.25
```

- **Method:** One subtraction, then the absolute value.

### `rel_error`

**In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

- **Call:** `rel_error($expected, $got)`. For single precision, call `rel_error_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | number | input units | the right value | finite, not 0 |
| `got` | number | input units | the value to check | finite |

- **Result:** number, no unit: `|got - expected| / |expected|`.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `expected or got`: The value is NaN or infinite, or `expected` is 0. Give finite values, and a non-zero `expected`.
- `Math::RiceMath::Verify::Error::NoValue`: The result is too large for the type. Use smaller differences.

- **Example:**

```perl
use Math::RiceMath::Verify qw(rel_error);
printf "rel_error = %.10g\n", rel_error( 2.0, 2.5 );
```

Output:

```text
rel_error = 0.25
```

- **Method:** One subtraction and one division. It halves the values first when the difference would overflow.

### `ulp_distance`

**In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

- **Call:** `ulp_distance($a, $b)`. For single precision, call `ulp_distance_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | none | the first float | any value |
| `b` | number | none | the second float | any value |

- **Result:** integer in ULP steps, or `undef` in the cases where Go gives `false`.
- **Errors:**

- None. This function gives no error.

- **Example:**

```perl
use Math::RiceMath::Verify qw(ulp_distance);
my $distance = ulp_distance( 1.0, 1.0000000000000002 );
printf "distance = %d, defined = %s\n", $distance, defined $distance ? 'true' : 'false';
```

Output:

```text
distance = 1, defined = true
```

- **Method:** It puts the floats in one order by their bit patterns, and it subtracts the two positions.

### `ulp_size`

**In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

- **Call:** `ulp_size($x)`. For single precision, call `ulp_size_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | input units | the float to measure at | finite; the sign does not matter |

- **Result:** number, in input units: the same distance.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `x`: `x` is NaN or infinite. Give a finite value.

- **Example:**

```perl
use Math::RiceMath::Verify qw(ulp_size);
printf "ulp_size = %.10g\n", ulp_size(1.0);
```

Output:

```text
ulp_size = 2.220446049e-16
```

- **Method:** It reads the exponent of `x` from its bit pattern and builds the power of two that is the step.

### `ulp_error`

**In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

- **Call:** `ulp_error($oracle, $got)`. For single precision, call `ulp_error_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `oracle` | number | input units | the exact answer | finite, not larger than the largest value of the type of `got` |
| `got` | number | input units | the result to check | finite |

- **Result:** number, in fractional ULPs.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `oracle`: `oracle` is NaN, infinite or too large for the type. Give a finite value in range.
- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `got`: `got` is NaN or infinite. Give a finite value.
- `Math::RiceMath::Verify::Error::NoValue`: The result is too large for `float64`.

- **Example:**

```perl
use Math::RiceMath::Verify qw(ulp_error);
printf "ulp_error = %.10g\n", ulp_error( 1.0, 1.0000000000000002 );
```

Output:

```text
ulp_error = 1
```

- **Method:** It divides the difference by the exact power of two that is the step at the oracle.

### `signed_ulp_error`

**In plain words:** Tells you the error of a result in steps, with a fraction and a sign. Use it when you want to know if the result is above or below the exact answer.

- **Call:** `signed_ulp_error($oracle, $got)`. For single precision, call `signed_ulp_error_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `oracle` | number | input units | the exact answer | finite, not larger than the largest value of the type of `got` |
| `got` | number | input units | the result to check | finite |

- **Result:** number, in fractional ULPs, with a sign.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `oracle or got`: The value is NaN, infinite or (for `oracle`) too large for the type. Give a finite value in range.
- `Math::RiceMath::Verify::Error::NoValue`: The result is too large for `float64`.

- **Example:**

```perl
use Math::RiceMath::Verify qw(signed_ulp_error);
printf "signed_ulp_error = %.10g\n", signed_ulp_error( 1.0, 0.9999999999999999 );
```

Output:

```text
signed_ulp_error = -0.5
```

- **Method:** It divides the signed difference by the exact power of two that is the step at the oracle.

### `max_ulp_error`

**In plain words:** Tells you the largest error of a list of results in steps, with a fraction, and where it is.

- **Call:** `max_ulp_error(\@oracle, \@got)`. For single precision, call `max_ulp_error_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `oracle` | array ref | input units | the exact answers | finite; same length as `got` |
| `got` | array ref | input units | the results to check | finite |

- **Result:** hash ref: `value` (fractional ULPs) and `index` (zero-based).
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `oracle or got`: The lengths differ, or a value is NaN, infinite or out of range. Give lists of the same length with finite values.

- **Example:**

```perl
use Math::RiceMath::Verify qw(max_ulp_error);
my $r = max_ulp_error( [ 1, 2, 4 ], [ 1, 2.0000000000000004, 4 ] );
printf "max_ulp_error = %.10g at %d\n", $r->{value}, $r->{index};
```

Output:

```text
max_ulp_error = 1 at 1
```

- **Method:** It calls `UlpError` on each pair and keeps the largest.

### `check`

**In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

- **Call:** `check($tolerance, $expected, $got)`. For single precision, call `check_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tolerance` | hash ref | - | the accepted error | from `NewAbsRel` or `NewUlps`; in Perl a hash ref with `kind`, `abs`, `rel`, `ulps` |
| `expected` | number | input units | the right value | NaN and infinity are allowed |
| `got` | number | input units | the value to check | NaN and infinity are allowed |

- **Result:** integer: 1 when the case passes, else 0.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `abs or rel`: The tolerance has a limit that is NaN, infinite or below 0. Fix the tolerance.
- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `expected`: The tolerance has only a relative limit and `expected` is 0. Add an absolute limit.

- **Example:**

```perl
use Math::RiceMath::Verify qw(check);
my $tolerance = { kind => 0, abs => 1e-9, rel => 1e-9 };
printf "pass = %s\n", check( $tolerance, 1.0, 1.0000000001 ) ? 'true' : 'false';
```

Output:

```text
pass = true
```

- **Method:** It compares the ULP distance with `n`, or the error with `abs + rel * |expected|`.

### `first_passing`

**In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

- **Call:** `first_passing(\@tiers, $expected, $got)`. For single precision, call `first_passing_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tiers` | array ref | - | tolerances from strict to loose | not empty |
| `expected` | number | input units | the right value | any value |
| `got` | number | input units | the value to check | any value |

- **Result:** tier index (the first tier is 0), or `undef` when no tier passes.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `tiers`: The list is empty. Give at least one tier.
- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `abs, rel or expected`: A tier fails in `Check`. The first such error is returned at once. Fix that tier.

- **Example:**

```perl
use Math::RiceMath::Verify qw(first_passing);
my @tiers = ( { kind => 1, ulps => 0 }, { kind => 1, ulps => 4 } );
my $index = first_passing( \@tiers, 1.0, 1.0000000000000007 );
printf "first passing tier = %d, found = %s\n", $index, defined $index ? 'true' : 'false';
```

Output:

```text
first passing tier = 1, found = true
```

- **Method:** It calls `Check` for each tier in order and stops at the first pass.

### `min_abs`

**In plain words:** Tells you the smallest absolute limit that accepts a result. It is the same as the absolute error.

- **Call:** `min_abs($expected, $got)`. For single precision, call `min_abs_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | number | input units | the right value | finite |
| `got` | number | input units | the value to check | finite |

- **Result:** number, in input units.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `expected or got`: The value is NaN or infinite. Give a finite value.
- `Math::RiceMath::Verify::Error::NoValue`: The error is too large for the type.

- **Example:**

```perl
use Math::RiceMath::Verify qw(min_abs);
printf "min_abs = %.10g\n", min_abs( 1.0, 1.25 );
```

Output:

```text
min_abs = 0.25
```

- **Method:** It calls `AbsError`.

### `min_rel`

**In plain words:** Tells you the smallest relative limit that accepts a result. It is the same as the relative error.

- **Call:** `min_rel($expected, $got)`. For single precision, call `min_rel_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | number | input units | the right value | finite |
| `got` | number | input units | the value to check | finite |

- **Result:** number, no unit.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `expected or got`: A value is NaN or infinite. Give a finite value.
- `Math::RiceMath::Verify::Error::NoValue`: The result is too large for the type.

- **Example:**

```perl
use Math::RiceMath::Verify qw(min_rel);
printf "min_rel = %.10g\n", min_rel( 2.0, 2.5 );
```

Output:

```text
min_rel = 0.25
```

- **Method:** It calls `RelError` for a non-zero `expected`.

### `l2_norm`

**In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

- **Call:** `l2_norm(\@x)`. For single precision, call `l2_norm_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref | input units | the list of values | finite, not empty |

- **Result:** number, in input units.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `x`: The list is empty, or a value is NaN or infinite. Give a finite, non-empty list.
- `Math::RiceMath::Verify::Error::NoValue`: The norm is too large for the type.

- **Example:**

```perl
use Math::RiceMath::Verify qw(l2_norm);
printf "l2_norm = %.10g\n", l2_norm( [ 3, 4 ] );
```

Output:

```text
l2_norm = 5
```

- **Method:** It sums the squares, then takes the square root.

### `l1_norm`

**In plain words:** Tells you the size of a list of numbers as the sum of the absolute values.

- **Call:** `l1_norm(\@x)`. For single precision, call `l1_norm_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | array ref | input units | the list of values | finite, not empty |

- **Result:** number, in input units.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `x`: The list is empty, or a value is NaN or infinite. Give a finite, non-empty list.
- `Math::RiceMath::Verify::Error::NoValue`: The norm is too large for the type.

- **Example:**

```perl
use Math::RiceMath::Verify qw(l1_norm);
printf "l1_norm = %.10g\n", l1_norm( [ 3, -4 ] );
```

Output:

```text
l1_norm = 7
```

- **Method:** It sums the absolute values.

### `rel_l2_error`

**In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

- **Call:** `rel_l2_error(\@expected, \@got)`. For single precision, call `rel_l2_error_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | array ref | input units | the right values | finite, not empty, not all 0 |
| `got` | array ref | input units | the values to check | finite; same length as `expected` |

- **Result:** number, no unit.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `expected or got`: `expected` is empty, not finite or all 0, or `got` has another length or is not finite. Fix the lists.
- `Math::RiceMath::Verify::Error::NoValue`: A norm or the quotient is too large for the type.

- **Example:**

```perl
use Math::RiceMath::Verify qw(rel_l2_error);
printf "rel_l2_error = %.10g\n", rel_l2_error( [ 3, 4 ], [ 3, 4.5 ] );
```

Output:

```text
rel_l2_error = 0.1
```

- **Method:** It takes the l2 norm of the difference and divides by the l2 norm of `expected`.

### `rel_l1_error`

**In plain words:** Tells you the error of a list of results as a share of the size of the right list, using the sum of the absolute values.

- **Call:** `rel_l1_error(\@expected, \@got)`. For single precision, call `rel_l1_error_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | array ref | input units | the right values | finite, not empty, not all 0 |
| `got` | array ref | input units | the values to check | finite; same length as `expected` |

- **Result:** number, no unit.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `expected or got`: `expected` is empty, not finite or all 0, or `got` has another length or is not finite. Fix the lists.
- `Math::RiceMath::Verify::Error::NoValue`: A norm or the quotient is too large for the type.

- **Example:**

```perl
use Math::RiceMath::Verify qw(rel_l1_error);
printf "rel_l1_error = %.10g\n", rel_l1_error( [ 2, 2 ], [ 2, 2.5 ] );
```

Output:

```text
rel_l1_error = 0.125
```

- **Method:** It takes the l1 norm of the difference and divides by the l1 norm of `expected`.

### `rel_max_error`

**In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

- **Call:** `rel_max_error(\@expected, \@got)`. For single precision, call `rel_max_error_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | array ref | input units | the right values | finite, not empty, not all 0 |
| `got` | array ref | input units | the values to check | finite; same length as `expected` |

- **Result:** number, no unit.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `expected or got`: `expected` is empty, not finite or all 0, or `got` has another length or is not finite. Fix the lists.
- `Math::RiceMath::Verify::Error::NoValue`: A norm or the quotient is too large for the type.

- **Example:**

```perl
use Math::RiceMath::Verify qw(rel_max_error);
printf "rel_max_error = %.10g\n", rel_max_error( [ 1, 2 ], [ 1, 2.5 ] );
```

Output:

```text
rel_max_error = 0.25
```

- **Method:** It divides the largest difference by the largest expected magnitude.

### `max_abs_error`

**In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

- **Call:** `max_abs_error(\@expected, \@got)`. For single precision, call `max_abs_error_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | array ref | input units | the right values | finite, not empty; may all be 0 |
| `got` | array ref | input units | the values to check | finite; same length as `expected` |

- **Result:** hash ref: `value` (input units) and `index` (zero-based).
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `expected or got`: `expected` is empty or not finite, or `got` has another length or is not finite. Fix the lists.
- `Math::RiceMath::Verify::Error::NoValue`: A difference is too large for the type.

- **Example:**

```perl
use Math::RiceMath::Verify qw(max_abs_error);
my $r = max_abs_error( [ 1, 2, 3 ], [ 1, 2.5, 3 ] );
printf "max_abs_error = %.10g at %d\n", $r->{value}, $r->{index};
```

Output:

```text
max_abs_error = 0.5 at 1
```

- **Method:** It scans the pairs and keeps the largest difference.

### `max_ulp_distance`

**In plain words:** Tells you the largest ULP distance in a list of results, and where it is.

- **Call:** `max_ulp_distance(\@expected, \@got)`. For single precision, call `max_ulp_distance_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `expected` | array ref | input units | the right values | same length as `got` |
| `got` | array ref | input units | the values to check | same length as `expected` |

- **Result:** hash ref: `value` (ULP steps) and `index` (zero-based).
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `expected or got`: The lists have different lengths, or a pair has no ULP distance (for example a NaN). Fix the lists.

- **Example:**

```perl
use Math::RiceMath::Verify qw(max_ulp_distance);
my $r = max_ulp_distance( [ 1, 2, 3 ], [ 1, 2.0000000000000004, 3 ] );
printf "max_ulp_distance = %d at %d\n", $r->{value}, $r->{index};
```

Output:

```text
max_ulp_distance = 1 at 1
```

- **Method:** It calls `UlpDistance` on each pair and keeps the largest.

### `merge_histograms`

**In plain words:** Adds the counts of one error histogram to another and gives you the 35 counts.

- **Call:** `merge_histograms(\%axis, \@cases, \%from, \@from_cases)`. For single precision, call `merge_histograms_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `axis` | hash ref | none | `kind` (0 linear, 1 log10), `lo`, `hi` of the first histogram | finite bounds |
| `cases` | array ref | none | hash refs with `x` and `ulps` (`undef` is no distance) | any length |
| `from` | hash ref | none | the axis of the second histogram | equal to `axis` |
| `from_cases` | array ref | none | the cases of the second histogram | any length |

- **Result:** array ref of 35 integers: 32 cells row by row (4 input bins by 8 error bins), then under, over and NaN.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `from`: The two axes are not equal. Use the same axis for both.

- **Example:**

```perl
use Math::RiceMath::Verify qw(merge_histograms);
my $axis = { kind => 0, lo => 0, hi => 4 };
my $r = merge_histograms( $axis, [ { x => 0.5, ulps => 0 } ], $axis, [ { x => 0.5, ulps => 0 } ] );
printf "cell 0 = %d\n", $r->[0];
```

Output:

```text
cell 0 = 2
```

- **Method:** It builds both histograms in the C library, adds the second into the first and copies the counts.

### `histogram_total`

**In plain words:** Tells you how many cases an error histogram holds.

- **Call:** `histogram_total(\%axis, \@cases)`. For single precision, call `histogram_total_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `axis` | hash ref | none | `kind`, `lo`, `hi` | finite bounds |
| `cases` | array ref | none | hash refs with `x` and `ulps` | any length |

- **Result:** integer, the total of all cells and of the under, over and NaN counts (saturated at the largest 64-bit value).
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `axis`: The axis is not valid. Fix the bounds.

- **Example:**

```perl
use Math::RiceMath::Verify qw(histogram_total);
my $axis = { kind => 0, lo => 0, hi => 4 };
my $n = histogram_total( $axis, [ { x => 0.5, ulps => 0 }, { x => -1, ulps => undef } ] );
printf "total = %d\n", $n;
```

Output:

```text
total = 2
```

- **Method:** It builds the histogram in the C library and adds all counts.

### `error_quantile`

**In plain words:** Tells you the first error bin at a given rank of the cases.

- **Call:** `error_quantile(\%axis, \@cases, $num, $den)`. For single precision, call `error_quantile_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `axis` | hash ref | none | `kind`, `lo`, `hi` | finite bounds |
| `cases` | array ref | none | hash refs with `x` and `ulps` | any length |
| `num` | integer | none | numerator of the quantile | not more than `den` |
| `den` | integer | none | denominator of the quantile | more than zero |

- **Result:** the zero-based error bin at rank max(1, ceil(num * n / den)), or `undef` when no case is counted.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `den`: The denominator is zero. Use a denominator above zero.
- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `num`: The numerator is more than the denominator. Use a quantile from 0 to 1.

- **Example:**

```perl
use Math::RiceMath::Verify qw(error_quantile);
my $axis = { kind => 0, lo => 0, hi => 4 };
my $bin = error_quantile( $axis, [ { x => 0.5, ulps => 0 } ], 1, 1 );
printf "bin = %d\n", $bin;
```

Output:

```text
bin = 0
```

- **Method:** It builds the histogram in the C library and walks the error bins until the running count reaches the rank.

### `write_summary`

**In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

- **Call:** `write_summary($writer, $score)`. For single precision, call `write_summary_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w` | code ref | - | where to write the text | a Perl writer receives byte chunks |
| `score` | hash ref | - | the score to write | in Perl: `tiers` (three tolerances), `axis`, `lo`, `hi` and `cases` |

- **Result:** integer: the number of bytes written.
- **Errors:**

- `Math::RiceMath::Verify::Error::Io`: The writer gave an error. Go returns that error as the writer gave it, not as one of the four kinds. In Perl it is an `Io` error.
- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `score`: The score is not valid. Fix its fields.

- **Example:**

```perl
use Math::RiceMath::Verify qw(write_summary);
my $score = {
    tiers => [ { kind => 1, ulps => 0 }, { kind => 1, ulps => 2 }, { kind => 1, ulps => 2 } ],
    axis  => 0, lo => 0, hi => 10,
    cases => [
        { index => 0, input => 1.0, expected => 1.0, got => 1.0 },
        { index => 1, input => 2.0, expected => 2.0, got => 2.0000000000000004 },
    ],
};
my $text = q{};
write_summary( sub { $text .= $_[0] }, $score );
print +( split /;/, $text )[0], "\n";
```

Output:

```text
cases=2
```

- **Method:** It writes each count in a fixed order.

### `write_markdown`

**In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

- **Call:** `write_markdown($writer, $title, $score)`. For single precision, call `write_markdown_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w` | code ref | - | where to write the text | a Perl writer receives byte chunks |
| `title` | string | - | the name of the table | any text |
| `score` | hash ref | - | the score to write | as for `write_summary` |

- **Result:** integer: the number of bytes written.
- **Errors:**

- `Math::RiceMath::Verify::Error::Io`: The writer gave an error. Go returns that error as the writer gave it. In Perl it is an `Io` error.
- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `score`: The score is not valid. Fix its fields.

- **Example:**

```perl
use Math::RiceMath::Verify qw(write_markdown);
my $score = {
    tiers => [ { kind => 1, ulps => 0 }, { kind => 1, ulps => 2 }, { kind => 1, ulps => 2 } ],
    axis  => 0, lo => 0, hi => 10,
    cases => [
        { index => 0, input => 1.0, expected => 1.0, got => 1.0 },
        { index => 1, input => 2.0, expected => 2.0, got => 2.0000000000000004 },
    ],
};
my $text = q{};
write_markdown( sub { $text .= $_[0] }, 'demo', $score );
print +( split /\n/, $text )[0], "\n";
```

Output:

```text
## demo
```

- **Method:** It writes one table row for each measure.

### `parse_table`

**In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

- **Call:** `parse_table($text)`. For single precision, call `parse_table_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | string | - | the text of the table | `#` lines at the top are the header; then one line of column names (not empty, not repeated); then records with tab-separated fields |

- **Result:** hash ref with three counts (integers): `columns` is the number of columns, `header` is the number of `#` header lines, and `records` is the number of data lines.
- **Errors:**

- `Math::RiceMath::Verify::Error::Format`: A line has a wrong form: no column line, an empty or repeated column name, or a record with the wrong number of fields. Fix the text at that line.

- **Example:**

```perl
use Math::RiceMath::Verify qw(parse_table);
my $table = parse_table("# demo\nx\ty\n1\t2\n3\t4\n");
printf "columns = %d, records = %d\n", $table->{columns}, $table->{records};
```

Output:

```text
columns = 2, records = 2
```

- **Method:** It reads the text line by line and checks each line.

### `read_file`

**In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

- **Call:** `read_file($path)`. For single precision, call `read_file_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `path` | string | - | the path of the file | UTF-8 text |

- **Result:** the file bytes, as a string.
- **Errors:**

- `Math::RiceMath::Verify::Error::Io`: The file is missing, unreadable or not UTF-8. Check the path and the file.

- **Example:**

```perl
use Math::RiceMath::Verify qw(read_file);
use File::Temp qw(tempfile);
my ( $fh, $path ) = tempfile( UNLINK => 1 );
print {$fh} "x\n1\n";
close $fh;
printf "%d bytes\n", length read_file($path);
```

Output:

```text
4 bytes
```

- **Method:** It reads the whole file and checks that it is UTF-8.

### `parse_f64`

**In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

- **Call:** `parse_f64($text)`. For single precision, call `parse_f64_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | string | - | a number in the usual form | for example `1.5`, `-2e10`, `inf` or `nan`; upper and lower case are allowed |

- **Result:** number: the nearest float to the number.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `text`: The text is not a number. Fix the text.

- **Example:**

```perl
use Math::RiceMath::Verify qw(parse_f64);
printf "parse_f64 = %.10g\n", parse_f64('2.5');
```

Output:

```text
parse_f64 = 2.5
```

- **Method:** It uses the number reader of the Go standard library for float64.

### `parse_f32`

**In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

- **Call:** `parse_f32($text)`. For single precision, call `parse_f32_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `text` | string | - | a number in the usual form | for example `1.5`, `-2e10`, `inf` or `nan`; upper and lower case are allowed |

- **Result:** number: the nearest float to the number.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `text`: The text is not a number. Fix the text.

- **Example:**

```perl
use Math::RiceMath::Verify qw(parse_f32);
printf "parse_f32 = %.10g\n", parse_f32('2.5');
```

Output:

```text
parse_f32 = 2.5
```

- **Method:** It uses the number reader of the Go standard library for float32.

### `growth_fit`

**In plain words:** Fits a line to the error of a function against the size of the problem, on a log scale. The slope tells you how fast the error grows.

- **Call:** `growth_fit(\@sizes, \@errors)`. For single precision, call `growth_fit_f32` with the same arguments: it converts the inputs to binary32.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sizes` | array ref | problem size | the sizes of the problems | finite, above 0; same length as `errors` |
| `errors` | array ref | input units | the measured errors | finite, above 0 |

- **Result:** hash ref: `exponent` (the slope) and `intercept`.
- **Errors:**

- `Math::RiceMath::Verify::Error::InvalidInput`, `field` = `sizes or errors`: A list is too short, has another length, or has a value that is not finite or not above 0. Fix the lists.
- `Math::RiceMath::Verify::Error::NoValue`: The fit is not finite.

- **Example:**

```perl
use Math::RiceMath::Verify qw(growth_fit);
my $fit = growth_fit( [ 1, 2, 4, 8 ], [ 2, 4, 8, 16 ] );
printf "slope = %.6g, intercept = %.6g\n", $fit->{exponent}, $fit->{intercept};
```

Output:

```text
slope = 1, intercept = 1
```

- **Method:** It makes a least-squares line through the points (log2 size, log2 error).

### `error_bin`

**In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

`error_bin($bins, $ulps, $present)` returns a zero-based error bin. Supply a bin count from 3 to 66 and an unsigned 64-bit distance; presence 0 means no distance and 1 means a present distance. Invalid bin counts raise `InvalidInput`.

### `x_bin`

**In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

`x_bin({kind => 0, lo => 0, hi => 1}, $bins, $x)` returns `{kind, index}`. Axis kind 0 is linear and 1 is log10. Result kinds are bin (0), under (1), over (2), and NaN (3); the index is zero-based. Invalid endpoints or bin counts raise `InvalidInput`.

### `parse_expect`

**In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

`parse_expect($text)` returns `{kind, name, line}`. Kinds are value (0), NoValue (1), InvalidInput (2), Format (3), and Io (4). The borrowed C name is copied into a Perl string. Invalid tokens raise `InvalidInput`.

### `list`

**In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

`list($text, $separator)` takes a Unicode separator code point and returns an array reference of copied strings. `-` means an empty list. Invalid separators and malformed lists raise library errors with the failing field.

### `write_repr_f64`

**In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

`write_repr_f64($writer, $x)` sends UTF-8 chunks to the writer callback and returns the byte count. It accepts all doubles, including signed zero, infinities and NaN. A callback failure raises `Format`.

## Errors

A call that fails throws an object. Catch it with `eval`, then test it with `->isa`. A wrong number of arguments dies with a `croak` message that is not an object.

| Class | Meaning |
|---|---|
| `Math::RiceMath::Verify::Error` | The base class of every error below. |
| `...::Error::InvalidInput` | An argument is outside its range. |
| `...::Error::NoValue` | The arguments are valid, but the result is not finite. |
| `...::Error::Format` | Table text is malformed. |
| `...::Error::Io` | A file cannot be read, a file is not UTF-8, or a writer threw an exception. |
| `...::Error::NullPointer`, `...::Error::Panic`, `...::Error::UnknownError` | An internal fault of the C library (kinds 5 to 7). |
| `...::Error::LibraryNotFound` | The shared C library did not load. The message has the explicit and the default path. |

The readers of an error object are `status` (the code of the C library), `kind`, `kind_name`, `position`, `field` and `reason`. The readers `expected`, `found`, `index`, `expected_value` and `found_value` return `undef` unless the C library marks them present. The `position` is the number of the argument that failed, counted from 1.

```perl
if ( !eval { parse_f64('2.5x'); 1 } ) {
    my $error = $@;
    print $error->kind_name, "\n" if ref $error && $error->isa('Math::RiceMath::Verify::Error');
}
```

## Number types

- The plain names use double precision (binary64). The names with `_f32` convert the inputs to single precision (binary32) first.
- A number is a Perl number. A vector is an array ref. Text is a Perl string and goes to the C library as UTF-8.
- A tolerance is a hash ref with `kind` (0 for absolute and relative, 1 for ULPs), `abs`, `rel` and `ulps`. A missing field is 0.
- A score is a hash ref with `tiers` (three tolerances), `axis` (0 linear, 1 log10), `lo`, `hi` and `cases`. A case is a hash ref with `index`, `input`, `expected` and `got`.
- A writer is a code ref that gets byte chunks. An exception that it throws becomes an `Io` error.
- A function that may have no result gives `undef`: `ulp_distance` and `first_passing`.

## Accuracy

The module adds no formula of its own. It passes the numbers to the C library, and the C library calls the Rust core of this project. The result is the result of that core, in binary64 or binary32.

The Perl tests replay the reference rows of the project through the module and compare each result with the bound of its row. The test files do not record a largest error. They check each result against its bound.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-verify/blob/main/CHANGELOG.md).

- **0.1.2:** the Perl distribution is on CPAN. Run `cpanm Math::RiceMath::Verify`. You can also build the module from a checkout. This page explains the library and each function in plain words.
- **0.1.1:** the version number is 0.1.1 in all packages. The module `Math::RiceMath::Verify` has version 0.1.1.
- **0.1.0:** first release of the library, as the Rust crate `ricemath-verify`.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-verify/issues).

## Technical notes

This part is for people who work on the module.

- `perl/` is the distribution `Math-RiceMath-Verify`. `FFI::Platypus` calls the existing shared C library. There is no XS build and no second copy of the formulas. Perl owns the argument buffers and copies the result and the error detail before it returns. The C boundary rules are in [docs/c-api.md](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md).
- The gate runs these steps over every `.pm`, `.t`, `.pl` and `Makefile.PL` file under `perl/`: `perl -c` and `podchecker`; `perlcritic` at severity 3 with `perl/.perlcriticrc`; `perltidy` with `perl/.perltidyrc` (no change); and `prove -I perl/lib -r perl/t`.
- A lint exception is written as `## no critic (Policy::Name) -- reason`, with a named policy and a reason. The gate rejects an exception without them.
- `perl/t/20-docs.t` runs the first example and compares its output with the block after the marker. `perl/t/22-pages.t` runs each other example block of this page and compares its output with the block after it. `perl/t/21-dist.t` runs `perl Makefile.PL`, `make distcheck` and `make dist` in a temporary copy.
- The standalone binary32 representation writer has no Perl wrapper. Histogram operations are replayed separately from their shared data.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
