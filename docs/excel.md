# ricemath-verify, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md)

`ricemath-verify` is a small library that helps you check a number that a program gives you. A program that does maths on a computer often gives an answer that is a little wrong. The error is small, because a computer keeps only a limited number of digits. This library tells you how big the error is, and if the error is small enough for your purpose. Test writers use it to check maths code, for example a library that computes square roots or Fourier transforms. Here is an example. You write a function that must give 2.0, and it gives 2.0000000000000004. The library tells you that the two numbers are 2 steps apart, and that the answer passes a limit of 4 steps.

## Install

This language is in this repository. It is in no package registry and not in AppSource. Build it from a checkout. Two kinds of add-in exist. Both give the same names `VERIFY.<FUNCTION>`. **Load only one of them** in a workbook session.

- **Office add-in (this page).** It uses web technology and a WebAssembly module. It works in Excel for the web, Mac and Windows where Excel supports CustomFunctionsRuntime and SharedRuntime 1.1. It needs a small local web server for the test install (sideload). It has the 36 functions below.
- **XLL.** It is a native add-in for 64-bit Excel for Windows only. It needs no web server. Choose it when you use Windows desktop Excel and want no server. Its install steps and its technical text are on the [XLL page](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel-xll.md). Its functions and array forms differ a little; see that page.

Choose the Office add-in when you use Excel for the web or Mac, or when you want all 36 functions. Choose the XLL for Windows desktop Excel without a server.

To install the Office add-in, use Node 22 or later and the Rust target `wasm32-unknown-unknown`:

