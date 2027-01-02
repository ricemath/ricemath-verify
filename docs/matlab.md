# ricemath-verify, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

`ricemath-verify` is a small library that helps you check a number that a program gives you. A program that does maths on a computer often gives an answer that is a little wrong. The error is small, because a computer keeps only a limited number of digits. This library tells you how big the error is, and if the error is small enough for your purpose. Test writers use it to check maths code, for example a library that computes square roots or Fourier transforms. Here is an example. You write a function that must give 2.0, and it gives 2.0000000000000004. The library tells you that the two numbers are 2 steps apart, and that the answer passes a limit of 4 steps.

## Install

This language is in this repository. It is in no package registry (no File Exchange upload). Build it from a checkout.
The Octave form is built and tested on Linux. The MATLAB form uses the same C library, but it is not tested here: there is no MATLAB licence on the build host.

**Octave.** From the repository root:

```sh
cargo build --offline --locked --release -p ricemath-verify-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_verify_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_verify_mex.mex
```

Then add the folders to the path. This is the import line:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To make an Octave package, run `build_pkg` from `matlab/pkg/` and install the tarball:

```octave
addpath('matlab/pkg');
tarball = build_pkg(tempdir(), 'target/matlab/ricemath_verify_mex.mex');
pkg('install', '-local', tarball);
pkg('load', 'ricemath-verify');
```

`build_pkg(out_dir, mex_file)` writes a staging folder and `ricemath-verify-<version>.tar.gz` under `out_dir` and nothing into the repository.

**MATLAB.** Build the C library as above. Then build the MEX file in MATLAB and add the same folders to the path:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_verify_capi.a -output ricemath_verify_mex
```

Every function is `ricemath.verify.<name>` in both programs.

**What differs between MATLAB and Octave:**

- The build command is `mex` in MATLAB and `mkoctfile --mex` in Octave.
- Octave can install the code as the package `ricemath-verify`. MATLAB uses the folders on the path.
- Only the Octave form is tested. The MATLAB build is a manual step.
- The call, the inputs, the results and the error identifiers are the same in both.

## Quick start

A program that gets a result:

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.abs_error(1, 3.5));
```

```text
2.5
```

A program that shows an error. The second output `err` holds the error, so the call does not throw:

**Example:**

```matlab
[value, err] = ricemath.verify.ulp_size(Inf);
fprintf('%s %s\n', err.kind_name, err.field);
```

```text
invalid_input x
```

## Functions

Each function is `ricemath.verify.<name>`. Click a name to go to its section.

| Function | MATLAB call |
| --- | --- |
| [`class`](#class) | `ricemath.verify.class(x)` |
| [`class_match`](#class_match) | `ricemath.verify.class_match(expected, got)` |
| [`abs_error`](#abs_error) | `ricemath.verify.abs_error(expected, got)` |
| [`rel_error`](#rel_error) | `ricemath.verify.rel_error(expected, got)` |
| [`ulp_distance`](#ulp_distance) | `ricemath.verify.ulp_distance(a, b)` |
| [`ulp_size`](#ulp_size) | `ricemath.verify.ulp_size(x)` |
| [`parse_f64`](#parse_f64) | `ricemath.verify.parse_f64(text)` |
| [`parse_f32`](#parse_f32) | `ricemath.verify.parse_f32(text)` |
| [`ulp_error`](#ulp_error) | `ricemath.verify.ulp_error(oracle, got)` |
| [`signed_ulp_error`](#signed_ulp_error) | `ricemath.verify.signed_ulp_error(oracle, got)` |
| [`max_ulp_error`](#max_ulp_error) | `ricemath.verify.max_ulp_error(oracle, got)` |
| [`parse_table`](#parse_table) | `ricemath.verify.parse_table(text)` |
| [`read_file`](#read_file) | `ricemath.verify.read_file(path)` |
| [`check`](#check) | `ricemath.verify.check(tolerance, expected, got)` |
| [`first_passing`](#first_passing) | `ricemath.verify.first_passing(tiers, expected, got)` |
| [`min_abs`](#min_abs) | `ricemath.verify.min_abs(expected, got)` |
| [`min_rel`](#min_rel) | `ricemath.verify.min_rel(expected, got)` |
| [`growth_fit`](#growth_fit) | `ricemath.verify.growth_fit(sizes, errors)` |
| [`write_summary`](#write_summary) | `ricemath.verify.write_summary(score)` |
| [`write_markdown`](#write_markdown) | `ricemath.verify.write_markdown(title, score)` |
| [`l2_norm`](#l2_norm) | `ricemath.verify.l2_norm(x)` |
| [`l1_norm`](#l1_norm) | `ricemath.verify.l1_norm(x)` |
| [`rel_l2_error`](#rel_l2_error) | `ricemath.verify.rel_l2_error(expected, got)` |
| [`rel_max_error`](#rel_max_error) | `ricemath.verify.rel_max_error(expected, got)` |
| [`max_abs_error`](#max_abs_error) | `ricemath.verify.max_abs_error(expected, got)` |
| [`rel_l1_error`](#rel_l1_error) | `ricemath.verify.rel_l1_error(expected, got)` |
| [`max_ulp_distance`](#max_ulp_distance) | `ricemath.verify.max_ulp_distance(expected, got)` |
| [`merge_histograms`](#merge_histograms) | `ricemath.verify.merge_histograms(axis, cases, from, from_cases)` |
| [`histogram_total`](#histogram_total) | `ricemath.verify.histogram_total(axis, cases)` |
| [`error_quantile`](#error_quantile) | `ricemath.verify.error_quantile(axis, cases, num, den)` |
| [`version`](#version) | `ricemath.verify.version()` |
| [`error_kind`](#error_kind) | `ricemath.verify.error_kind(code)` |
| [`error_kind_name`](#error_kind_name) | `ricemath.verify.error_kind_name(code)` |

Not in this language: list

Inputs are full real arrays of `double` or `single`. Singleton dimensions broadcast. The functions that work on a list take vectors. Text arguments are char rows. Text results are `uint8` columns, so use `char(result')` to read them. An index in a result starts at 0.

### `class`

- **In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

- **Call:** `ricemath.verify.class(x)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real `double` or `single` array | input units | Value in its own units | any double, including NaN and infinities. |

- **Result:** int32 class code.
- **Errors:** it never fails. Correct the input that the message names.
- **Method:** it reads the sign, exponent and fraction bits of `x`.

**Example:**

```matlab
fprintf('%d\n', ricemath.verify.class(1));
```

```text
7
```

### `class_match`

- **In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

- **Call:** `ricemath.verify.class_match(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected value in its own units | any double, including NaN and infinities. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | any double, including NaN and infinities. |

- **Result:** int32 flag (1 or 0).
- **Errors:** it never fails. Correct the input that the message names.
- **Method:** it compares the classes of the two values.

**Example:**

```matlab
fprintf('%d\n', ricemath.verify.class_match(1, 2));
```

```text
1
```

### `abs_error`

- **In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

- **Call:** `ricemath.verify.abs_error(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected value in its own units | finite double. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | finite double. |

- **Result:** number, `double` (`single` for `single` input). With `single` input the call uses the 32-bit function and the result is `single`.
- **Errors:** `expected` or `got` is NaN or infinite (`ricemath:verify:invalid_input`, name `expected` or `got`). The error is larger than the largest finite float (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** one subtraction, then the absolute value.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.abs_error(1, 3.5));
```

```text
2.5
```

### `rel_error`

- **In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

- **Call:** `ricemath.verify.rel_error(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected value in its own units | finite nonzero double. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | finite double. |

- **Result:** number. With `single` input the call uses the 32-bit function and the result is `single`.
- **Errors:** a value is NaN or infinite (`ricemath:verify:invalid_input`, name `expected` or `got`). `expected` is 0 (`ricemath:verify:invalid_input`, name `expected`). The result is too large (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** one subtraction and one division. It halves the values first when the difference would overflow.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.rel_error(2, 3));
```

```text
0.5
```

### `ulp_distance`

- **In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

- **Call:** `ricemath.verify.ulp_distance(a, b)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | real `double` or `single` array | input units | Value in input units | any double. |
| `b` | real `double` or `single` array | input units | Value in the same units | any double. |

- **Result:** struct: `out` (uint64, the distance) and `present` (int32, 0 when there is no distance).
- **Errors:** it never fails. It gives no result in the cases above. Correct the input that the message names.
- **Method:** it puts the floats in one order by their bit patterns, and it subtracts the two positions.

**Example:**

```matlab
r = ricemath.verify.ulp_distance(2, 2.5);
fprintf('%d %d\n', r.out, r.present);
```

```text
1125899906842624 1
```

### `ulp_size`

- **In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

- **Call:** `ricemath.verify.ulp_size(x)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real `double` or `single` array | input units | Value in input units | finite double. |

- **Result:** number. With `single` input the call uses the 32-bit function and the result is `single`.
- **Errors:** `x` is NaN or infinite (`ricemath:verify:invalid_input`, name `x`). Correct the input that the message names.
- **Method:** it reads the exponent of `x` from its bit pattern and builds the power of two that is the step.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.ulp_size(1));
```

```text
2.22044604925e-16
```

### `parse_f64`

- **In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

- **Call:** `ricemath.verify.parse_f64(text)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | char row | none | Number text in the core grammar. | infinities and NaNs accepted |

- **Result:** number, `double`.
- **Errors:** the text is not a number (`ricemath:verify:invalid_input`, name `text`). Correct the input that the message names.
- **Method:** it uses the number reader of the Rust standard library.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.parse_f64('1.5'));
```

```text
1.5
```

### `parse_f32`

- **In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

- **Call:** `ricemath.verify.parse_f32(text)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | char row | none | Number text in the core grammar. | infinities and NaNs accepted |

- **Result:** `single` number. The result is `single`.
- **Errors:** the text is not a number (`ricemath:verify:invalid_input`, name `text`). Correct the input that the message names.
- **Method:** it uses the number reader of the Rust standard library.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.parse_f32('0.1'));
```

```text
0.10000000149
```

### `ulp_error`

- **In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

- **Call:** `ricemath.verify.ulp_error(oracle, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `oracle` | real `double` or `single` array | input units | Reference in input units | finite double. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | finite double. |

- **Result:** number, `double`. With `single` input the call uses the 32-bit function and the result is `single`.
- **Errors:** `oracle` is NaN, infinite or too large for the type (`ricemath:verify:invalid_input`, name `oracle`). `got` is NaN or infinite (`ricemath:verify:invalid_input`, name `got`). The result is too large for `f64` (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** it divides the difference by the exact power of two that is the step at the oracle.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.ulp_error(1, 1.25));
```

```text
1125899906842624
```

### `signed_ulp_error`

- **In plain words:** Measure signed error in fractional ULPs.

- **Call:** `ricemath.verify.signed_ulp_error(oracle, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `oracle` | real `double` or `single` array | input units | Reference in input units | finite double. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | finite double. |

- **Result:** number, `double`.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `signed_ulp_error`: measure signed error in fractional ULPs.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.signed_ulp_error(1, 0.5));
```

```text
-2251799813685248
```

### `max_ulp_error`

- **In plain words:** Find the largest absolute fractional ULP error.

- **Call:** `ricemath.verify.max_ulp_error(oracle, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `oracle` | real `double` or `single` array | input units | Reference values in input units | nonempty range of finite doubles, row order. |
| `got` | real `double` or `single` array | input units | Computed values in the same units | finite range of equal length, row order. |

- **Result:** struct: `value` (number) and `index` (zero-based index of the first largest error).
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `max_ulp_error`: find the largest absolute fractional ULP error.

**Example:**

```matlab
r = ricemath.verify.max_ulp_error([1 2 3], [1 2.5 3]);
fprintf('%.12g %d\n', r.value, r.index);
```

```text
1125899906842624 1
```

### `parse_table`

- **In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

- **Call:** `ricemath.verify.parse_table(text)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | char row | none | The table text. | a column line first; an empty text gives `format` |

- **Result:** struct: `columns`, `header` (header lines) and `records`, all counts.
- **Errors:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`ricemath:verify:format`, with the line number). Correct the input that the message names.
- **Method:** it reads the text line by line and checks each line.

**Example:**

```matlab
[r, err] = ricemath.verify.parse_table('');
fprintf('%s\n', err.kind_name);
```

```text
format
```

### `read_file`

- **In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

- **Call:** `ricemath.verify.read_file(path)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `path` | char row | none | The path of the file. | the file must exist and be readable |

- **Result:** uint8 column with the bytes of the file.
- **Errors:** the file cannot be read or is not UTF-8 text (`ricemath:verify:io`). Correct the input that the message names.
- **Method:** it calls the file reader of the Rust standard library.

**Example:**

```matlab
text = char(ricemath.verify.read_file('LICENSE-MIT')');
fprintf('%s\n', text(1:11));
```

```text
MIT License
```

### `check`

- **In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

- **Call:** `ricemath.verify.check(tolerance, expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tolerance` | struct | none | The tolerance: fields `kind` (0 absolute and relative, 1 ULPs), `abs`, `rel`, `ulps` (uint64). | `abs` and `rel` finite and not negative |

- **Result:** int32 flag (1 when the tolerance is met).
- **Errors:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`ricemath:verify:invalid_input`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`ricemath:verify:invalid_input`, name `expected`). Correct the input that the message names.
- **Method:** it compares the ULP distance with `n`, or the error with `abs + rel * |expected|`.

**Example:**

```matlab
tol = struct('kind', 0, 'abs', 0.5, 'rel', 0, 'ulps', uint64(0));
fprintf('%d\n', ricemath.verify.check(tol, 1, 1.25));
```

```text
1
```

### `first_passing`

- **In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

- **Call:** `ricemath.verify.first_passing(tiers, expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tiers` | struct array | none | The tolerance tiers, strict first. Each has the fields of `check`. | at least one tier |

- **Result:** struct: `value` (zero-based tier) and `present` (int32, 0 when no tier passes).
- **Errors:** the list is empty (`ricemath:verify:invalid_input`, name `tiers`). A tier fails in `check`. The first such error is returned at once. Correct the input that the message names.
- **Method:** it calls `check` for each tier in order and stops at the first pass.

**Example:**

```matlab
tiers = struct('kind', {0, 0}, 'abs', {0.01, 0.5}, 'rel', {0, 0}, 'ulps', {uint64(0), uint64(0)});
r = ricemath.verify.first_passing(tiers, 1, 1.25);
fprintf('%d %d\n', r.value, r.present);
```

```text
1 1
```

### `min_abs`

- **In plain words:** Find the smallest absolute tolerance that accepts a result.

- **Call:** `ricemath.verify.min_abs(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected value in its own units | finite double. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | finite double. |

- **Result:** number.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `min_abs`: find the smallest absolute tolerance that accepts a result.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.min_abs(1, 1.25));
```

```text
0.25
```

### `min_rel`

- **In plain words:** Find the smallest relative tolerance that accepts a result.

- **Call:** `ricemath.verify.min_rel(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected value in its own units | finite double. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | finite double. |

- **Result:** number.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `min_rel`: find the smallest relative tolerance that accepts a result.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.min_rel(4, 5));
```

```text
0.25
```

### `growth_fit`

- **In plain words:** Fit the growth of error with size.

- **Call:** `ricemath.verify.growth_fit(sizes, errors)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sizes` | real `double` or `single` array | none | Sizes, unitless | finite positive doubles, row order. |
| `errors` | real `double` or `single` array | ULPs | Errors in ULPs | finite nonnegative range of equal length, row order. |

- **Result:** struct: `exponent` and `intercept`.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `growth_fit`: fit the growth of error with size.

**Example:**

```matlab
r = ricemath.verify.growth_fit([1 2 4 8], [1 2 4 8]);
fprintf('%.6f %.6f\n', r.exponent, r.intercept);
```

```text
1.000000 0.000000
```

### `write_summary`

- **In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

- **Call:** `ricemath.verify.write_summary(score)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `score` | struct | none | Fields `tiers` (three tolerance structs), `axis` (0 linear, 1 log10), `lo`, `hi` and `cases` (struct array with `index`, `input`, `expected`, `got`). | finite increasing `lo` and `hi`; log10 needs `lo` above 0 |

- **Result:** uint8 column with the text.
- **Errors:** the writer `w` gives an error. Correct the input that the message names.
- **Method:** it writes each count in a fixed order.

**Example:**

```matlab
tier = struct('kind', 0, 'abs', 0, 'rel', 0, 'ulps', uint64(0));
cases = struct('index', uint64(0), 'input', 1, 'expected', 1, 'got', 1);
score = struct('tiers', [tier, tier, tier], 'axis', 0, 'lo', 0, 'hi', 2, 'cases', cases);
summary = ricemath.verify.write_summary(score);
fprintf('%d\n', ~isempty(strfind(char(summary.'), 'cases=1')));
```

```text
1
```

### `write_markdown`

- **In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

- **Call:** `ricemath.verify.write_markdown(title, score)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `title` | char row | none | The title of the report. | text |
| `score` | struct | none | The same struct as for `write_summary`. | as for `write_summary` |

- **Result:** uint8 column with the text.
- **Errors:** the writer `w` gives an error. Correct the input that the message names.
- **Method:** it writes one table row for each measure.

**Example:**

```matlab
tier = struct('kind', 0, 'abs', 0, 'rel', 0, 'ulps', uint64(0));
cases = struct('index', uint64(0), 'input', 1, 'expected', 1, 'got', 1);
score = struct('tiers', [tier, tier, tier], 'axis', 0, 'lo', 0, 'hi', 2, 'cases', cases);
markdown = ricemath.verify.write_markdown('Sample', score);
fprintf('%d\n', ~isempty(strfind(char(markdown.'), 'Sample')));
```

```text
1
```

### `l2_norm`

- **In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

- **Call:** `ricemath.verify.l2_norm(x)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real `double` or `single` array | input units | Values in input units | finite range, row order. |

- **Result:** number. With `single` input the call uses the 32-bit function and the result is `single`.
- **Errors:** the list is empty, or a value is NaN or infinite (`ricemath:verify:invalid_input`, name `x`). The norm is too large for the type (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** it divides each value by the largest one before it squares, so the squares do not overflow.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.l2_norm([3, 4]));
```

```text
5
```

### `l1_norm`

- **In plain words:** Compute the L1 norm.

- **Call:** `ricemath.verify.l1_norm(x)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real `double` or `single` array | input units | Values in input units | finite range, row order. |

- **Result:** number. With `single` input the call uses the 32-bit function and the result is `single`.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `l1_norm`: compute the L1 norm.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.l1_norm([3, -4]));
```

```text
7
```

### `rel_l2_error`

- **In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

- **Call:** `ricemath.verify.rel_l2_error(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | real `double` or `single` array | input units | Computed values in the same units | range of equal length. |

- **Result:** number.
- **Errors:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`ricemath:verify:invalid_input`, name `expected` or `got`). A norm or the quotient is too large (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** it subtracts value by value, then divides one l2 norm by the other.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.rel_l2_error([3 4], [3 4.5]));
```

```text
0.1
```

### `rel_max_error`

- **In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

- **Call:** `ricemath.verify.rel_max_error(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | real `double` or `single` array | input units | Computed values in the same units | range of equal length. |

- **Result:** number.
- **Errors:** the same input rules fail as for `rel_l2_error` (`ricemath:verify:invalid_input`). A difference or the quotient is too large (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** it takes the largest difference and the largest expected value, and divides.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.rel_max_error([2 4], [2 5]));
```

```text
0.25
```

### `max_abs_error`

- **In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

- **Call:** `ricemath.verify.max_abs_error(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | real `double` or `single` array | input units | Computed values in the same units | range of equal length. |

- **Result:** struct: `value` (number) and `index` (zero-based index of the first largest error).
- **Errors:** `expected` is empty or not finite, or `got` has another length or is not finite (`ricemath:verify:invalid_input`, name `expected` or `got`). A difference is too large (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** it goes through the lists once and keeps the largest difference.

**Example:**

```matlab
r = ricemath.verify.max_abs_error([1 2 3], [1 2.5 3]);
fprintf('%.12g %d\n', r.value, r.index);
```

```text
0.5 1
```

### `rel_l1_error`

- **In plain words:** Compute the relative L1 error.

- **Call:** `ricemath.verify.rel_l1_error(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | real `double` or `single` array | input units | Computed values in the same units | range of equal length. |

- **Result:** number.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `rel_l1_error`: compute the relative L1 error.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.rel_l1_error([2 4], [2 5]));
```

```text
0.166666666667
```

### `max_ulp_distance`

- **In plain words:** Find the largest ULP distance.

- **Call:** `ricemath.verify.max_ulp_distance(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected values in input units | nonempty range, row order. |
| `got` | real `double` or `single` array | input units | Computed values in the same units | range of equal length. |

- **Result:** struct: `value` (uint64, the largest distance) and `index` (zero-based index of the first largest distance).
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `max_ulp_distance`: find the largest ULP distance.

**Example:**

```matlab
r = ricemath.verify.max_ulp_distance([1 2 3], [1 2.5 3]);
fprintf('%d %d\n', r.value, r.index);
```

```text
1125899906842624 1
```

### `merge_histograms`

- **In plain words:** Add the counts of a second error histogram to the first.

- **Call:** `ricemath.verify.merge_histograms(axis, cases, from, from_cases)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `axis` | struct | none | `kind` (0 linear, 1 log10), `lo`, `hi` | finite bounds; a `single` field selects the `_f32` export. |
| `cases` | struct array | none | fields `x` (double), `ulps` (uint64), `present` (0 or 1; 0 means no distance) | any length, may be empty. |
| `from` | struct | none | axis of the second histogram | equal to `axis`. |
| `from_cases` | struct array | none | cases of the second histogram | any length, may be empty. |

- **Result:** uint64 row of 35 counts: 32 cells row by row, then under, over, NaN.
- **Errors:** `ricemath:verify:invalid_input` with field `from` when the axes are not equal. Use the same axis.
- **Method:** It builds the 4 by 8 histogram in the C library.

**Example:**

```matlab
axis = struct('kind', 0, 'lo', 0, 'hi', 4);
cases = struct('x', 0.5, 'ulps', uint64(0), 'present', 1);
r = ricemath.verify.merge_histograms(axis, cases, axis, cases);
fprintf('%d\n', r(1));
```

```text
2
```

### `histogram_total`

- **In plain words:** Count all cases of an error histogram.

- **Call:** `ricemath.verify.histogram_total(axis, cases)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `axis` | struct | none | `kind` (0 linear, 1 log10), `lo`, `hi` | finite bounds; a `single` field selects the `_f32` export. |
| `cases` | struct array | none | fields `x` (double), `ulps` (uint64), `present` (0 or 1; 0 means no distance) | any length, may be empty. |

- **Result:** uint64 scalar, saturated at the largest 64-bit value.
- **Errors:** `ricemath:verify:invalid_input` when the axis is not valid. Fix the bounds.
- **Method:** It builds the 4 by 8 histogram in the C library.

**Example:**

```matlab
axis = struct('kind', 0, 'lo', 0, 'hi', 4);
cases = struct('x', 0.5, 'ulps', uint64(0), 'present', 1);
fprintf('%d\n', ricemath.verify.histogram_total(axis, cases));
```

```text
1
```

### `error_quantile`

- **In plain words:** Find the first error bin at a rank.

- **Call:** `ricemath.verify.error_quantile(axis, cases, num, den)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `axis` | struct | none | `kind` (0 linear, 1 log10), `lo`, `hi` | finite bounds; a `single` field selects the `_f32` export. |
| `cases` | struct array | none | fields `x` (double), `ulps` (uint64), `present` (0 or 1; 0 means no distance) | any length, may be empty. |
| `num` | double scalar | none | numerator of the quantile | whole number, not more than `den`; below 2^53 (a MATLAB double cannot hold more bits). |
| `den` | double scalar | none | denominator of the quantile | whole number above zero; below 2^53. |

- **Result:** struct: `value` (uint64, zero-based error bin) and `present` (int32; 0 means no case is counted).
- **Errors:** `ricemath:verify:invalid_input` with field `den` when it is zero, and with field `num` when it is more than `den`.
- **Method:** It builds the 4 by 8 histogram in the C library.

**Example:**

```matlab
axis = struct('kind', 0, 'lo', 0, 'hi', 4);
cases = struct('x', 0.5, 'ulps', uint64(0), 'present', 1);
r = ricemath.verify.error_quantile(axis, cases, 1, 1);
fprintf('%d %d\n', r.value, r.present);
```

```text
0 1
```

### `version`

- **In plain words:** Tells you the version of the library core.

- **Call:** `ricemath.verify.version()`
- **Inputs:** none (the call has no input).

- **Result:** char row with the core version.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It reads the status code and looks up its kind.

**Example:**

```matlab
disp(ricemath.verify.version());
```

```text
0.1.2
```

### `error_kind`

- **In plain words:** Turns the status code of a failed call into its kind.

- **Call:** `ricemath.verify.error_kind(code)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `code` | integer | none | A status code that a call returns in `err.status`. | any integer |

- **Result:** int32 kind number.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It reads the status code and looks up its kind.

**Example:**

```matlab
fprintf('%d\n', ricemath.verify.error_kind(257));
```

```text
1
```

### `error_kind_name`

- **In plain words:** Turns the status code of a failed call into its kind.

- **Call:** `ricemath.verify.error_kind_name(code)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `code` | integer | none | A status code that a call returns in `err.status`. | any integer |

- **Result:** char row with the kind name.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It reads the status code and looks up its kind.

**Example:**

```matlab
disp(ricemath.verify.error_kind_name(257));
```

```text
invalid_input
```

### `error_bin`

**In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

`ricemath.verify.error_bin(bins, ulps, present)` takes a scalar bin count from 3 to 66, a `uint64` distance, and presence 0 or 1. It returns a `uint64` bin index. Invalid counts return an invalid-input error.

### `x_bin`

**In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

`ricemath.verify.x_bin(axis, bins, x)` takes `axis = struct('kind', 0, 'lo', 0, 'hi', 1)` and scalar bins and x. Axis kind 0 is linear, 1 is log10. The result has `kind` (bin 0, under 1, over 2, NaN 3) and zero-based `index` fields. Invalid endpoints or counts return an invalid-input error.

### `parse_expect`

**In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

`ricemath.verify.parse_expect(text)` returns a struct with `kind`, `line`, and `name` (copied UTF-8 byte column). Kinds are value 0, NoValue 1, InvalidInput 2, Format 3, and Io 4. Invalid tokens return an invalid-input error.

### `write_repr_f64`

**In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

`ricemath.verify.write_repr_f64(x)` accepts a scalar double and returns a UTF-8 byte column, including representations of signed zeros and nonfinite values. Use `char(result')` to read it. As with other wrappers, `[result, err]` returns the C error detail instead of throwing.

## Errors

A call can end in two ways:

- `result = f(...)` throws an error. Its identifier is `ricemath:verify:<kind>`. The kinds are `invalid_input` (an input is outside its limit), `no_value` (the result cannot be shown, for example an overflow), `format` (a text is malformed) and `io` (a file cannot be read).
- `[result, err] = f(...)` never throws for a library error. Then `result` is `[]` and `err` is a struct with `status`, `kind_name`, `message` and the detail fields (`field`, `reason`, and `index` where there is one).

To catch the error, use `try` and `catch`:

**Example:**

```matlab
try
    ricemath.verify.ulp_size(Inf);
catch err
    fprintf('%s\n', err.identifier);
end
```

```text
ricemath:verify:invalid_input
```

## Number types

- A `double` input gives a `double` result. A `single` input uses the 32-bit function and gives a `single` result.
- Whole-number results keep their width: `uint64` for distances and counts, `int32` for flags and class codes.
- Results are bit-exact copies of the results of the C library.
- Text arguments are char rows. Text results are `uint8` columns.

## Accuracy

The library results were compared with reference results from an independent oracle. The comparison covers 24 functions, each in `f64` and `f32` where both exist, and 7439 rows of test data in all. A row of the report gives, for one function and one type, the number of rows and the largest error. For `ulp_distance`, `ulp_size` and `class` the largest error is 0. The largest value in the whole report is 4.755e+14, for `rel_l2_error` in `f64`; that function compares sums over many values, so its error depends on the data. See the [validation report](https://github.com/ricemath/ricemath-verify/blob/main/docs/validation-report.json) for every row. The binding returns the bits of the core result, so these numbers hold for this language too.

## Release notes

Newest first. Only the changes that a user of this language can see are listed.

### 0.1.2 (2026-12-14)

- A first page for MATLAB and Octave: the build steps for both programs and the list of all functions.
- The page now explains every function in plain words, with its inputs, result, errors and an example.
- This language is in this repository and in no package registry. Build it from a checkout.

### 0.1.1 and 0.1.0

- These releases have no package for this language.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-verify/blob/main/CHANGELOG.md).

## Help

To report a fault or to ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-verify/issues).

## Technical notes

These notes are for people who maintain the binding.

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

`ricemath-verify` is a small library that helps you check a number that a program gives you. A program that does maths on a computer often gives an answer that is a little wrong. The error is small, because a computer keeps only a limited number of digits. This library tells you how big the error is, and if the error is small enough for your purpose. Test writers use it to check maths code, for example a library that computes square roots or Fourier transforms. Here is an example. You write a function that must give 2.0, and it gives 2.0000000000000004. The library tells you that the two numbers are 2 steps apart, and that the answer passes a limit of 4 steps.

### Install

This language is in this repository. It is in no package registry (no File Exchange upload). Build it from a checkout.
The gate runs on Linux and tests the Octave form. The MATLAB form uses the same C library, but the gate does not run it: there is no MATLAB licence on the build host.

**Octave.** From the repository root:

```sh
cargo build --offline --locked --release -p ricemath-verify-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_verify_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_verify_mex.mex
```

Then add the folders to the path. This is the import line:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To make an Octave package, run `build_pkg` from `matlab/pkg/` and install the tarball:

```octave
addpath('matlab/pkg');
tarball = build_pkg(tempdir(), 'target/matlab/ricemath_verify_mex.mex');
pkg('install', '-local', tarball);
pkg('load', 'ricemath-verify');
```

`build_pkg(out_dir, mex_file)` writes a staging folder and `ricemath-verify-<version>.tar.gz` under `out_dir` and nothing into the repository.

**MATLAB.** Build the C library as above. Then build the MEX file in MATLAB and add the same folders to the path:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_verify_capi.a -output ricemath_verify_mex
```

Every function is `ricemath.verify.<name>` in both programs.

**What differs between MATLAB and Octave:**

- The build command is `mex` in MATLAB and `mkoctfile --mex` in Octave.
- Octave can install the code as the package `ricemath-verify`. MATLAB uses the folders on the path.
- The gate tests only Octave. The MATLAB build is a manual step.
- The call, the inputs, the results and the error identifiers are the same in both.

### Quick start

A program that gets a result:

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.abs_error(1, 3.5));
```

```text
2.5
```

A program that shows an error. The second output `err` holds the error, so the call does not throw:

**Example:**

```matlab
[value, err] = ricemath.verify.ulp_size(Inf);
fprintf('%s %s\n', err.kind_name, err.field);
```

```text
invalid_input x
```

### Functions

Each function is `ricemath.verify.<name>`. Click a name to go to its section.

| Function | MATLAB call |
| --- | --- |
| [`class`](#class) | `ricemath.verify.class(x)` |
| [`class_match`](#class_match) | `ricemath.verify.class_match(expected, got)` |
| [`abs_error`](#abs_error) | `ricemath.verify.abs_error(expected, got)` |
| [`rel_error`](#rel_error) | `ricemath.verify.rel_error(expected, got)` |
| [`ulp_distance`](#ulp_distance) | `ricemath.verify.ulp_distance(a, b)` |
| [`ulp_size`](#ulp_size) | `ricemath.verify.ulp_size(x)` |
| [`parse_f64`](#parse_f64) | `ricemath.verify.parse_f64(text)` |
| [`parse_f32`](#parse_f32) | `ricemath.verify.parse_f32(text)` |
| [`ulp_error`](#ulp_error) | `ricemath.verify.ulp_error(oracle, got)` |
| [`signed_ulp_error`](#signed_ulp_error) | `ricemath.verify.signed_ulp_error(oracle, got)` |
| [`max_ulp_error`](#max_ulp_error) | `ricemath.verify.max_ulp_error(oracle, got)` |
| [`parse_table`](#parse_table) | `ricemath.verify.parse_table(text)` |
| [`read_file`](#read_file) | `ricemath.verify.read_file(path)` |
| [`check`](#check) | `ricemath.verify.check(tolerance, expected, got)` |
| [`first_passing`](#first_passing) | `ricemath.verify.first_passing(tiers, expected, got)` |
| [`min_abs`](#min_abs) | `ricemath.verify.min_abs(expected, got)` |
| [`min_rel`](#min_rel) | `ricemath.verify.min_rel(expected, got)` |
| [`growth_fit`](#growth_fit) | `ricemath.verify.growth_fit(sizes, errors)` |
| [`write_summary`](#write_summary) | `ricemath.verify.write_summary(score)` |
| [`write_markdown`](#write_markdown) | `ricemath.verify.write_markdown(title, score)` |
| [`l2_norm`](#l2_norm) | `ricemath.verify.l2_norm(x)` |
| [`l1_norm`](#l1_norm) | `ricemath.verify.l1_norm(x)` |
| [`rel_l2_error`](#rel_l2_error) | `ricemath.verify.rel_l2_error(expected, got)` |
| [`rel_max_error`](#rel_max_error) | `ricemath.verify.rel_max_error(expected, got)` |
| [`max_abs_error`](#max_abs_error) | `ricemath.verify.max_abs_error(expected, got)` |
| [`rel_l1_error`](#rel_l1_error) | `ricemath.verify.rel_l1_error(expected, got)` |
| [`max_ulp_distance`](#max_ulp_distance) | `ricemath.verify.max_ulp_distance(expected, got)` |
| [`version`](#version) | `ricemath.verify.version()` |
| [`error_kind`](#error_kind) | `ricemath.verify.error_kind(code)` |
| [`error_kind_name`](#error_kind_name) | `ricemath.verify.error_kind_name(code)` |

Not in this language: list

Inputs are full real arrays of `double` or `single`. Singleton dimensions broadcast. The functions that work on a list take vectors. Text arguments are char rows. Text results are `uint8` columns, so use `char(result')` to read them. An index in a result starts at 0.

#### `class`

- **In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

- **Call:** `ricemath.verify.class(x)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real `double` or `single` array | input units | Value in its own units | any double, including NaN and infinities. |

- **Result:** int32 class code.
- **Errors:** it never fails. Correct the input that the message names.
- **Method:** it reads the sign, exponent and fraction bits of `x`.

**Example:**

```matlab
fprintf('%d\n', ricemath.verify.class(1));
```

```text
7
```

#### `class_match`

- **In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

- **Call:** `ricemath.verify.class_match(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected value in its own units | any double, including NaN and infinities. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | any double, including NaN and infinities. |

- **Result:** int32 flag (1 or 0).
- **Errors:** it never fails. Correct the input that the message names.
- **Method:** it compares the classes of the two values.

**Example:**

```matlab
fprintf('%d\n', ricemath.verify.class_match(1, 2));
```

```text
1
```

#### `abs_error`

- **In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

- **Call:** `ricemath.verify.abs_error(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected value in its own units | finite double. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | finite double. |

- **Result:** number, `double` (`single` for `single` input). With `single` input the call uses the 32-bit function and the result is `single`.
- **Errors:** `expected` or `got` is NaN or infinite (`ricemath:verify:invalid_input`, name `expected` or `got`). The error is larger than the largest finite float (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** one subtraction, then the absolute value.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.abs_error(1, 3.5));
```

```text
2.5
```

#### `rel_error`

- **In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

- **Call:** `ricemath.verify.rel_error(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected value in its own units | finite nonzero double. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | finite double. |

- **Result:** number. With `single` input the call uses the 32-bit function and the result is `single`.
- **Errors:** a value is NaN or infinite (`ricemath:verify:invalid_input`, name `expected` or `got`). `expected` is 0 (`ricemath:verify:invalid_input`, name `expected`). The result is too large (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** one subtraction and one division. It halves the values first when the difference would overflow.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.rel_error(2, 3));
```

```text
0.5
```

#### `ulp_distance`

- **In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

- **Call:** `ricemath.verify.ulp_distance(a, b)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | real `double` or `single` array | input units | Value in input units | any double. |
| `b` | real `double` or `single` array | input units | Value in the same units | any double. |

- **Result:** struct: `out` (uint64, the distance) and `present` (int32, 0 when there is no distance).
- **Errors:** it never fails. It gives no result in the cases above. Correct the input that the message names.
- **Method:** it puts the floats in one order by their bit patterns, and it subtracts the two positions.

**Example:**

```matlab
r = ricemath.verify.ulp_distance(2, 2.5);
fprintf('%d %d\n', r.out, r.present);
```

```text
1125899906842624 1
```

#### `ulp_size`

- **In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

- **Call:** `ricemath.verify.ulp_size(x)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real `double` or `single` array | input units | Value in input units | finite double. |

- **Result:** number. With `single` input the call uses the 32-bit function and the result is `single`.
- **Errors:** `x` is NaN or infinite (`ricemath:verify:invalid_input`, name `x`). Correct the input that the message names.
- **Method:** it reads the exponent of `x` from its bit pattern and builds the power of two that is the step.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.ulp_size(1));
```

```text
2.22044604925e-16
```

#### `parse_f64`

- **In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

- **Call:** `ricemath.verify.parse_f64(text)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | char row | none | Number text in the core grammar. | infinities and NaNs accepted |

- **Result:** number, `double`.
- **Errors:** the text is not a number (`ricemath:verify:invalid_input`, name `text`). Correct the input that the message names.
- **Method:** it uses the number reader of the Rust standard library.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.parse_f64('1.5'));
```

```text
1.5
```

#### `parse_f32`

- **In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

- **Call:** `ricemath.verify.parse_f32(text)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | char row | none | Number text in the core grammar. | infinities and NaNs accepted |

- **Result:** `single` number. The result is `single`.
- **Errors:** the text is not a number (`ricemath:verify:invalid_input`, name `text`). Correct the input that the message names.
- **Method:** it uses the number reader of the Rust standard library.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.parse_f32('0.1'));
```

```text
0.10000000149
```

#### `ulp_error`

- **In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

- **Call:** `ricemath.verify.ulp_error(oracle, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `oracle` | real `double` or `single` array | input units | Reference in input units | finite double. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | finite double. |

- **Result:** number, `double`. With `single` input the call uses the 32-bit function and the result is `single`.
- **Errors:** `oracle` is NaN, infinite or too large for the type (`ricemath:verify:invalid_input`, name `oracle`). `got` is NaN or infinite (`ricemath:verify:invalid_input`, name `got`). The result is too large for `f64` (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** it divides the difference by the exact power of two that is the step at the oracle.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.ulp_error(1, 1.25));
```

```text
1125899906842624
```

#### `signed_ulp_error`

- **In plain words:** Measure signed error in fractional ULPs.

- **Call:** `ricemath.verify.signed_ulp_error(oracle, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `oracle` | real `double` or `single` array | input units | Reference in input units | finite double. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | finite double. |

- **Result:** number, `double`.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `signed_ulp_error`: measure signed error in fractional ULPs.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.signed_ulp_error(1, 0.5));
```

```text
-2251799813685248
```

#### `max_ulp_error`

- **In plain words:** Find the largest absolute fractional ULP error.

- **Call:** `ricemath.verify.max_ulp_error(oracle, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `oracle` | real `double` or `single` array | input units | Reference values in input units | nonempty range of finite doubles, row order. |
| `got` | real `double` or `single` array | input units | Computed values in the same units | finite range of equal length, row order. |

- **Result:** struct: `value` (number) and `index` (zero-based index of the first largest error).
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `max_ulp_error`: find the largest absolute fractional ULP error.

**Example:**

```matlab
r = ricemath.verify.max_ulp_error([1 2 3], [1 2.5 3]);
fprintf('%.12g %d\n', r.value, r.index);
```

```text
1125899906842624 1
```

#### `parse_table`

- **In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

- **Call:** `ricemath.verify.parse_table(text)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | char row | none | The table text. | a column line first; an empty text gives `format` |

- **Result:** struct: `columns`, `header` (header lines) and `records`, all counts.
- **Errors:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`ricemath:verify:format`, with the line number). Correct the input that the message names.
- **Method:** it reads the text line by line and checks each line.

**Example:**

```matlab
[r, err] = ricemath.verify.parse_table('');
fprintf('%s\n', err.kind_name);
```

```text
format
```

#### `read_file`

- **In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

- **Call:** `ricemath.verify.read_file(path)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `path` | char row | none | The path of the file. | the file must exist and be readable |

- **Result:** uint8 column with the bytes of the file.
- **Errors:** the file cannot be read or is not UTF-8 text (`ricemath:verify:io`). Correct the input that the message names.
- **Method:** it calls the file reader of the Rust standard library.

**Example:**

```matlab
text = char(ricemath.verify.read_file('LICENSE-MIT')');
fprintf('%s\n', text(1:11));
```

```text
MIT License
```

#### `check`

- **In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

- **Call:** `ricemath.verify.check(tolerance, expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tolerance` | struct | none | The tolerance: fields `kind` (0 absolute and relative, 1 ULPs), `abs`, `rel`, `ulps` (uint64). | `abs` and `rel` finite and not negative |

- **Result:** int32 flag (1 when the tolerance is met).
- **Errors:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`ricemath:verify:invalid_input`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`ricemath:verify:invalid_input`, name `expected`). Correct the input that the message names.
- **Method:** it compares the ULP distance with `n`, or the error with `abs + rel * |expected|`.

**Example:**

```matlab
tol = struct('kind', 0, 'abs', 0.5, 'rel', 0, 'ulps', uint64(0));
fprintf('%d\n', ricemath.verify.check(tol, 1, 1.25));
```

```text
1
```

#### `first_passing`

- **In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

- **Call:** `ricemath.verify.first_passing(tiers, expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tiers` | struct array | none | The tolerance tiers, strict first. Each has the fields of `check`. | at least one tier |

- **Result:** struct: `value` (zero-based tier) and `present` (int32, 0 when no tier passes).
- **Errors:** the list is empty (`ricemath:verify:invalid_input`, name `tiers`). A tier fails in `check`. The first such error is returned at once. Correct the input that the message names.
- **Method:** it calls `check` for each tier in order and stops at the first pass.

**Example:**

```matlab
tiers = struct('kind', {0, 0}, 'abs', {0.01, 0.5}, 'rel', {0, 0}, 'ulps', {uint64(0), uint64(0)});
r = ricemath.verify.first_passing(tiers, 1, 1.25);
fprintf('%d %d\n', r.value, r.present);
```

```text
1 1
```

#### `min_abs`

- **In plain words:** Find the smallest absolute tolerance that accepts a result.

- **Call:** `ricemath.verify.min_abs(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected value in its own units | finite double. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | finite double. |

- **Result:** number.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `min_abs`: find the smallest absolute tolerance that accepts a result.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.min_abs(1, 1.25));
```

```text
0.25
```

#### `min_rel`

- **In plain words:** Find the smallest relative tolerance that accepts a result.

- **Call:** `ricemath.verify.min_rel(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected value in its own units | finite double. |
| `got` | real `double` or `single` array | input units | Computed value in the same units | finite double. |

- **Result:** number.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `min_rel`: find the smallest relative tolerance that accepts a result.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.min_rel(4, 5));
```

```text
0.25
```

#### `growth_fit`

- **In plain words:** Fit the growth of error with size.

- **Call:** `ricemath.verify.growth_fit(sizes, errors)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sizes` | real `double` or `single` array | none | Sizes, unitless | finite positive doubles, row order. |
| `errors` | real `double` or `single` array | ULPs | Errors in ULPs | finite nonnegative range of equal length, row order. |

- **Result:** struct: `exponent` and `intercept`.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `growth_fit`: fit the growth of error with size.

**Example:**

```matlab
r = ricemath.verify.growth_fit([1 2 4 8], [1 2 4 8]);
fprintf('%.6f %.6f\n', r.exponent, r.intercept);
```

```text
1.000000 0.000000
```

#### `write_summary`

- **In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

- **Call:** `ricemath.verify.write_summary(score)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `score` | struct | none | Fields `tiers` (three tolerance structs), `axis` (0 linear, 1 log10), `lo`, `hi` and `cases` (struct array with `index`, `input`, `expected`, `got`). | finite increasing `lo` and `hi`; log10 needs `lo` above 0 |

- **Result:** uint8 column with the text.
- **Errors:** the writer `w` gives an error. Correct the input that the message names.
- **Method:** it writes each count in a fixed order.

**Example:**

```matlab
tier = struct('kind', 0, 'abs', 0, 'rel', 0, 'ulps', uint64(0));
cases = struct('index', uint64(0), 'input', 1, 'expected', 1, 'got', 1);
score = struct('tiers', [tier, tier, tier], 'axis', 0, 'lo', 0, 'hi', 2, 'cases', cases);
summary = ricemath.verify.write_summary(score);
fprintf('%d\n', ~isempty(strfind(char(summary.'), 'cases=1')));
```

```text
1
```

#### `write_markdown`

- **In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

- **Call:** `ricemath.verify.write_markdown(title, score)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `title` | char row | none | The title of the report. | text |
| `score` | struct | none | The same struct as for `write_summary`. | as for `write_summary` |

- **Result:** uint8 column with the text.
- **Errors:** the writer `w` gives an error. Correct the input that the message names.
- **Method:** it writes one table row for each measure.

**Example:**

```matlab
tier = struct('kind', 0, 'abs', 0, 'rel', 0, 'ulps', uint64(0));
cases = struct('index', uint64(0), 'input', 1, 'expected', 1, 'got', 1);
score = struct('tiers', [tier, tier, tier], 'axis', 0, 'lo', 0, 'hi', 2, 'cases', cases);
markdown = ricemath.verify.write_markdown('Sample', score);
fprintf('%d\n', ~isempty(strfind(char(markdown.'), 'Sample')));
```

```text
1
```

#### `l2_norm`

- **In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

- **Call:** `ricemath.verify.l2_norm(x)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real `double` or `single` array | input units | Values in input units | finite range, row order. |

- **Result:** number. With `single` input the call uses the 32-bit function and the result is `single`.
- **Errors:** the list is empty, or a value is NaN or infinite (`ricemath:verify:invalid_input`, name `x`). The norm is too large for the type (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** it divides each value by the largest one before it squares, so the squares do not overflow.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.l2_norm([3, 4]));
```

```text
5
```

#### `l1_norm`

- **In plain words:** Compute the L1 norm.

- **Call:** `ricemath.verify.l1_norm(x)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | real `double` or `single` array | input units | Values in input units | finite range, row order. |

- **Result:** number. With `single` input the call uses the 32-bit function and the result is `single`.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `l1_norm`: compute the L1 norm.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.l1_norm([3, -4]));
```

```text
7
```

#### `rel_l2_error`

- **In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

- **Call:** `ricemath.verify.rel_l2_error(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | real `double` or `single` array | input units | Computed values in the same units | range of equal length. |

- **Result:** number.
- **Errors:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`ricemath:verify:invalid_input`, name `expected` or `got`). A norm or the quotient is too large (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** it subtracts value by value, then divides one l2 norm by the other.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.rel_l2_error([3 4], [3 4.5]));
```

```text
0.1
```

#### `rel_max_error`

- **In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

- **Call:** `ricemath.verify.rel_max_error(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | real `double` or `single` array | input units | Computed values in the same units | range of equal length. |

- **Result:** number.
- **Errors:** the same input rules fail as for `rel_l2_error` (`ricemath:verify:invalid_input`). A difference or the quotient is too large (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** it takes the largest difference and the largest expected value, and divides.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.rel_max_error([2 4], [2 5]));
```

```text
0.25
```

#### `max_abs_error`

- **In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

- **Call:** `ricemath.verify.max_abs_error(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | real `double` or `single` array | input units | Computed values in the same units | range of equal length. |

- **Result:** struct: `value` (number) and `index` (zero-based index of the first largest error).
- **Errors:** `expected` is empty or not finite, or `got` has another length or is not finite (`ricemath:verify:invalid_input`, name `expected` or `got`). A difference is too large (`ricemath:verify:no_value`). Correct the input that the message names.
- **Method:** it goes through the lists once and keeps the largest difference.

**Example:**

```matlab
r = ricemath.verify.max_abs_error([1 2 3], [1 2.5 3]);
fprintf('%.12g %d\n', r.value, r.index);
```

```text
0.5 1
```

#### `rel_l1_error`

- **In plain words:** Compute the relative L1 error.

- **Call:** `ricemath.verify.rel_l1_error(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | real `double` or `single` array | input units | Computed values in the same units | range of equal length. |

- **Result:** number.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `rel_l1_error`: compute the relative L1 error.

**Example:**

```matlab
fprintf('%.12g\n', ricemath.verify.rel_l1_error([2 4], [2 5]));
```

```text
0.166666666667
```

#### `max_ulp_distance`

- **In plain words:** Find the largest ULP distance.

- **Call:** `ricemath.verify.max_ulp_distance(expected, got)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | real `double` or `single` array | input units | Expected values in input units | nonempty range, row order. |
| `got` | real `double` or `single` array | input units | Computed values in the same units | range of equal length. |

- **Result:** struct: `value` (uint64, the largest distance) and `index` (zero-based index of the first largest distance).
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It calls the core function `max_ulp_distance`: find the largest ULP distance.

**Example:**

```matlab
r = ricemath.verify.max_ulp_distance([1 2 3], [1 2.5 3]);
fprintf('%d %d\n', r.value, r.index);
```

```text
1125899906842624 1
```

#### `version`

- **In plain words:** Tells you the version of the library core.

- **Call:** `ricemath.verify.version()`
- **Inputs:** none (the call has no input).

- **Result:** char row with the core version.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It reads the status code and looks up its kind.

**Example:**

```matlab
disp(ricemath.verify.version());
```

```text
0.1.2
```

#### `error_kind`

- **In plain words:** Turns the status code of a failed call into its kind.

- **Call:** `ricemath.verify.error_kind(code)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `code` | integer | none | A status code that a call returns in `err.status`. | any integer |

- **Result:** int32 kind number.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It reads the status code and looks up its kind.

**Example:**

```matlab
fprintf('%d\n', ricemath.verify.error_kind(257));
```

```text
1
```

#### `error_kind_name`

- **In plain words:** Turns the status code of a failed call into its kind.

- **Call:** `ricemath.verify.error_kind_name(code)`
- **Inputs:**
| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `code` | integer | none | A status code that a call returns in `err.status`. | any integer |

- **Result:** char row with the kind name.
- **Errors:** The error identifier is `ricemath:verify:invalid_input` when an input is outside its limit, and `ricemath:verify:format` when a text is malformed. Correct the input that the message names.
- **Method:** It reads the status code and looks up its kind.

**Example:**

```matlab
disp(ricemath.verify.error_kind_name(257));
```

```text
invalid_input
```

### Errors

A call can end in two ways:

- `result = f(...)` throws an error. Its identifier is `ricemath:verify:<kind>`. The kinds are `invalid_input` (an input is outside its limit), `no_value` (the result cannot be shown, for example an overflow), `format` (a text is malformed) and `io` (a file cannot be read).
- `[result, err] = f(...)` never throws for a library error. Then `result` is `[]` and `err` is a struct with `status`, `kind_name`, `message` and the detail fields (`field`, `reason`, and `index` where there is one).

To catch the error, use `try` and `catch`:

**Example:**

```matlab
try
    ricemath.verify.ulp_size(Inf);
catch err
    fprintf('%s\n', err.identifier);
end
```

```text
ricemath:verify:invalid_input
```

### Number types

- A `double` input gives a `double` result. A `single` input uses the 32-bit function and gives a `single` result.
- Whole-number results keep their width: `uint64` for distances and counts, `int32` for flags and class codes.
- Results are bit-exact copies of the results of the C library.
- Text arguments are char rows. Text results are `uint8` columns.

### Accuracy

The library results were compared with reference results from an independent oracle. The comparison covers 24 functions, each in `f64` and `f32` where both exist, and 7439 rows of test data in all. A row of the report gives, for one function and one type, the number of rows and the largest error. For `ulp_distance`, `ulp_size` and `class` the largest error is 0. The largest value in the whole report is 4.755e+14, for `rel_l2_error` in `f64`; that function compares sums over many values, so its error depends on the data. See the [validation report](https://github.com/ricemath/ricemath-verify/blob/main/docs/validation-report.json) for every row. The binding returns the bits of the core result, so these numbers hold for this language too.

### Release notes

Newest first. Only the changes that a user of this language can see are listed.

#### 0.1.2 (2026-12-14)

- A first page for MATLAB and Octave: the build steps for both programs and the list of all functions.
- The page now explains every function in plain words, with its inputs, result, errors and an example.
- This language is in this repository and in no package registry. Build it from a checkout.

#### 0.1.1 and 0.1.0

- These releases have no package for this language.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-verify/blob/main/CHANGELOG.md).

### Help

To report a fault or to ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-verify/issues).

### Technical notes

These notes are for people who maintain the binding.

#### Status

The directory `matlab/` holds a MEX gateway over the C library, generated wrapper functions in the
package `ricemath.verify` and an Octave package `ricemath-verify`. None of them is published; there is
no File Exchange upload. The gate builds and tests the Octave form only. The MATLAB form is not run by the gate.

#### Build with Octave

From the repository root:

```sh
cargo build --offline --locked --release -p ricemath-verify-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
  target/release/libricemath_verify_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_verify_mex.mex
```

Then add the folders to the path in Octave:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To make the package, run `build_pkg` from `matlab/pkg/` and install the tarball:

```octave
addpath('matlab/pkg');
tarball = build_pkg(tempdir(), 'target/matlab/ricemath_verify_mex.mex');
pkg('install', '-local', tarball);
pkg('load', 'ricemath-verify');
```

`build_pkg(out_dir, mex_file)` writes a staging folder and `ricemath-verify-<version>.tar.gz` under
`out_dir` and nothing into the repository.

#### Build with MATLAB

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_verify_capi.a -output ricemath_verify_mex
```

The gate does not run this line: there is no MATLAB licence on the build host. `checkcode` is an owner step (D54).

#### API

Each function is `ricemath.verify.<name>`. The C export is `rm_verify_<name>`; the `_f32` export is used
for `single` input and the result is `single`, except where the table says double. Inputs are full real
arrays of `double` or `single`; singleton dimensions broadcast. Slice functions take vectors.
Text arguments are char rows and text results are uint8 columns.

| Function | C export | MATLAB call | Result |
|---|---|---|---|
| `class` | `rm_verify_class` | `ricemath.verify.class(x)` | int32 class code |
| `class_match` | `rm_verify_class_match` | `ricemath.verify.class_match(expected, got)` | int32 flag |
| `abs_error` | `rm_verify_abs_error` | `ricemath.verify.abs_error(expected, got)` | number |
| `rel_error` | `rm_verify_rel_error` | `ricemath.verify.rel_error(expected, got)` | number |
| `ulp_distance` | `rm_verify_ulp_distance` | `ricemath.verify.ulp_distance(a, b)` | struct `out` (uint64), `present` (int32) |
| `ulp_size` | `rm_verify_ulp_size` | `ricemath.verify.ulp_size(x)` | number |
| `parse_f64` | `rm_verify_parse_f64` | `ricemath.verify.parse_f64(text)` | number |
| `parse_f32` | `rm_verify_parse_f32` | `ricemath.verify.parse_f32(text)` | single number |
| `ulp_error` | `rm_verify_ulp_error` | `ricemath.verify.ulp_error(oracle, got)` | number (double) |
| `signed_ulp_error` | `rm_verify_signed_ulp_error` | `ricemath.verify.signed_ulp_error(oracle, got)` | number (double) |
| `max_ulp_error` | `rm_verify_max_ulp_error` | `ricemath.verify.max_ulp_error(oracle, got)` | struct `value`, `index` |
| `parse_table` | `rm_verify_parse_table` | `ricemath.verify.parse_table(text)` | table struct |
| `read_file` | `rm_verify_read_file` | `ricemath.verify.read_file(path)` | uint8 column |
| `check` | `rm_verify_check` | `ricemath.verify.check(tolerance struct, expected, got)` | int32 flag |
| `first_passing` | `rm_verify_first_passing` | `ricemath.verify.first_passing(tolerance struct array, expected, got)` | struct `value`, `present` |
| `min_abs` | `rm_verify_min_abs` | `ricemath.verify.min_abs(expected, got)` | number |
| `min_rel` | `rm_verify_min_rel` | `ricemath.verify.min_rel(expected, got)` | number |
| `growth_fit` | `rm_verify_growth_fit` | `ricemath.verify.growth_fit(sizes, errors)` | struct `exponent`, `intercept` |
| `write_summary` | `rm_verify_write_summary` | `ricemath.verify.write_summary(score struct)` | uint8 column |
| `write_markdown` | `rm_verify_write_markdown` | `ricemath.verify.write_markdown(title, score struct)` | uint8 column |
| `l2_norm` | `rm_verify_l2_norm` | `ricemath.verify.l2_norm(x)` | number |
| `l1_norm` | `rm_verify_l1_norm` | `ricemath.verify.l1_norm(x)` | number |
| `rel_l2_error` | `rm_verify_rel_l2_error` | `ricemath.verify.rel_l2_error(expected, got)` | number |
| `rel_max_error` | `rm_verify_rel_max_error` | `ricemath.verify.rel_max_error(expected, got)` | number |
| `max_abs_error` | `rm_verify_max_abs_error` | `ricemath.verify.max_abs_error(expected, got)` | struct `value`, `index` |
| `rel_l1_error` | `rm_verify_rel_l1_error` | `ricemath.verify.rel_l1_error(expected, got)` | number |
| `max_ulp_distance` | `rm_verify_max_ulp_distance` | `ricemath.verify.max_ulp_distance(expected, got)` | struct with the largest distance and its index |
| `version` | `rm_verify_version` | `ricemath.verify.version()` | char row, the core version |
| `error_kind` | `rm_verify_error_kind` | `ricemath.verify.error_kind(code)` | int32 kind number |
| `error_kind_name` | `rm_verify_error_kind_name` | `ricemath.verify.error_kind_name(code)` | char row |

Two output forms exist. `result = f(...)` throws an error whose identifier is `ricemath:verify:<kind>`
(`invalid_input`, `no_value`, `format`, `io`). `[result, err] = f(...)` never throws for a C status: the
result is `[]` and `err` is a struct with `status`, `kind_name`, `message` and the detail fields
(`field`, `reason`, and `index` where the C detail has one).

#### Bits

Results are bit-exact copies of the C results. A `double` result is the `double` of the C library; a `single`
call uses the `_f32` export and returns `single`. Integer results keep their width (`uint64`, `int32`).

#### Lint and tests

- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric --ci`) checks every `.m` file under `matlab/`.
- The gateway C file `matlab/src/mex_core.c` passes `gcc -fanalyzer`, `clang-tidy` and `cppcheck`.
- `python3 -I tools/matlab/gen_mex.py --check` checks that the generated files match the C header.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m` and replays the fixtures against the Rust results.
- A test file is an empty function followed by `%!test` blocks; the gate runs them with Octave `test`.

#### Example

```matlab
% EXAMPLE Typical calls of the ricemath-verify functions.
% Copyright (c) 2026 Kevin J. Rice

fprintf('ulp_size(1) = %.12g\n', ricemath.verify.ulp_size(1));
fprintf('abs_error(1, 3.5) = %.12g\n', ricemath.verify.abs_error(1, 3.5));
fprintf('l2_norm([3 4]) = %.12g\n', ricemath.verify.l2_norm([3, 4]));
worst = ricemath.verify.max_abs_error([1, 2, 3], [1, 2.5, 3]);
fprintf('max_abs_error: value = %.12g, index = %d\n', worst.value, worst.index);
fprintf('ulp_size(single(1)) = %.12g\n', ricemath.verify.ulp_size(single(1)));
[value, err] = ricemath.verify.ulp_size(Inf);
fprintf('error: empty = %d, kind = %s, field = %s\n', isempty(value), err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
ulp_size(1) = 2.22044604925e-16
abs_error(1, 3.5) = 2.5
l2_norm([3 4]) = 5
max_abs_error: value = 0.5, index = 1
ulp_size(single(1)) = 1.19209289551e-07
error: empty = 1, kind = invalid_input, field = x
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