1. Install the Rust target once: `rustup target add wasm32-unknown-unknown`.
2. Build the wasm module from the repository root:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-verify-wasm --target wasm32-unknown-unknown
   ```

3. Build the add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

4. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, with a certificate that the browser and Excel trust.
5. In Excel, choose **Insert > Add-ins > Upload My Add-in** and select `target/excel/dist/manifest.xml`.

There is no import line. After the install, type a formula that starts with `=VERIFY.` in a cell.

## Quick start

A formula that gets a result. Type it in a cell:

**Example:**

```text
=VERIFY.ABS_ERROR(1,3.5)
```

```text
2.5
```

A formula that shows an error. The expected value 0 is not allowed for a relative error:

**Example:**

```text
=VERIFY.REL_ERROR(0,1)
```

```text
#NUM! expected: invalid_input: must not be 0 for a relative error; use abs_error
```

## Functions

The formula is `=VERIFY.<FUNCTION>(arguments)`. Click a name to go to its section. Excel shows a range or a matrix result in adjacent cells (it spills). Ranges flatten in row order. Indices start at 0. The examples below show a matrix result as rows: a comma separates the cells of a row and a semicolon separates the rows.

| Excel name | What it does |
| --- | --- |
| [`VERIFY.CLASS`](#verifyclass) | Classify a double by its bit pattern. |
| [`VERIFY.CLASS_MATCH`](#verifyclass_match) | Test whether the computed value meets the expected class rules. |
| [`VERIFY.ABS_ERROR`](#verifyabs_error) | Compute the absolute error rounded once to double precision. |
| [`VERIFY.REL_ERROR`](#verifyrel_error) | Compute the absolute difference divided by the magnitude of the expected value. |
| [`VERIFY.ULP_DISTANCE`](#verifyulp_distance) | Count representable steps between two doubles. |
| [`VERIFY.ULP_SIZE`](#verifyulp_size) | Measure one ULP at the magnitude of a double. |
| [`VERIFY.PARSE_F64`](#verifyparse_f64) | Parse text directly to a double. |
| [`VERIFY.PARSE_F32`](#verifyparse_f32) | Parse text directly to single precision. |
| [`VERIFY.PARSE_EXPECT`](#verifyparse_expect) | Decode a test data expectation token. |
| [`VERIFY.LIST`](#verifylist) | Split text into nonempty items. |
| [`VERIFY.WRITE_REPR_F64`](#verifywrite_repr_f64) | Format shortest double round trip digits in Python repr layout. |
| [`VERIFY.WRITE_REPR_F32`](#verifywrite_repr_f32) | Format shortest single precision round trip digits in Python repr layout. |
| [`VERIFY.ULP_ERROR`](#verifyulp_error) | Measure absolute error in fractional ULPs. |
| [`VERIFY.SIGNED_ULP_ERROR`](#verifysigned_ulp_error) | Measure signed error in fractional ULPs. |
| [`VERIFY.MAX_ULP_ERROR`](#verifymax_ulp_error) | Find the largest absolute fractional ULP error. |
| [`VERIFY.X_BIN`](#verifyx_bin) | Locate an input on a linear or logarithmic axis. |
| [`VERIFY.ERROR_BIN`](#verifyerror_bin) | Locate an integer ULP distance in logarithmic error bins. |
| [`VERIFY.MERGE_HISTOGRAMS`](#verifymerge_histograms) | Merge counts of two histograms with equal axes. |
| [`VERIFY.HISTOGRAM_TOTAL`](#verifyhistogram_total) | Total histogram counts with saturation. |
| [`VERIFY.ERROR_QUANTILE`](#verifyerror_quantile) | Find the first error bin reaching a quantile rank. |
| [`VERIFY.PARSE_TABLE`](#verifyparse_table) | Count the columns, header lines and records of a table text. |
| [`VERIFY.READ_FILE`](#verifyread_file) | Read a file into text. |
| [`VERIFY.CHECK`](#verifycheck) | Test whether a result meets a tolerance. |
| [`VERIFY.FIRST_PASSING`](#verifyfirst_passing) | Find the first tolerance tier that a result meets. |
| [`VERIFY.MIN_ABS`](#verifymin_abs) | Find the smallest absolute tolerance that accepts a result. |
| [`VERIFY.MIN_REL`](#verifymin_rel) | Find the smallest relative tolerance that accepts a result. |
| [`VERIFY.GROWTH_FIT`](#verifygrowth_fit) | Fit the growth of error with size. |
| [`VERIFY.WRITE_SUMMARY`](#verifywrite_summary) | Write the summary text of a score. |
| [`VERIFY.WRITE_MARKDOWN`](#verifywrite_markdown) | Write the markdown report of a score. |
| [`VERIFY.L2_NORM`](#verifyl2_norm) | Compute the L2 norm. |
| [`VERIFY.L1_NORM`](#verifyl1_norm) | Compute the L1 norm. |
| [`VERIFY.REL_L2_ERROR`](#verifyrel_l2_error) | Compute the relative L2 error. |
| [`VERIFY.REL_MAX_ERROR`](#verifyrel_max_error) | Compute the relative maximum error. |
| [`VERIFY.REL_L1_ERROR`](#verifyrel_l1_error) | Compute the relative L1 error. |
| [`VERIFY.MAX_ABS_ERROR`](#verifymax_abs_error) | Find the largest absolute error. |
| [`VERIFY.MAX_ULP_DISTANCE`](#verifymax_ulp_distance) | Find the largest ULP distance. |

### `VERIFY.CLASS`

- **In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

- **Call:** `=VERIFY.CLASS(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | input units | Value in its own units | any double, including NaN and infinities. |

- **Result:** number (scalar). Unitless class number: 0 NaN, 1 -inf, 2 -normal, 3 -subnormal, 4 -zero, 5 +zero, 6 +subnormal, 7 +normal, 8 +inf.
- **Errors:** it never fails. Correct the input that the hover message names.
- **Method:** it reads the sign, exponent and fraction bits of `x`.

**Example:**

```text
=VERIFY.CLASS(1)
```

```text
7
```

### `VERIFY.CLASS_MATCH`

- **In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

- **Call:** `=VERIFY.CLASS_MATCH(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | number | input units | Expected value in its own units | any double, including NaN and infinities. |
| `got` | number | input units | Computed value in the same units | any double, including NaN and infinities. |

- **Result:** boolean (scalar). Unitless TRUE when classes match; signed zeros must match signs.
- **Errors:** it never fails. Correct the input that the hover message names.
- **Method:** it compares the classes of the two values.

**Example:**

```text
=VERIFY.CLASS_MATCH(1,2)
```

```text
TRUE
```

### `VERIFY.ABS_ERROR`

- **In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

- **Call:** `=VERIFY.ABS_ERROR(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | number | input units | Expected value in its own units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** number (scalar). Nonnegative error in the input units; NUM if the result overflows.
- **Errors:** `expected` or `got` is NaN or infinite (`#NUM!`, name `expected` or `got`). The error is larger than the largest finite float (`#NUM!`). Correct the input that the hover message names.
- **Method:** one subtraction, then the absolute value.

**Example:**

```text
=VERIFY.ABS_ERROR(1,3.5)
```

```text
2.5
```

### `VERIFY.REL_ERROR`

- **In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

- **Call:** `=VERIFY.REL_ERROR(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | number | input units | Expected value in its own units | finite nonzero double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** number (scalar). Nonnegative unitless relative error; NUM if the result overflows.
- **Errors:** a value is NaN or infinite (`#NUM!`, name `expected` or `got`). `expected` is 0 (`#NUM!`, input `expected`). The result is too large (`#NUM!`). Correct the input that the hover message names.
- **Method:** one subtraction and one division. It halves the values first when the difference would overflow.

**Example:**

```text
=VERIFY.REL_ERROR(2,3)
```

```text
0.5
```

### `VERIFY.ULP_DISTANCE`

- **In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

- **Call:** `=VERIFY.ULP_DISTANCE(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | number | input units | Value in input units | any double. |
| `b` | number | input units | Value in the same units | any double. |

- **Result:** any (scalar). ULP steps as a number or digit text; empty text for no distance.
- **Errors:** it never fails. It gives no result in the cases above. Correct the input that the hover message names.
- **Method:** it puts the floats in one order by their bit patterns, and it subtracts the two positions.

**Example:**

```text
=VERIFY.ULP_DISTANCE(2,2.5)
```

```text
1125899906842624
```

### `VERIFY.ULP_SIZE`

- **In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

- **Call:** `=VERIFY.ULP_SIZE(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | input units | Value in input units | finite double. |

- **Result:** number (scalar). ULP size in input units, including at zero and MAX.
- **Errors:** `x` is NaN or infinite (`#NUM!`, input `x`). Correct the input that the hover message names.
- **Method:** it reads the exponent of `x` from its bit pattern and builds the power of two that is the step.

**Example:**

```text
=VERIFY.ULP_SIZE(1)
```

```text
2.22044604925e-16
```

### `VERIFY.PARSE_F64`

- **In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

- **Call:** `=VERIFY.PARSE_F64(text)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | string | none | Number text in core grammar | infinities and NaNs accepted. |

- **Result:** number (scalar). Parsed value in the units of the text.
- **Errors:** the text is not a number (`#NUM!`, input `text`). Correct the input that the hover message names.
- **Method:** it uses the number reader of the Rust standard library.

**Example:**

```text
=VERIFY.PARSE_F64("1.5")
```

```text
1.5
```

### `VERIFY.PARSE_F32`

- **In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

- **Call:** `=VERIFY.PARSE_F32(text)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | string | none | Number text in core grammar | infinities and NaNs accepted. |

- **Result:** number (scalar). Single precision value in the units of the text. It rounds the value to single precision.
- **Errors:** the text is not a number (`#NUM!`, input `text`). Correct the input that the hover message names.
- **Method:** it uses the number reader of the Rust standard library.

**Example:**

```text
=VERIFY.PARSE_F32("0.1")
```

```text
0.10000000149
```

### `VERIFY.PARSE_EXPECT`

- **In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

- **Call:** `=VERIFY.PARSE_EXPECT(text)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | string | none | Exact token: -, NoValue, InvalidInput:name, Format:positive-line or Io. | none |

- **Result:** any (matrix). Unitless row [tag, name, line]; tags 0 Value, 1 NoValue, 2 InvalidInput, 3 Format, 4 Io.
- **Errors:** the text is none of these forms (`#NUM!`, input `text`). Correct the input that the hover message names.
- **Method:** it compares the text with each form.

**Example:**

```text
=VERIFY.PARSE_EXPECT("NoValue")
```

```text
1, (empty text), (empty text)
```

### `VERIFY.LIST`

- **In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

- **Call:** `=VERIFY.LIST(text, separator)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | string | none | Verbatim text | - means an empty list. |
| `separator` | string | none | Unitless delimiter | comma or semicolon. |

- **Result:** string (matrix). Verbatim items as a column.
- **Errors:** `separator` is not `,` or `;` (`#NUM!`, input `separator`). An item is empty (`#NUM!`, input `text`). Correct the input that the hover message names.
- **Method:** it splits the text at the separator.

**Example:**

```text
=VERIFY.LIST("a,b,c",",")
```

```text
a; b; c
```

### `VERIFY.WRITE_REPR_F64`

- **In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

- **Call:** `=VERIFY.WRITE_REPR_F64(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | input units | Value in input units | any double, including signed zeros, infinities and NaNs. |

- **Result:** string (scalar). Text in input units.
- **Errors:** the writer `w` gives an error. Correct the input that the hover message names.
- **Method:** it takes the shortest digits that give `x` back and sets the decimal point.

**Example:**

```text
=VERIFY.WRITE_REPR_F64(0.1)
```

```text
0.1
```

### `VERIFY.WRITE_REPR_F32`

- **In plain words:** Format shortest single precision round trip digits in Python repr layout.

- **Call:** `=VERIFY.WRITE_REPR_F32(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | input units | Value in input units, rounded to single precision | all values accepted. |

- **Result:** string (scalar). Text in input units. It rounds the value to single precision first.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `write_repr_f32` through the wasm module: format shortest single precision round trip digits in Python repr layout.

**Example:**

```text
=VERIFY.WRITE_REPR_F32(0.1)
```

```text
0.1
```

### `VERIFY.ULP_ERROR`

- **In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

- **Call:** `=VERIFY.ULP_ERROR(oracle, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `oracle` | number | input units | Reference in input units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** number (scalar). Nonnegative error in ULPs; NUM on overflow.
- **Errors:** `oracle` is NaN, infinite or too large for the type (`#NUM!`, input `oracle`). `got` is NaN or infinite (`#NUM!`, input `got`). The result is too large for `f64` (`#NUM!`). Correct the input that the hover message names.
- **Method:** it divides the difference by the exact power of two that is the step at the oracle.

**Example:**

```text
=VERIFY.ULP_ERROR(1,1.25)
```

```text
1125899906842624
```

### `VERIFY.SIGNED_ULP_ERROR`

- **In plain words:** Measure signed error in fractional ULPs.

- **Call:** `=VERIFY.SIGNED_ULP_ERROR(oracle, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `oracle` | number | input units | Reference in input units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** number (scalar). Signed ULPs, positive above the oracle; NUM on overflow.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `signed_ulp_error` through the wasm module: measure signed error in fractional ULPs.

**Example:**

```text
=VERIFY.SIGNED_ULP_ERROR(1,0.5)
```

```text
-2251799813685248
```

### `VERIFY.MAX_ULP_ERROR`

- **In plain words:** Find the largest absolute fractional ULP error.

- **Call:** `=VERIFY.MAX_ULP_ERROR(oracle, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `oracle` | range of cells | input units | Reference values in input units | nonempty range of finite doubles, row order. |
| `got` | range of cells | input units | Computed values in the same units | finite range of equal length, row order. |

- **Result:** number (matrix). Row [error in ULPs, first zero-based index].
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `max_ulp_error` through the wasm module: find the largest absolute fractional ULP error.

**Example:**

```text
=VERIFY.MAX_ULP_ERROR({1;2;3},{1;2.5;3})
```

```text
1125899906842624, 1
```

### `VERIFY.X_BIN`

- **In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

- **Call:** `=VERIFY.X_BIN(axis, bins, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `axis` | range of cells | none | Row [scale, lo, hi] | 0 linear, 1 log10; finite lo < hi, log lo > 0, linear span finite. |
| `bins` | number | none | Unitless whole bin count from 1 to 65536. | none |
| `x` | number | input units | Value in axis units | any double. |

- **Result:** number (matrix). Unitless row [kind, index]; 0 bin, 1 under, 2 over, 3 nan; index starts at zero.
- **Errors:** `lo`, `hi` or `bins` is outside its range (`#NUM!`, name `lo`, `hi` or `bins`). Correct the input that the hover message names.
- **Method:** it scales `x` to a position from 0 to 1 on the axis and multiplies by `bins`.

**Example:**

```text
=VERIFY.X_BIN({0,0,10},5,3)
```

```text
0, 1
```

### `VERIFY.ERROR_BIN`

- **In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

- **Call:** `=VERIFY.ERROR_BIN(bins, ulps)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `bins` | number | none | Unitless whole bin count from 3 to 66. | none |
| `ulps` | any | ULPs | ULP steps from 0 to 2^64-1, digit text above 2^53 | empty text means none. |

- **Result:** number (scalar). Unitless zero-based error bin.
- **Errors:** `bins` is below 3 or above 66 (`#NUM!`, input `bins`). Correct the input that the hover message names.
- **Method:** the group is the number of bits of the distance, with an upper limit.

**Example:**

```text
=VERIFY.ERROR_BIN(8,3)
```

```text
2
```

### `VERIFY.MERGE_HISTOGRAMS`

- **In plain words:** Merge counts of two histograms with equal axes.

- **Call:** `=VERIFY.MERGE_HISTOGRAMS(into, from)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `into` | range of cells | ULPs | Axis row [scale, lo, hi], then [x, u64 ulps, present] samples | 0 linear, 1 log10; present 0 none, 1 distance. |
| `from` | range of cells | ULPs | Same layout and axis | finite increasing bounds, log lo > 0; u64 ULPs or digit text. |

- **Result:** any (matrix). Unitless column of 32 counts in x then error bin order; digit text above 2^53.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `merge_histograms` through the wasm module: merge counts of two histograms with equal axes.

**Example:**

```text
=VERIFY.MERGE_HISTOGRAMS({0,0,10;5,1,1},{0,0,10;6,2,1})
```

```text
0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 1; 1; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0
```

### `VERIFY.HISTOGRAM_TOTAL`

- **In plain words:** Total histogram counts with saturation.

- **Call:** `=VERIFY.HISTOGRAM_TOTAL(h)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | range of cells | ULPs | Axis row [scale, lo, hi], then [x, u64 ulps, present] samples | 0 linear, 1 log10; finite lo < hi, log lo > 0; present 0 or 1. |

- **Result:** any (scalar). Unitless count including outside inputs, saturated at 2^64-1; digit text above 2^53.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `histogram_total` through the wasm module: total histogram counts with saturation.

**Example:**

```text
=VERIFY.HISTOGRAM_TOTAL({0,0,10;5,1,1;20,0,0})
```

```text
2
```

### `VERIFY.ERROR_QUANTILE`

- **In plain words:** Find the first error bin reaching a quantile rank.

- **Call:** `=VERIFY.ERROR_QUANTILE(h, num, den)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | range of cells | ULPs | Axis row [scale, lo, hi], then [x, u64 ulps, present] samples | 0 linear, 1 log10; finite lo < hi, log lo > 0; present 0 or 1; outside excluded. |
| `num` | any | none | Unitless u64 quantile numerator, at most den | digit text accepted. |
| `den` | any | none | Unitless u64 quantile denominator, greater than zero | digit text accepted. |

- **Result:** any (scalar). Unitless zero-based error bin, or empty text when no inside samples exist.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `error_quantile` through the wasm module: find the first error bin reaching a quantile rank.

**Example:**

```text
=VERIFY.ERROR_QUANTILE({0,0,10;5,1,1;6,2,1},1,2)
```

```text
1
```

### `VERIFY.PARSE_TABLE`

- **In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

- **Call:** `=VERIFY.PARSE_TABLE(text)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | string | none | Table text in core grammar | unitless lines. |

- **Result:** number (matrix). Unitless row [columns, header lines, records].
- **Errors:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`#VALUE!`, with the line number). Correct the input that the hover message names.
- **Method:** it reads the text line by line and checks each line.

**Example:**

```text
=VERIFY.PARSE_TABLE("")
```

```text
#VALUE! format: missing column line
```

### `VERIFY.READ_FILE`

- **In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

- **Call:** `=VERIFY.READ_FILE(path)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `path` | string | none | File path as text | no unit. |

- **Result:** string (scalar). File content as text.
- **Errors:** the file cannot be read or is not UTF-8 text (`#VALUE!`). Correct the input that the hover message names.
- **Method:** it calls the file reader of the Rust standard library.

**Example:**

```text
=VERIFY.READ_FILE("data.tsv")
```

```text
#VALUE! io: the file could not be read
```

### `VERIFY.CHECK`

- **In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

- **Call:** `=VERIFY.CHECK(tolerance, expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tolerance` | range of cells | ULPs | Row [kind, a, b] | 0 abs a and rel b, finite and nonnegative; 1 ULPs a, u64 or digit text. |
| `expected` | number | input units | Expected value in its own units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** boolean (scalar). Unitless TRUE when the tolerance is met.
- **Errors:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`#NUM!`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`#NUM!`, input `expected`). Correct the input that the hover message names.
- **Method:** it compares the ULP distance with `n`, or the error with `abs + rel * |expected|`.

**Example:**

```text
=VERIFY.CHECK({0,0.5,0},1,1.25)
```

```text
TRUE
```

### `VERIFY.FIRST_PASSING`

- **In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

- **Call:** `=VERIFY.FIRST_PASSING(tiers, expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tiers` | range of cells | none | Rows [kind, a, b] as for CHECK, in tier order. | none |
| `expected` | number | input units | Expected value in its own units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** any (scalar). Unitless zero-based tier, or empty text when none passes.
- **Errors:** the list is empty (`#NUM!`, input `tiers`). A tier fails in `check`. The first such error is returned at once. Correct the input that the hover message names.
- **Method:** it calls `check` for each tier in order and stops at the first pass.

**Example:**

```text
=VERIFY.FIRST_PASSING({0,0.01,0;0,0.5,0},1,1.25)
```

```text
1
```

### `VERIFY.MIN_ABS`

- **In plain words:** Find the smallest absolute tolerance that accepts a result.

- **Call:** `=VERIFY.MIN_ABS(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | number | input units | Expected value in its own units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** number (scalar). Nonnegative absolute tolerance in the input units.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `min_abs` through the wasm module: find the smallest absolute tolerance that accepts a result.

**Example:**

```text
=VERIFY.MIN_ABS(1,1.25)
```

```text
0.25
```

### `VERIFY.MIN_REL`

- **In plain words:** Find the smallest relative tolerance that accepts a result.

- **Call:** `=VERIFY.MIN_REL(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | number | input units | Expected value in its own units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** number (scalar). Nonnegative unitless relative tolerance.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `min_rel` through the wasm module: find the smallest relative tolerance that accepts a result.

**Example:**

```text
=VERIFY.MIN_REL(4,5)
```

```text
0.25
```

### `VERIFY.GROWTH_FIT`

- **In plain words:** Fit the growth of error with size.

- **Call:** `=VERIFY.GROWTH_FIT(sizes, errors)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sizes` | range of cells | none | Sizes, unitless | finite positive doubles, row order. |
| `errors` | range of cells | ULPs | Errors in ULPs | finite nonnegative range of equal length, row order. |

- **Result:** number (matrix). Row [exponent, intercept], unitless.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `growth_fit` through the wasm module: fit the growth of error with size.

**Example:**

```text
=VERIFY.GROWTH_FIT({1,2,4,8},{1,2,4,8})
```

```text
1, 0
```

### `VERIFY.WRITE_SUMMARY`

- **In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

- **Call:** `=VERIFY.WRITE_SUMMARY(w, score)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | any | none | Unitless output marker | the text is returned and not written. |
| `score` | range of cells | none | Three tolerance rows [kind, a, b], an axis row [scale, lo, hi], then case rows [index, input, expected, got]. | none |

- **Result:** string (scalar). Summary text.
- **Errors:** the writer `w` gives an error. Correct the input that the hover message names.
- **Method:** it writes each count in a fixed order.

**Example:**

```text
=VERIFY.WRITE_SUMMARY("",{0,0,0,0;0,0,0,0;0,0,0,0;0,0,2,0;0,1,1,1})
```

```text
cases=1;passed=1,0,0;failed=0;class=0;unscored=0;max_ulps=0@0;max_abs=0x0000000000000000@0;cells=2:0:1;under=0;over=0;nan=0
```

### `VERIFY.WRITE_MARKDOWN`

- **In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

- **Call:** `=VERIFY.WRITE_MARKDOWN(w, title, score)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | any | none | Unitless output marker | the text is returned and not written. |
| `title` | string | none | Report title as text. | none |
| `score` | range of cells | none | Layout as for WRITE_SUMMARY. | none |

- **Result:** string (scalar). Markdown text.
- **Errors:** the writer `w` gives an error. Correct the input that the hover message names.
- **Method:** it writes one table row for each measure.

**Example:**

```text
=VERIFY.WRITE_MARKDOWN("","Sample",{0,0,0,0;0,0,0,0;0,0,0,0;0,0,2,0;0,1,1,1})
```

```text
## Sample

| measure | value |
|---|---|
| cases | 1 |
| tier 1: abs 0.0 + rel 0.0 | 1 |
| tier 2: abs 0.0 + rel 0.0 | 0 |
| tier 3: abs 0.0 + rel 0.0 | 0 |
| failed | 0 |
| class mismatch | 0 |
| no verdict | 0 |
| largest ULP distance | 0 (case 0) |
| largest absolute error | 0.0 (case 0) |

| input bin | e0 | e1 | e2 | e3 | e4 | e5 | e6 | e7 |
|---|---|---|---|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

outside the input range: under 0, over 0, NaN 0

```

### `VERIFY.L2_NORM`

- **In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

- **Call:** `=VERIFY.L2_NORM(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | range of cells | input units | Values in input units | finite range, row order. |

- **Result:** number (scalar). Norm in the input units; NUM on overflow.
- **Errors:** the list is empty, or a value is NaN or infinite (`#NUM!`, input `x`). The norm is too large for the type (`#NUM!`). Correct the input that the hover message names.
- **Method:** it divides each value by the largest one before it squares, so the squares do not overflow.

**Example:**

```text
=VERIFY.L2_NORM({3;4})
```

```text
5
```

### `VERIFY.L1_NORM`

- **In plain words:** Compute the L1 norm.

- **Call:** `=VERIFY.L1_NORM(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | range of cells | input units | Values in input units | finite range, row order. |

- **Result:** number (scalar). Norm in the input units; NUM on overflow.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `l1_norm` through the wasm module: compute the L1 norm.

**Example:**

```text
=VERIFY.L1_NORM({3;-4})
```

```text
7
```

### `VERIFY.REL_L2_ERROR`

- **In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

- **Call:** `=VERIFY.REL_L2_ERROR(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | range of cells | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | range of cells | input units | Computed values in the same units | range of equal length. |

- **Result:** number (scalar). Unitless relative error.
- **Errors:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`#NUM!`, name `expected` or `got`). A norm or the quotient is too large (`#NUM!`). Correct the input that the hover message names.
- **Method:** it subtracts value by value, then divides one l2 norm by the other.

**Example:**

```text
=VERIFY.REL_L2_ERROR({3;4},{3;4.5})
```

```text
0.1
```

### `VERIFY.REL_MAX_ERROR`

- **In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

- **Call:** `=VERIFY.REL_MAX_ERROR(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | range of cells | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | range of cells | input units | Computed values in the same units | range of equal length. |

- **Result:** number (scalar). Unitless relative error.
- **Errors:** the same input rules fail as for `rel_l2_error` (`#NUM!`). A difference or the quotient is too large (`#NUM!`). Correct the input that the hover message names.
- **Method:** it takes the largest difference and the largest expected value, and divides.

**Example:**

```text
=VERIFY.REL_MAX_ERROR({2;4},{2;5})
```

```text
0.25
```

### `VERIFY.REL_L1_ERROR`

- **In plain words:** Compute the relative L1 error.

- **Call:** `=VERIFY.REL_L1_ERROR(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | range of cells | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | range of cells | input units | Computed values in the same units | range of equal length. |

- **Result:** number (scalar). Unitless relative error.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `rel_l1_error` through the wasm module: compute the relative L1 error.

**Example:**

```text
=VERIFY.REL_L1_ERROR({2;4},{2;5})
```

```text
0.166666666667
```

### `VERIFY.MAX_ABS_ERROR`

- **In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

- **Call:** `=VERIFY.MAX_ABS_ERROR(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | range of cells | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | range of cells | input units | Computed values in the same units | range of equal length. |

- **Result:** number (matrix). Row [error in input units, first zero-based index].
- **Errors:** `expected` is empty or not finite, or `got` has another length or is not finite (`#NUM!`, name `expected` or `got`). A difference is too large (`#NUM!`). Correct the input that the hover message names.
- **Method:** it goes through the lists once and keeps the largest difference.

**Example:**

```text
=VERIFY.MAX_ABS_ERROR({1;2;3},{1;2.5;3})
```

```text
0.5, 1
```

### `VERIFY.MAX_ULP_DISTANCE`

- **In plain words:** Find the largest ULP distance.

- **Call:** `=VERIFY.MAX_ULP_DISTANCE(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | range of cells | input units | Expected values in input units | nonempty range, row order. |
| `got` | range of cells | input units | Computed values in the same units | range of equal length. |

- **Result:** any (matrix). Row [distance in ULPs as number or digit text, first zero-based index].
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `max_ulp_distance` through the wasm module: find the largest ULP distance.

**Example:**

```text
=VERIFY.MAX_ULP_DISTANCE({1;2;3},{1;2.5;3})
```

```text
1125899906842624, 1
```

## Errors

| Failure | Excel cell | Cause |
| --- | --- | --- |
| `invalid_input` | `#NUM!` | An input is outside its limit. |
| `no_value` | `#NUM!` | The result cannot be shown, for example an overflow. |
| `format`, `io`, `bad_call` and other wrapper errors | `#VALUE!` | A text is malformed, a file cannot be read, or the call is wrong. |

Hover over the error cell to read its message. The message has the input name when there is one, then the message of the library. For example: `expected: invalid_input: must not be 0 for a relative error; use abs_error`.
`READ_FILE` has no file system in the add-in and always gives `#VALUE!` (`io`). To fix an error, correct the input that the message names.

## Number types

- Calculations use double precision (64 bits). `PARSE_F32` and `WRITE_REPR_F32` round to single precision (32 bits) and give the result as an Excel number or text.
- A whole count or ULP distance can reach 18446744073709551615. Excel keeps only 15 digits, so write a number above 9007199254740991 as text of digits. Such large results come back as text of digits. Empty text means that there is no value.
- A truth value is `TRUE` or `FALSE`.
- Units are those of your data: the expected and the computed value must use the same unit.

## Accuracy

The library results were compared with reference results from an independent oracle. The comparison covers 24 functions, each in `f64` and `f32` where both exist, and 7439 rows of test data in all. A row of the report gives, for one function and one type, the number of rows and the largest error. For `ulp_distance`, `ulp_size` and `class` the largest error is 0. The largest value in the whole report is 4.755e+14, for `rel_l2_error` in `f64`; that function compares sums over many values, so its error depends on the data. See the [validation report](https://github.com/ricemath/ricemath-verify/blob/main/docs/validation-report.json) for every row. The binding returns the bits of the core result, so these numbers hold for this language too.

## Release notes

Newest first. Only the changes that a user of this language can see are listed.

### Unreleased

- A first page for Excel: the install steps for the Office add-in and the list of all functions with an example for each.
- The page now explains every function in plain words, with its inputs, result, errors and an example.
- This language is in this repository and in no package registry. Build it from a checkout.

### 0.1.1 and 0.1.0

- These releases have no package for this language.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-verify/blob/main/CHANGELOG.md).

## Help

To report a fault or to ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-verify/issues).

## Technical notes

These notes are for people who maintain the add-in. The XLL has its own text on the [XLL page](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel-xll.md).

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md)

`ricemath-verify` is a small library that helps you check a number that a program gives you. A program that does maths on a computer often gives an answer that is a little wrong. The error is small, because a computer keeps only a limited number of digits. This library tells you how big the error is, and if the error is small enough for your purpose. Test writers use it to check maths code, for example a library that computes square roots or Fourier transforms. Here is an example. You write a function that must give 2.0, and it gives 2.0000000000000004. The library tells you that the two numbers are 2 steps apart, and that the answer passes a limit of 4 steps.

### Install

This language is in this repository. It is in no package registry and not in AppSource. Build it from a checkout. Two kinds of add-in exist. Both give the same names `VERIFY.<FUNCTION>`. **Load only one of them** in a workbook session.

- **Office add-in (this page).** It uses web technology and a WebAssembly module. It works in Excel for the web, Mac and Windows where Excel supports CustomFunctionsRuntime and SharedRuntime 1.1. It needs a small local web server for the test install (sideload). It has the 36 functions below.
- **XLL.** It is a native add-in for 64-bit Excel for Windows only. It needs no web server. Choose it when you use Windows desktop Excel and want no server. Its install steps and its technical text are on the [XLL page](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel-xll.md). Its functions and array forms differ a little; see that page.

Choose the Office add-in when you use Excel for the web or Mac, or when you want all 36 functions. Choose the XLL for Windows desktop Excel without a server.

To install the Office add-in, use Node 22 or later and the Rust target `wasm32-unknown-unknown`:

1. Install the Rust target once: `rustup target add wasm32-unknown-unknown`.
2. Build the wasm module from the repository root:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-verify-wasm --target wasm32-unknown-unknown
   ```

3. Build the add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

4. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, with a certificate that the browser and Excel trust.
5. In Excel, choose **Insert > Add-ins > Upload My Add-in** and select `target/excel/dist/manifest.xml`.

There is no import line. After the install, type a formula that starts with `=VERIFY.` in a cell.

### Quick start

A formula that gets a result. Type it in a cell:

**Example:**

```text
=VERIFY.ABS_ERROR(1,3.5)
```

```text
2.5
```

A formula that shows an error. The expected value 0 is not allowed for a relative error:

**Example:**

```text
=VERIFY.REL_ERROR(0,1)
```

```text
#NUM! expected: invalid_input: must not be 0 for a relative error; use abs_error
```

### Functions

The formula is `=VERIFY.<FUNCTION>(arguments)`. Click a name to go to its section. Excel shows a range or a matrix result in adjacent cells (it spills). Ranges flatten in row order. Indices start at 0. The examples below show a matrix result as rows: a comma separates the cells of a row and a semicolon separates the rows.

| Excel name | What it does |
| --- | --- |
| [`VERIFY.CLASS`](#verifyclass) | Classify a double by its bit pattern. |
| [`VERIFY.CLASS_MATCH`](#verifyclass_match) | Test whether the computed value meets the expected class rules. |
| [`VERIFY.ABS_ERROR`](#verifyabs_error) | Compute the absolute error rounded once to double precision. |
| [`VERIFY.REL_ERROR`](#verifyrel_error) | Compute the absolute difference divided by the magnitude of the expected value. |
| [`VERIFY.ULP_DISTANCE`](#verifyulp_distance) | Count representable steps between two doubles. |
| [`VERIFY.ULP_SIZE`](#verifyulp_size) | Measure one ULP at the magnitude of a double. |
| [`VERIFY.PARSE_F64`](#verifyparse_f64) | Parse text directly to a double. |
| [`VERIFY.PARSE_F32`](#verifyparse_f32) | Parse text directly to single precision. |
| [`VERIFY.PARSE_EXPECT`](#verifyparse_expect) | Decode a fixture expectation token. |
| [`VERIFY.LIST`](#verifylist) | Split text into nonempty items. |
| [`VERIFY.WRITE_REPR_F64`](#verifywrite_repr_f64) | Format shortest double round trip digits in Python repr layout. |
| [`VERIFY.WRITE_REPR_F32`](#verifywrite_repr_f32) | Format shortest single precision round trip digits in Python repr layout. |
| [`VERIFY.ULP_ERROR`](#verifyulp_error) | Measure absolute error in fractional ULPs. |
| [`VERIFY.SIGNED_ULP_ERROR`](#verifysigned_ulp_error) | Measure signed error in fractional ULPs. |
| [`VERIFY.MAX_ULP_ERROR`](#verifymax_ulp_error) | Find the largest absolute fractional ULP error. |
| [`VERIFY.X_BIN`](#verifyx_bin) | Locate an input on a linear or logarithmic axis. |
| [`VERIFY.ERROR_BIN`](#verifyerror_bin) | Locate an integer ULP distance in logarithmic error bins. |
| [`VERIFY.MERGE_HISTOGRAMS`](#verifymerge_histograms) | Merge counts of two histograms with equal axes. |
| [`VERIFY.HISTOGRAM_TOTAL`](#verifyhistogram_total) | Total histogram counts with saturation. |
| [`VERIFY.ERROR_QUANTILE`](#verifyerror_quantile) | Find the first error bin reaching a quantile rank. |
| [`VERIFY.PARSE_TABLE`](#verifyparse_table) | Count the columns, header lines and records of a table text. |
| [`VERIFY.READ_FILE`](#verifyread_file) | Read a file into text. |
| [`VERIFY.CHECK`](#verifycheck) | Test whether a result meets a tolerance. |
| [`VERIFY.FIRST_PASSING`](#verifyfirst_passing) | Find the first tolerance tier that a result meets. |
| [`VERIFY.MIN_ABS`](#verifymin_abs) | Find the smallest absolute tolerance that accepts a result. |
| [`VERIFY.MIN_REL`](#verifymin_rel) | Find the smallest relative tolerance that accepts a result. |
| [`VERIFY.GROWTH_FIT`](#verifygrowth_fit) | Fit the growth of error with size. |
| [`VERIFY.WRITE_SUMMARY`](#verifywrite_summary) | Write the summary text of a score. |
| [`VERIFY.WRITE_MARKDOWN`](#verifywrite_markdown) | Write the markdown report of a score. |
| [`VERIFY.L2_NORM`](#verifyl2_norm) | Compute the L2 norm. |
| [`VERIFY.L1_NORM`](#verifyl1_norm) | Compute the L1 norm. |
| [`VERIFY.REL_L2_ERROR`](#verifyrel_l2_error) | Compute the relative L2 error. |
| [`VERIFY.REL_MAX_ERROR`](#verifyrel_max_error) | Compute the relative maximum error. |
| [`VERIFY.REL_L1_ERROR`](#verifyrel_l1_error) | Compute the relative L1 error. |
| [`VERIFY.MAX_ABS_ERROR`](#verifymax_abs_error) | Find the largest absolute error. |
| [`VERIFY.MAX_ULP_DISTANCE`](#verifymax_ulp_distance) | Find the largest ULP distance. |

#### `VERIFY.CLASS`

- **In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

- **Call:** `=VERIFY.CLASS(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | input units | Value in its own units | any double, including NaN and infinities. |

- **Result:** number (scalar). Unitless class number: 0 NaN, 1 -inf, 2 -normal, 3 -subnormal, 4 -zero, 5 +zero, 6 +subnormal, 7 +normal, 8 +inf.
- **Errors:** it never fails. Correct the input that the hover message names.
- **Method:** it reads the sign, exponent and fraction bits of `x`.

**Example:**

```text
=VERIFY.CLASS(1)
```

```text
7
```

#### `VERIFY.CLASS_MATCH`

- **In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

- **Call:** `=VERIFY.CLASS_MATCH(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | number | input units | Expected value in its own units | any double, including NaN and infinities. |
| `got` | number | input units | Computed value in the same units | any double, including NaN and infinities. |

- **Result:** boolean (scalar). Unitless TRUE when classes match; signed zeros must match signs.
- **Errors:** it never fails. Correct the input that the hover message names.
- **Method:** it compares the classes of the two values.

**Example:**

```text
=VERIFY.CLASS_MATCH(1,2)
```

```text
TRUE
```

#### `VERIFY.ABS_ERROR`

- **In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

- **Call:** `=VERIFY.ABS_ERROR(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | number | input units | Expected value in its own units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** number (scalar). Nonnegative error in the input units; NUM if the result overflows.
- **Errors:** `expected` or `got` is NaN or infinite (`#NUM!`, name `expected` or `got`). The error is larger than the largest finite float (`#NUM!`). Correct the input that the hover message names.
- **Method:** one subtraction, then the absolute value.

**Example:**

```text
=VERIFY.ABS_ERROR(1,3.5)
```

```text
2.5
```

#### `VERIFY.REL_ERROR`

- **In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

- **Call:** `=VERIFY.REL_ERROR(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | number | input units | Expected value in its own units | finite nonzero double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** number (scalar). Nonnegative unitless relative error; NUM if the result overflows.
- **Errors:** a value is NaN or infinite (`#NUM!`, name `expected` or `got`). `expected` is 0 (`#NUM!`, input `expected`). The result is too large (`#NUM!`). Correct the input that the hover message names.
- **Method:** one subtraction and one division. It halves the values first when the difference would overflow.

**Example:**

```text
=VERIFY.REL_ERROR(2,3)
```

```text
0.5
```

#### `VERIFY.ULP_DISTANCE`

- **In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

- **Call:** `=VERIFY.ULP_DISTANCE(a, b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | number | input units | Value in input units | any double. |
| `b` | number | input units | Value in the same units | any double. |

- **Result:** any (scalar). ULP steps as a number or digit text; empty text for no distance.
- **Errors:** it never fails. It gives no result in the cases above. Correct the input that the hover message names.
- **Method:** it puts the floats in one order by their bit patterns, and it subtracts the two positions.

**Example:**

```text
=VERIFY.ULP_DISTANCE(2,2.5)
```

```text
1125899906842624
```

#### `VERIFY.ULP_SIZE`

- **In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

- **Call:** `=VERIFY.ULP_SIZE(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | input units | Value in input units | finite double. |

- **Result:** number (scalar). ULP size in input units, including at zero and MAX.
- **Errors:** `x` is NaN or infinite (`#NUM!`, input `x`). Correct the input that the hover message names.
- **Method:** it reads the exponent of `x` from its bit pattern and builds the power of two that is the step.

**Example:**

```text
=VERIFY.ULP_SIZE(1)
```

```text
2.22044604925e-16
```

#### `VERIFY.PARSE_F64`

- **In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

- **Call:** `=VERIFY.PARSE_F64(text)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | string | none | Number text in core grammar | infinities and NaNs accepted. |

- **Result:** number (scalar). Parsed value in the units of the text.
- **Errors:** the text is not a number (`#NUM!`, input `text`). Correct the input that the hover message names.
- **Method:** it uses the number reader of the Rust standard library.

**Example:**

```text
=VERIFY.PARSE_F64("1.5")
```

```text
1.5
```

#### `VERIFY.PARSE_F32`

- **In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

- **Call:** `=VERIFY.PARSE_F32(text)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | string | none | Number text in core grammar | infinities and NaNs accepted. |

- **Result:** number (scalar). Single precision value in the units of the text. It rounds the value to single precision.
- **Errors:** the text is not a number (`#NUM!`, input `text`). Correct the input that the hover message names.
- **Method:** it uses the number reader of the Rust standard library.

**Example:**

```text
=VERIFY.PARSE_F32("0.1")
```

```text
0.10000000149
```

#### `VERIFY.PARSE_EXPECT`

- **In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

- **Call:** `=VERIFY.PARSE_EXPECT(text)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | string | none | Exact token: -, NoValue, InvalidInput:name, Format:positive-line or Io. | none |

- **Result:** any (matrix). Unitless row [tag, name, line]; tags 0 Value, 1 NoValue, 2 InvalidInput, 3 Format, 4 Io.
- **Errors:** the text is none of these forms (`#NUM!`, input `text`). Correct the input that the hover message names.
- **Method:** it compares the text with each form.

**Example:**

```text
=VERIFY.PARSE_EXPECT("NoValue")
```

```text
1, (empty text), (empty text)
```

#### `VERIFY.LIST`

- **In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

- **Call:** `=VERIFY.LIST(text, separator)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | string | none | Verbatim text | - means an empty list. |
| `separator` | string | none | Unitless delimiter | comma or semicolon. |

- **Result:** string (matrix). Verbatim items as a column.
- **Errors:** `separator` is not `,` or `;` (`#NUM!`, input `separator`). An item is empty (`#NUM!`, input `text`). Correct the input that the hover message names.
- **Method:** it splits the text at the separator.

**Example:**

```text
=VERIFY.LIST("a,b,c",",")
```

```text
a; b; c
```

#### `VERIFY.WRITE_REPR_F64`

- **In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

- **Call:** `=VERIFY.WRITE_REPR_F64(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | input units | Value in input units | any double, including signed zeros, infinities and NaNs. |

- **Result:** string (scalar). Text in input units.
- **Errors:** the writer `w` gives an error. Correct the input that the hover message names.
- **Method:** it takes the shortest digits that give `x` back and sets the decimal point.

**Example:**

```text
=VERIFY.WRITE_REPR_F64(0.1)
```

```text
0.1
```

#### `VERIFY.WRITE_REPR_F32`

- **In plain words:** Format shortest single precision round trip digits in Python repr layout.

- **Call:** `=VERIFY.WRITE_REPR_F32(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | number | input units | Value in input units, rounded to single precision | all values accepted. |

- **Result:** string (scalar). Text in input units. It rounds the value to single precision first.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `write_repr_f32` through the wasm module: format shortest single precision round trip digits in Python repr layout.

**Example:**

```text
=VERIFY.WRITE_REPR_F32(0.1)
```

```text
0.1
```

#### `VERIFY.ULP_ERROR`

- **In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

- **Call:** `=VERIFY.ULP_ERROR(oracle, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `oracle` | number | input units | Reference in input units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** number (scalar). Nonnegative error in ULPs; NUM on overflow.
- **Errors:** `oracle` is NaN, infinite or too large for the type (`#NUM!`, input `oracle`). `got` is NaN or infinite (`#NUM!`, input `got`). The result is too large for `f64` (`#NUM!`). Correct the input that the hover message names.
- **Method:** it divides the difference by the exact power of two that is the step at the oracle.

**Example:**

```text
=VERIFY.ULP_ERROR(1,1.25)
```

```text
1125899906842624
```

#### `VERIFY.SIGNED_ULP_ERROR`

- **In plain words:** Measure signed error in fractional ULPs.

- **Call:** `=VERIFY.SIGNED_ULP_ERROR(oracle, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `oracle` | number | input units | Reference in input units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** number (scalar). Signed ULPs, positive above the oracle; NUM on overflow.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `signed_ulp_error` through the wasm module: measure signed error in fractional ULPs.

**Example:**

```text
=VERIFY.SIGNED_ULP_ERROR(1,0.5)
```

```text
-2251799813685248
```

#### `VERIFY.MAX_ULP_ERROR`

- **In plain words:** Find the largest absolute fractional ULP error.

- **Call:** `=VERIFY.MAX_ULP_ERROR(oracle, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `oracle` | range of cells | input units | Reference values in input units | nonempty range of finite doubles, row order. |
| `got` | range of cells | input units | Computed values in the same units | finite range of equal length, row order. |

- **Result:** number (matrix). Row [error in ULPs, first zero-based index].
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `max_ulp_error` through the wasm module: find the largest absolute fractional ULP error.

**Example:**

```text
=VERIFY.MAX_ULP_ERROR({1;2;3},{1;2.5;3})
```

```text
1125899906842624, 1
```

#### `VERIFY.X_BIN`

- **In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

- **Call:** `=VERIFY.X_BIN(axis, bins, x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `axis` | range of cells | none | Row [scale, lo, hi] | 0 linear, 1 log10; finite lo < hi, log lo > 0, linear span finite. |
| `bins` | number | none | Unitless whole bin count from 1 to 65536. | none |
| `x` | number | input units | Value in axis units | any double. |

- **Result:** number (matrix). Unitless row [kind, index]; 0 bin, 1 under, 2 over, 3 nan; index starts at zero.
- **Errors:** `lo`, `hi` or `bins` is outside its range (`#NUM!`, name `lo`, `hi` or `bins`). Correct the input that the hover message names.
- **Method:** it scales `x` to a position from 0 to 1 on the axis and multiplies by `bins`.

**Example:**

```text
=VERIFY.X_BIN({0,0,10},5,3)
```

```text
0, 1
```

#### `VERIFY.ERROR_BIN`

- **In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

- **Call:** `=VERIFY.ERROR_BIN(bins, ulps)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `bins` | number | none | Unitless whole bin count from 3 to 66. | none |
| `ulps` | any | ULPs | ULP steps from 0 to 2^64-1, digit text above 2^53 | empty text means none. |

- **Result:** number (scalar). Unitless zero-based error bin.
- **Errors:** `bins` is below 3 or above 66 (`#NUM!`, input `bins`). Correct the input that the hover message names.
- **Method:** the group is the number of bits of the distance, with an upper limit.

**Example:**

```text
=VERIFY.ERROR_BIN(8,3)
```

```text
2
```

#### `VERIFY.MERGE_HISTOGRAMS`

- **In plain words:** Merge counts of two histograms with equal axes.

- **Call:** `=VERIFY.MERGE_HISTOGRAMS(into, from)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `into` | range of cells | ULPs | Axis row [scale, lo, hi], then [x, u64 ulps, present] samples | 0 linear, 1 log10; present 0 none, 1 distance. |
| `from` | range of cells | ULPs | Same layout and axis | finite increasing bounds, log lo > 0; u64 ULPs or digit text. |

- **Result:** any (matrix). Unitless column of 32 counts in x then error bin order; digit text above 2^53.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `merge_histograms` through the wasm module: merge counts of two histograms with equal axes.

**Example:**

```text
=VERIFY.MERGE_HISTOGRAMS({0,0,10;5,1,1},{0,0,10;6,2,1})
```

```text
0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 1; 1; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0; 0
```

#### `VERIFY.HISTOGRAM_TOTAL`

- **In plain words:** Total histogram counts with saturation.

- **Call:** `=VERIFY.HISTOGRAM_TOTAL(h)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | range of cells | ULPs | Axis row [scale, lo, hi], then [x, u64 ulps, present] samples | 0 linear, 1 log10; finite lo < hi, log lo > 0; present 0 or 1. |

- **Result:** any (scalar). Unitless count including outside inputs, saturated at 2^64-1; digit text above 2^53.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `histogram_total` through the wasm module: total histogram counts with saturation.

**Example:**

```text
=VERIFY.HISTOGRAM_TOTAL({0,0,10;5,1,1;20,0,0})
```

```text
2
```

#### `VERIFY.ERROR_QUANTILE`

- **In plain words:** Find the first error bin reaching a quantile rank.

- **Call:** `=VERIFY.ERROR_QUANTILE(h, num, den)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h` | range of cells | ULPs | Axis row [scale, lo, hi], then [x, u64 ulps, present] samples | 0 linear, 1 log10; finite lo < hi, log lo > 0; present 0 or 1; outside excluded. |
| `num` | any | none | Unitless u64 quantile numerator, at most den | digit text accepted. |
| `den` | any | none | Unitless u64 quantile denominator, greater than zero | digit text accepted. |

- **Result:** any (scalar). Unitless zero-based error bin, or empty text when no inside samples exist.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `error_quantile` through the wasm module: find the first error bin reaching a quantile rank.

**Example:**

```text
=VERIFY.ERROR_QUANTILE({0,0,10;5,1,1;6,2,1},1,2)
```

```text
1
```

#### `VERIFY.PARSE_TABLE`

- **In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

- **Call:** `=VERIFY.PARSE_TABLE(text)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `text` | string | none | Table text in core grammar | unitless lines. |

- **Result:** number (matrix). Unitless row [columns, header lines, records].
- **Errors:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`#VALUE!`, with the line number). Correct the input that the hover message names.
- **Method:** it reads the text line by line and checks each line.

**Example:**

```text
=VERIFY.PARSE_TABLE("")
```

```text
#VALUE! format: missing column line
```

#### `VERIFY.READ_FILE`

- **In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

- **Call:** `=VERIFY.READ_FILE(path)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `path` | string | none | File path as text | no unit. |

- **Result:** string (scalar). File content as text.
- **Errors:** the file cannot be read or is not UTF-8 text (`#VALUE!`). Correct the input that the hover message names.
- **Method:** it calls the file reader of the Rust standard library.

**Example:**

```text
=VERIFY.READ_FILE("data.tsv")
```

```text
#VALUE! io: the file could not be read
```

#### `VERIFY.CHECK`

- **In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

- **Call:** `=VERIFY.CHECK(tolerance, expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tolerance` | range of cells | ULPs | Row [kind, a, b] | 0 abs a and rel b, finite and nonnegative; 1 ULPs a, u64 or digit text. |
| `expected` | number | input units | Expected value in its own units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** boolean (scalar). Unitless TRUE when the tolerance is met.
- **Errors:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`#NUM!`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`#NUM!`, input `expected`). Correct the input that the hover message names.
- **Method:** it compares the ULP distance with `n`, or the error with `abs + rel * |expected|`.

**Example:**

```text
=VERIFY.CHECK({0,0.5,0},1,1.25)
```

```text
TRUE
```

#### `VERIFY.FIRST_PASSING`

- **In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

- **Call:** `=VERIFY.FIRST_PASSING(tiers, expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tiers` | range of cells | none | Rows [kind, a, b] as for CHECK, in tier order. | none |
| `expected` | number | input units | Expected value in its own units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** any (scalar). Unitless zero-based tier, or empty text when none passes.
- **Errors:** the list is empty (`#NUM!`, input `tiers`). A tier fails in `check`. The first such error is returned at once. Correct the input that the hover message names.
- **Method:** it calls `check` for each tier in order and stops at the first pass.

**Example:**

```text
=VERIFY.FIRST_PASSING({0,0.01,0;0,0.5,0},1,1.25)
```

```text
1
```

#### `VERIFY.MIN_ABS`

- **In plain words:** Find the smallest absolute tolerance that accepts a result.

- **Call:** `=VERIFY.MIN_ABS(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | number | input units | Expected value in its own units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** number (scalar). Nonnegative absolute tolerance in the input units.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `min_abs` through the wasm module: find the smallest absolute tolerance that accepts a result.

**Example:**

```text
=VERIFY.MIN_ABS(1,1.25)
```

```text
0.25
```

#### `VERIFY.MIN_REL`

- **In plain words:** Find the smallest relative tolerance that accepts a result.

- **Call:** `=VERIFY.MIN_REL(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | number | input units | Expected value in its own units | finite double. |
| `got` | number | input units | Computed value in the same units | finite double. |

- **Result:** number (scalar). Nonnegative unitless relative tolerance.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `min_rel` through the wasm module: find the smallest relative tolerance that accepts a result.

**Example:**

```text
=VERIFY.MIN_REL(4,5)
```

```text
0.25
```

#### `VERIFY.GROWTH_FIT`

- **In plain words:** Fit the growth of error with size.

- **Call:** `=VERIFY.GROWTH_FIT(sizes, errors)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sizes` | range of cells | none | Sizes, unitless | finite positive doubles, row order. |
| `errors` | range of cells | ULPs | Errors in ULPs | finite nonnegative range of equal length, row order. |

- **Result:** number (matrix). Row [exponent, intercept], unitless.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `growth_fit` through the wasm module: fit the growth of error with size.

**Example:**

```text
=VERIFY.GROWTH_FIT({1,2,4,8},{1,2,4,8})
```

```text
1, 0
```

#### `VERIFY.WRITE_SUMMARY`

- **In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

- **Call:** `=VERIFY.WRITE_SUMMARY(w, score)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | any | none | Unitless output marker | the text is returned and not written. |
| `score` | range of cells | none | Three tolerance rows [kind, a, b], an axis row [scale, lo, hi], then case rows [index, input, expected, got]. | none |

- **Result:** string (scalar). Summary text.
- **Errors:** the writer `w` gives an error. Correct the input that the hover message names.
- **Method:** it writes each count in a fixed order.

**Example:**

```text
=VERIFY.WRITE_SUMMARY("",{0,0,0,0;0,0,0,0;0,0,0,0;0,0,2,0;0,1,1,1})
```

```text
cases=1;passed=1,0,0;failed=0;class=0;unscored=0;max_ulps=0@0;max_abs=0x0000000000000000@0;cells=2:0:1;under=0;over=0;nan=0
```

#### `VERIFY.WRITE_MARKDOWN`

- **In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

- **Call:** `=VERIFY.WRITE_MARKDOWN(w, title, score)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `w` | any | none | Unitless output marker | the text is returned and not written. |
| `title` | string | none | Report title as text. | none |
| `score` | range of cells | none | Layout as for WRITE_SUMMARY. | none |

- **Result:** string (scalar). Markdown text.
- **Errors:** the writer `w` gives an error. Correct the input that the hover message names.
- **Method:** it writes one table row for each measure.

**Example:**

```text
=VERIFY.WRITE_MARKDOWN("","Sample",{0,0,0,0;0,0,0,0;0,0,0,0;0,0,2,0;0,1,1,1})
```

```text
    ## Sample

| measure | value |
|---|---|
| cases | 1 |
| tier 1: abs 0.0 + rel 0.0 | 1 |
| tier 2: abs 0.0 + rel 0.0 | 0 |
| tier 3: abs 0.0 + rel 0.0 | 0 |
| failed | 0 |
| class mismatch | 0 |
| no verdict | 0 |
| largest ULP distance | 0 (case 0) |
| largest absolute error | 0.0 (case 0) |

| input bin | e0 | e1 | e2 | e3 | e4 | e5 | e6 | e7 |
|---|---|---|---|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

outside the input range: under 0, over 0, NaN 0

```

#### `VERIFY.L2_NORM`

- **In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

- **Call:** `=VERIFY.L2_NORM(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | range of cells | input units | Values in input units | finite range, row order. |

- **Result:** number (scalar). Norm in the input units; NUM on overflow.
- **Errors:** the list is empty, or a value is NaN or infinite (`#NUM!`, input `x`). The norm is too large for the type (`#NUM!`). Correct the input that the hover message names.
- **Method:** it divides each value by the largest one before it squares, so the squares do not overflow.

**Example:**

```text
=VERIFY.L2_NORM({3;4})
```

```text
5
```

#### `VERIFY.L1_NORM`

- **In plain words:** Compute the L1 norm.

- **Call:** `=VERIFY.L1_NORM(x)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | range of cells | input units | Values in input units | finite range, row order. |

- **Result:** number (scalar). Norm in the input units; NUM on overflow.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `l1_norm` through the wasm module: compute the L1 norm.

**Example:**

```text
=VERIFY.L1_NORM({3;-4})
```

```text
7
```

#### `VERIFY.REL_L2_ERROR`

- **In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

- **Call:** `=VERIFY.REL_L2_ERROR(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | range of cells | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | range of cells | input units | Computed values in the same units | range of equal length. |

- **Result:** number (scalar). Unitless relative error.
- **Errors:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`#NUM!`, name `expected` or `got`). A norm or the quotient is too large (`#NUM!`). Correct the input that the hover message names.
- **Method:** it subtracts value by value, then divides one l2 norm by the other.

**Example:**

```text
=VERIFY.REL_L2_ERROR({3;4},{3;4.5})
```

```text
0.1
```

#### `VERIFY.REL_MAX_ERROR`

- **In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

- **Call:** `=VERIFY.REL_MAX_ERROR(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | range of cells | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | range of cells | input units | Computed values in the same units | range of equal length. |

- **Result:** number (scalar). Unitless relative error.
- **Errors:** the same input rules fail as for `rel_l2_error` (`#NUM!`). A difference or the quotient is too large (`#NUM!`). Correct the input that the hover message names.
- **Method:** it takes the largest difference and the largest expected value, and divides.

**Example:**

```text
=VERIFY.REL_MAX_ERROR({2;4},{2;5})
```

```text
0.25
```

#### `VERIFY.REL_L1_ERROR`

- **In plain words:** Compute the relative L1 error.

- **Call:** `=VERIFY.REL_L1_ERROR(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | range of cells | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | range of cells | input units | Computed values in the same units | range of equal length. |

- **Result:** number (scalar). Unitless relative error.
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `rel_l1_error` through the wasm module: compute the relative L1 error.

**Example:**

```text
=VERIFY.REL_L1_ERROR({2;4},{2;5})
```

```text
0.166666666667
```

#### `VERIFY.MAX_ABS_ERROR`

- **In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

- **Call:** `=VERIFY.MAX_ABS_ERROR(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | range of cells | input units | Expected values in input units | nonempty finite range, row order. |
| `got` | range of cells | input units | Computed values in the same units | range of equal length. |

- **Result:** number (matrix). Row [error in input units, first zero-based index].
- **Errors:** `expected` is empty or not finite, or `got` has another length or is not finite (`#NUM!`, name `expected` or `got`). A difference is too large (`#NUM!`). Correct the input that the hover message names.
- **Method:** it goes through the lists once and keeps the largest difference.

**Example:**

```text
=VERIFY.MAX_ABS_ERROR({1;2;3},{1;2.5;3})
```

```text
0.5, 1
```

#### `VERIFY.MAX_ULP_DISTANCE`

- **In plain words:** Find the largest ULP distance.

- **Call:** `=VERIFY.MAX_ULP_DISTANCE(expected, got)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `expected` | range of cells | input units | Expected values in input units | nonempty range, row order. |
| `got` | range of cells | input units | Computed values in the same units | range of equal length. |

- **Result:** any (matrix). Row [distance in ULPs as number or digit text, first zero-based index].
- **Errors:** It gives `#NUM!` when an input is outside its limit and `#VALUE!` when a text is malformed. The hover message names the input. Correct that input.
- **Method:** It calls the core function `max_ulp_distance` through the wasm module: find the largest ULP distance.

**Example:**

```text
=VERIFY.MAX_ULP_DISTANCE({1;2;3},{1;2.5;3})
```

```text
1125899906842624, 1
```

### Errors

| Failure | Excel cell | Cause |
| --- | --- | --- |
| `invalid_input` | `#NUM!` | An input is outside its limit. |
| `no_value` | `#NUM!` | The result cannot be shown, for example an overflow. |
| `format`, `io`, `bad_call` and other wrapper errors | `#VALUE!` | A text is malformed, a file cannot be read, or the call is wrong. |

Hover over the error cell to read its message. The message has the input name when there is one, then the message of the library. For example: `expected: invalid_input: must not be 0 for a relative error; use abs_error`.
`READ_FILE` has no file system in the add-in and always gives `#VALUE!` (`io`). To fix an error, correct the input that the message names.

### Number types

- Calculations use double precision (64 bits). `PARSE_F32` and `WRITE_REPR_F32` round to single precision (32 bits) and give the result as an Excel number or text.
- A whole count or ULP distance can reach 18446744073709551615. Excel keeps only 15 digits, so write a number above 9007199254740991 as text of digits. Such large results come back as text of digits. Empty text means that there is no value.
- A truth value is `TRUE` or `FALSE`.
- Units are those of your data: the expected and the computed value must use the same unit.

### Accuracy

The library results were compared with reference results from an independent oracle. The comparison covers 24 functions, each in `f64` and `f32` where both exist, and 7439 rows of test data in all. A row of the report gives, for one function and one type, the number of rows and the largest error. For `ulp_distance`, `ulp_size` and `class` the largest error is 0. The largest value in the whole report is 4.755e+14, for `rel_l2_error` in `f64`; that function compares sums over many values, so its error depends on the data. See the [validation report](https://github.com/ricemath/ricemath-verify/blob/main/docs/validation-report.json) for every row. The binding returns the bits of the core result, so these numbers hold for this language too.

### Release notes

Newest first. Only the changes that a user of this language can see are listed.

#### Unreleased

- A first page for Excel: the install steps for the Office add-in and the list of all functions with an example for each.
- The page now explains every function in plain words, with its inputs, result, errors and an example.
- This language is in this repository and in no package registry. Build it from a checkout.

#### 0.1.1 and 0.1.0

- These releases have no package for this language.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-verify/blob/main/CHANGELOG.md).

### Help

To report a fault or to ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-verify/issues).

### Technical notes

These notes are for people who maintain the add-in. The XLL has its own text on the [XLL page](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel-xll.md).

#### Status

The Office.js add-in in `excel/` is private. Nothing is published to AppSource or npm.
The XLL chain follows this Office.js chain; this add-in is not an XLL.
The Node checks do not need Excel. Sideloading in Excel is an owner check.

#### Functions

The namespace is `VERIFY`: enter `=VERIFY.ABS_ERROR(1.5,1.75)` in a cell.
Calculations use double precision (`f64`) only. `PARSE_F32` and `WRITE_REPR_F32`
explicitly round to single precision, then return an Excel number or text through the double API.
Units below are relative to the data: expected and computed values must use the same units.
Ranges flatten in row order; matrix results spill into adjacent cells. Indices start at zero.

Whole `u64` counts and ULP distances span 0 through 18446744073709551615.
Supply digit text above 9007199254740991 (the largest exactly representable JavaScript integer).
Such large results return digit text too. Empty text represents an absent distance, tier or quantile.
For finite ranges, each element must be finite. Domain and overflow failures use the error mapping below.

The Rust column names the core function or method called through the wasm wrapper.

| Excel name | Arguments, units and ranges | Rust function |
| --- | --- | --- |
| `VERIFY.CLASS` | `x`: Value in its own units; any double, including NaN and infinities. | `class` |
| `VERIFY.CLASS_MATCH` | `expected`: Expected value in its own units; any double, including NaN and infinities.; `got`: Computed value in the same units; any double, including NaN and infinities. | `class_match` |
| `VERIFY.ABS_ERROR` | `expected`: Expected value in its own units; finite double.; `got`: Computed value in the same units; finite double. | `abs_error` |
| `VERIFY.REL_ERROR` | `expected`: Expected value in its own units; finite nonzero double.; `got`: Computed value in the same units; finite double. | `rel_error` |
| `VERIFY.ULP_DISTANCE` | `a`: Value in input units; any double.; `b`: Value in the same units; any double. | `ulp_distance` |
| `VERIFY.ULP_SIZE` | `x`: Value in input units; finite double. | `ulp_size` |
| `VERIFY.PARSE_F64` | `text`: Number text in core grammar; infinities and NaNs accepted. | `parse_f64` |
| `VERIFY.PARSE_F32` | `text`: Number text in core grammar; infinities and NaNs accepted. | `parse_f32` |
| `VERIFY.PARSE_EXPECT` | `text`: Exact token: -, NoValue, InvalidInput:name, Format:positive-line or Io. | `parse_expect` |
| `VERIFY.LIST` | `text`: Verbatim text; - means an empty list.; `separator`: Unitless delimiter; comma or semicolon. | `list` |
| `VERIFY.WRITE_REPR_F64` | `x`: Value in input units; any double, including signed zeros, infinities and NaNs. | `write_repr_f64` |
| `VERIFY.WRITE_REPR_F32` | `x`: Value in input units, rounded to single precision; all values accepted. | `write_repr_f64` (after f32 rounding) |
| `VERIFY.ULP_ERROR` | `oracle`: Reference in input units; finite double.; `got`: Computed value in the same units; finite double. | `ulp_error` |
| `VERIFY.SIGNED_ULP_ERROR` | `oracle`: Reference in input units; finite double.; `got`: Computed value in the same units; finite double. | `signed_ulp_error` |
| `VERIFY.MAX_ULP_ERROR` | `oracle`: Reference values in input units; nonempty range of finite doubles, row order.; `got`: Computed values in the same units; finite range of equal length, row order. | `max_ulp_error` |
| `VERIFY.X_BIN` | `axis`: Row [scale, lo, hi]; 0 linear, 1 log10; finite lo < hi, log lo > 0, linear span finite.; `bins`: Unitless whole bin count from 1 to 65536.; `x`: Value in axis units; any double. | `x_bin` |
| `VERIFY.ERROR_BIN` | `bins`: Unitless whole bin count from 3 to 66.; `ulps`: ULP steps from 0 to 2^64-1, digit text above 2^53; empty text means none. | `error_bin` |
| `VERIFY.MERGE_HISTOGRAMS` | `into`: Axis row [scale, lo, hi], then [x, u64 ulps, present] samples; 0 linear, 1 log10; present 0 none, 1 distance.; `from`: Same layout and axis; finite increasing bounds, log lo > 0; u64 ULPs or digit text. | `merge_histograms` |
| `VERIFY.HISTOGRAM_TOTAL` | `h`: Axis row [scale, lo, hi], then [x, u64 ulps, present] samples; 0 linear, 1 log10; finite lo < hi, log lo > 0; present 0 or 1. | `histogram_total` |
| `VERIFY.ERROR_QUANTILE` | `h`: Axis row [scale, lo, hi], then [x, u64 ulps, present] samples; 0 linear, 1 log10; finite lo < hi, log lo > 0; present 0 or 1; outside excluded.; `num`: Unitless u64 quantile numerator, at most den; digit text accepted.; `den`: Unitless u64 quantile denominator, greater than zero; digit text accepted. | `error_quantile` |
| `VERIFY.PARSE_TABLE` | `text`: Table text in core grammar; unitless lines. | `parse_table` |
| `VERIFY.READ_FILE` | `path`: File path as text; no unit. | `read_file` |
| `VERIFY.CHECK` | `tolerance`: Row [kind, a, b]; 0 abs a and rel b, finite and nonnegative; 1 ULPs a, u64 or digit text.; `expected`: Expected value in its own units; finite double.; `got`: Computed value in the same units; finite double. | `check` |
| `VERIFY.FIRST_PASSING` | `tiers`: Rows [kind, a, b] as for CHECK, in tier order.; `expected`: Expected value in its own units; finite double.; `got`: Computed value in the same units; finite double. | `first_passing` |
| `VERIFY.MIN_ABS` | `expected`: Expected value in its own units; finite double.; `got`: Computed value in the same units; finite double. | `min_abs` |
| `VERIFY.MIN_REL` | `expected`: Expected value in its own units; finite double.; `got`: Computed value in the same units; finite double. | `min_rel` |
| `VERIFY.GROWTH_FIT` | `sizes`: Sizes, unitless; finite positive doubles, row order.; `errors`: Errors in ULPs; finite nonnegative range of equal length, row order. | `growth_fit` |
| `VERIFY.WRITE_SUMMARY` | `w`: Unitless output marker; the text is returned and not written.; `score`: Three tolerance rows [kind, a, b], an axis row [scale, lo, hi], then case rows [index, input, expected, got]. | `write_summary` |
| `VERIFY.WRITE_MARKDOWN` | `w`: Unitless output marker; the text is returned and not written.; `title`: Report title as text.; `score`: Layout as for WRITE_SUMMARY. | `write_markdown` |
| `VERIFY.L2_NORM` | `x`: Values in input units; finite range, row order. | `l2_norm` |
| `VERIFY.L1_NORM` | `x`: Values in input units; finite range, row order. | `l1_norm` |
| `VERIFY.REL_L2_ERROR` | `expected`: Expected values in input units; nonempty finite range, row order.; `got`: Computed values in the same units; range of equal length. | `rel_l2_error` |
| `VERIFY.REL_MAX_ERROR` | `expected`: Expected values in input units; nonempty finite range, row order.; `got`: Computed values in the same units; range of equal length. | `rel_max_error` |
| `VERIFY.REL_L1_ERROR` | `expected`: Expected values in input units; nonempty finite range, row order.; `got`: Computed values in the same units; range of equal length. | `rel_l1_error` |
| `VERIFY.MAX_ABS_ERROR` | `expected`: Expected values in input units; nonempty finite range, row order.; `got`: Computed values in the same units; range of equal length. | `max_abs_error` |
| `VERIFY.MAX_ULP_DISTANCE` | `expected`: Expected values in input units; nonempty range, row order.; `got`: Computed values in the same units; range of equal length. | `max_ulp_distance` |

An axis is `[scale, lo, hi]`, with scale 0 linear or 1 log10, finite increasing bounds,
a finite linear span and positive log10 lower bound. `X_BIN` allows 1 through 65536 bins;
`ERROR_BIN` allows 3 through 66. Histogram operations use 4 input bins and 8 error bins.
A histogram range starts with an axis row, then sample rows `[x, ulps, present]`;
present is 0 (no distance) or 1. Histogram totals include outside inputs, while quantiles exclude them.
Merged counts spill as a column of 32 cells, input bin first, then error bin.

A tolerance row is `[0, abs, rel]` with finite nonnegative bounds, or `[1, ulps, 0]`.
`CHECK` consumes one row; `FIRST_PASSING` consumes tier rows in order.
A score range holds exactly three tolerance rows, one axis row, then
`[index, input, expected, got]` rows. Report functions return text; `w` is an ignored output marker
(use `""`). Growth fitting ignores zero errors and needs at least two distinct retained sizes.
Relative vector errors require a nonzero expected norm. Empty norm inputs produce zero;
paired error ranges must be nonempty and have equal length.

`CLASS` returns 0 NaN, 1 negative infinity, 2 negative normal, 3 negative subnormal,
4 negative zero, 5 positive zero, 6 positive subnormal, 7 positive normal, 8 positive infinity.
`CLASS_MATCH` requires matching signs for zeros and infinities and accepts NaN against NaN.
`PARSE_EXPECT` returns `[tag, name, line]`: tags 0 Value, 1 NoValue, 2 InvalidInput, 3 Format, 4 Io.
`X_BIN` returns `[kind, index]`: kinds 0 bin, 1 under, 2 over, 3 NaN.
`MAX_ULP_ERROR`, `MAX_ABS_ERROR` and `MAX_ULP_DISTANCE` return `[value, first index]`.
`PARSE_TABLE` returns `[columns, header lines, records]`; `LIST` returns a column of items.

#### Errors

| Failure | Excel cell |
| --- | --- |
| `invalid_input`, including invalid integers or ranges | `#NUM!` |
| `no_value`, including a result overflow | `#NUM!` |
| `format`, `io`, `bad_call` and other wrapper errors | `#VALUE!` |

Hover over the error cell to read its message. The message includes the input name when present,
followed by the wrapper message, for example
`expected: invalid_input: must not be 0 for a relative error; use abs_error`.
The runtime creates a `CustomFunctions.Error` with the corresponding Office error code.
It has a `#N/A` factory mapping, but no current function maps a failure to that code.
`READ_FILE` has no host filesystem in wasm and returns `#VALUE!` (Io); it does not fetch a URL.
Unexpected JavaScript errors propagate rather than becoming wrapper errors.

#### How it works

The manifest selects namespace `VERIFY` and a long-lived shared runtime page,
`excel/src/functions.html`. That page loads Office.js and the compiled `register.js` module.
On `Office.onReady`, registration fetches the wasm bytes beside the page, calls `load`,
passes the instance to `setEngine`, installs the Office error factory, and associates all 36 ids.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json` from the
`@customfunction` JSDoc in `excel/src/functions.ts`; do not edit the generated file.
The JSON supplies descriptions, parameter names, types and matrix shapes to Excel.
The TypeScript adapters convert cell ranges and integer text to the JavaScript wrapper shapes.
The wrapper in `wasm/js/verify.js` calls `ricemath-verify-wasm` in `wasm/`, which calls the Rust core.
Numerical results come from Rust. The wasm module imports nothing; the runtime page loads Office.js
from its hosted URL. See [WebAssembly module](wasm.md) for the build and ABI.

#### Build and sideload

Owner steps (not run by the gate as a sideload procedure):

1. Use Node 22 or later with TypeScript type stripping; install the host tools listed below.
   Install the Rust target once with `rustup target add wasm32-unknown-unknown`.
2. Build the wasm module from the repository root:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-verify-wasm --target wasm32-unknown-unknown
   ```

3. Build the add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   This compiles TypeScript, regenerates metadata, checks the manifest and copies the runtime
   resources. Build wasm first: otherwise the add-in build reports a skipped wasm copy.
4. Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, with a certificate
   trusted by the browser and Excel. Keep the generated directory layout intact.
5. In Excel with CustomFunctionsRuntime and SharedRuntime 1.1 support, choose
   **Insert > Add-ins > Upload My Add-in** and select `target/excel/dist/manifest.xml`.
   Allow the runtime to load, then enter the example formulas below.

The `https://localhost:3000/` URLs in the manifest are sideload placeholders, not a deployed service.
The page is `/excel/src/functions.html`, metadata is `/excel/generated/functions.json`,
and the wasm file is `/excel/src/ricemath_verify_wasm.wasm`.
The gate validates the local manifest subset and resource paths; the online
`office-addin-manifest validate target/excel/dist/manifest.xml` is a separate owner check,
not a gate step. No deployment or publication is part of these checks.

#### Lint and tests

Owner installation of the shared host tools (outside the repository):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Put `~/.local/share/ricemath-js-tools/node_modules/.bin` on `PATH` for standalone commands.
`RICEMATH_JS_TOOLS` may select a different host prefix. There is no runtime npm dependency.
Run `nice -n 10 tools/gate.sh` from the repository root. Its Excel steps are:

- Check generated `functions.json` against JSDoc (`functions-json --check`).
- Run strict `tsc --noEmit` for the adapters and tests.
- Check lint exceptions, ESLint with typescript-eslint strict rules, and Prettier for `excel/`.
- Check the local manifest (`check-manifest`).
- Run every `excel/tests/*.test.ts` with Node type stripping over the built wasm module and native
  fixture results; no Excel installation is needed.
- Build the add-in into `target/excel/dist`.

A lint exception must be `// eslint-disable-next-line <rule> -- <reason>`.
Every exception names its rule and gives its reason. Keep erasable TypeScript and Prettier formatting.
The gate runs offline and ends with `GATE GREEN` on success; it neither installs packages nor sideloads.
`docs.test.ts` checks the output below line by line, names the first differing document line,
checks that the source block equals the example file, and checks coverage of every generated id.
The other Excel tests check dispatch, errors, metadata, resources and fixture replay.
Each new documentation test runs in under one minute.

#### Example

From the repository root, after building wasm:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_verify_wasm.wasm
```

The first argument names the module. Five formulas from different core modules produce numbers
printed with 12 significant digits; two more show error cells with their hover messages.
The example uses English Excel formula separators; `{3;4}` is a two-row column constant.
Excel's number format may display fewer digits than this table.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value (12 significant digits) | Error message
=VERIFY.ABS_ERROR(1.5,1.75) | 0.250000000000
=VERIFY.ULP_SIZE(1) | 2.22044604925e-16
=VERIFY.L2_NORM({3;4}) | 5.00000000000
=VERIFY.ULP_ERROR(1,1) | 0.00000000000
=VERIFY.MIN_REL(4,5) | 0.250000000000
=VERIFY.REL_ERROR(0,1) | #NUM! | expected: invalid_input: must not be 0 for a relative error; use abs_error
=VERIFY.PARSE_TABLE("") | #VALUE! | format: missing column line
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/verify.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, evaluate: () => unknown): void {
  try {
    const value = evaluate();
    const text = typeof value === "number" ? value.toPrecision(12) : String(value);
    console.log(`${formula} | ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    console.log(`${formula} | ${String(error.code)} | ${error.message}`);
  }
}

console.log("Formula | Cell value (12 significant digits) | Error message");
cell("=VERIFY.ABS_ERROR(1.5,1.75)", (): number => f.abs_error(1.5, 1.75));
cell("=VERIFY.ULP_SIZE(1)", (): number => f.ulp_size(1));
cell("=VERIFY.L2_NORM({3;4})", (): number => f.l2_norm([[3], [4]]));
cell("=VERIFY.ULP_ERROR(1,1)", (): number => f.ulp_error(1, 1));
cell("=VERIFY.MIN_REL(4,5)", (): number => f.min_rel(4, 5));
cell("=VERIFY.REL_ERROR(0,1)", (): number => f.rel_error(0, 1));
cell('=VERIFY.PARSE_TABLE("")', (): number[][] => f.parse_table(""));
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
