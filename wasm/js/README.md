# @ricemath/verify, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

`ricemath-verify` is a small library that helps you check a number that a program gives you. A program that does maths on a computer often gives an answer that is a little wrong. The error is small, because a computer keeps only a limited number of digits. This library tells you how big the error is, and if the error is small enough for your purpose. Test writers use it to check maths code.
This package runs the library as a WebAssembly module. It has type declarations for TypeScript.

## Install

```sh
npm install @ricemath/verify
```

- Version: 0.1.1 (released on npm on 2026-12-11).
- Node 22 or later. The package is an ES module only.
- Browsers: the module has no import, so a browser needs only WebAssembly support.
- Import line: `import { load, VerifyError } from '@ricemath/verify';`

In a browser, `load()` with no argument fetches the file `verify.wasm` from the folder of `verify.js`. When a bundler moves the file, pass the bytes or a compiled `WebAssembly.Module`:

```js
import { load } from '@ricemath/verify';

const bytes = await (await fetch('/assets/verify.wasm')).arrayBuffer();
const m = await load(bytes); // or: await load(await WebAssembly.compileStreaming(fetch('/assets/verify.wasm')))
```

## Quick start

A program that gets a result (Node):

```js
import { load } from '@ricemath/verify';

const m = await load();
console.log(m.f64.absError(1.5, 1.75));
console.log(m.f64.l2Norm([3, 4]));
```

Output:

```text
0.25
5
```

A program that shows an error:

```js
import { load, VerifyError } from '@ricemath/verify';

const m = await load();
try {
  m.f64.parseF64('2.5x');
} catch (error) {
  if (!(error instanceof VerifyError)) throw error;
  console.log(error.code, error.input, error.reason);
}
```

Output:

```text
invalid_input text invalid f64 text
```

## Functions

`load()` returns `version`, `exports`, `functionNames`, `f64` and `f32`. The objects `f64` and `f32` have the same members. Use `f64` for 64-bit floats and `f32` for 32-bit floats. In each example below, `m` is the result of `await load()`. A test runs each example block, and the output block is its real output.

| Function | What it does |
| --- | --- |
| [`ulpDistance`](#ulpdistance) | Tells you how many steps lie between two floats. |
| [`ulpSize`](#ulpsize) | Tells you the size of one step at a number. |
| [`ulpError`](#ulperror) | Tells you the error of a result in steps, with a fraction. |
| [`class`](#class) | Tells you what kind of number a float is. |
| [`classMatch`](#classmatch) | Tells you if the got value is the right kind of number. |
| [`absError`](#abserror) | Tells you how far the got value is from the expected value. |
| [`relError`](#relerror) | Tells you the error as a share of the expected value. |
| [`check`](#check) | Tells you if a result is close enough to the expected value. |
| [`firstPassing`](#firstpassing) | Tells you the first tolerance in a list that accepts a result. |
| [`l2Norm`](#l2norm) | Tells you the length of a list of numbers. |
| [`relL2Error`](#rell2error) | Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. |
| [`relMaxError`](#relmaxerror) | Tells you the worst single error in a list, as a share of the largest right answer. |
| [`maxAbsError`](#maxabserror) | Tells you the largest plain error in a list and where it is. |
| [`xBin`](#xbin) | Tells you in which group an input value falls. |
| [`errorBin`](#errorbin) | Tells you in which group an error size falls. |
| [`writeSummary`](#writesummary) | Writes the score as one short line of text. |
| [`writeMarkdown`](#writemarkdown) | Writes the score as a table for a person to read. |
| [`parseTable`](#parsetable) | Reads a table of test data from text. |
| [`readFile`](#readfile) | Reads a file into text. |
| [`parseF64`](#parsef64) | Reads a decimal number from text and gives a 64-bit float. |
| [`parseF32`](#parsef32) | Reads a decimal number from text and gives a 32-bit float. |
| [`parseExpect`](#parseexpect) | Reads the word that tells which error a test case must give. |
| [`list`](#list) | Splits a text that holds a list into its items. |
| [`writeReprF64`](#writereprf64) | Writes a float as the shortest text that gives the same float back. |

### `ulpDistance`

- **In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

- **Call:**

```js
m.f64.ulpDistance(a, b)
```

- **Single precision:** `m.f32.ulpDistance(a, b)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | `number` | float | A float. Any value. |
| `b` | `number` | float | A float. Any value. |

- **Result:** `bigint` or `null`. Unit: ULP (the number of floats between `a` and `b`). `null` means no distance.

- **Errors:** a failed call throws `VerifyError`. It fails when: it never fails. It gives no result in the cases above.

- **Example:**

```js
console.log(m.f64.ulpDistance(1, 1 + Number.EPSILON));
console.log(m.f64.ulpDistance(1, NaN));
```

Output:

```text
1n
null
```

- **Method:** It puts the floats in one order by their bit patterns, and it subtracts the two positions.

### `ulpSize`

- **In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

- **Call:**

```js
m.f64.ulpSize(x)
```

- **Single precision:** `m.f32.ulpSize(x)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `x` | `number` | float | A finite float. The sign does not change the result. |

- **Result:** `number`. Unit: the unit of `x`. The distance from `|x|` to the next larger float.

- **Errors:** a failed call throws `VerifyError`. It fails when: `x` is NaN or infinite (`code` is `invalid_input`, `input` is `x`).

- **Example:**

```js
console.log(m.f64.ulpSize(1));
```

Output:

```text
2.220446049250313e-16
```

- **Method:** It reads the exponent of `x` from its bit pattern and builds the power of two that is the step.

### `ulpError`

- **In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

- **Call:**

```js
m.f64.ulpError(oracle, got)
```

- **Single precision:** `m.f32.ulpError(oracle, got)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `oracle` | `number` | float (always double precision) | The exact answer. Finite, and not larger than the largest value of the type of `got`. |
| `got` | `number` | float | The result to check. Finite. |

- **Result:** `number`. Unit: ULP, with a fraction (of one step at `|oracle|`).

- **Errors:** a failed call throws `VerifyError`. It fails when: `oracle` is NaN, infinite or too large for the type (`code` is `invalid_input`, `input` is `oracle`). `got` is NaN or infinite (`code` is `invalid_input`, `input` is `got`). The result is too large for `f64` (`code` is `no_value`).

- **Example:**

```js
console.log(m.f64.ulpError(1, 1.0000000000000004));
```

Output:

```text
2
```

- **Method:** It divides the difference by the exact power of two that is the step at the oracle.

### `class`

- **In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

- **Call:**

```js
m.f64.class(x)
```

- **Single precision:** `m.f32.class(x)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `x` | `number` | float | Any value. |

- **Result:** `number`: the class tag from 0 to 8, in this order: `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`. No unit.

- **Errors:** a failed call throws `VerifyError`. It fails when: it never fails.

- **Example:**

```js
console.log(m.f64.class(1.5));
console.log(m.f64.class(-0));
```

Output:

```text
7
4
```

- **Method:** It reads the sign, exponent and fraction bits of `x`.

### `classMatch`

- **In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

- **Call:**

```js
m.f64.classMatch(expected, got)
```

- **Single precision:** `m.f32.classMatch(expected, got)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected` | `number` | float | Any value. |
| `got` | `number` | float | Any value. |

- **Result:** `boolean`. No unit.

- **Errors:** a failed call throws `VerifyError`. It fails when: it never fails.

- **Example:**

```js
console.log(m.f64.classMatch(0, -0));
console.log(m.f64.classMatch(NaN, NaN));
```

Output:

```text
false
true
```

- **Method:** It compares the classes of the two values.

### `absError`

- **In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

- **Call:**

```js
m.f64.absError(expected, got)
```

- **Single precision:** `m.f32.absError(expected, got)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected` | `number` | float | The right value. Finite. |
| `got` | `number` | float | The value to check. Finite. |

- **Result:** `number`. Unit: the unit of the inputs. `|got - expected|`.

- **Errors:** a failed call throws `VerifyError`. It fails when: `expected` or `got` is NaN or infinite (`code` is `invalid_input`, `input` is `expected` or `got`). The error is larger than the largest finite float (`code` is `no_value`).

- **Example:**

```js
console.log(m.f64.absError(1.5, 1.75));
```

Output:

```text
0.25
```

- **Method:** One subtraction, then the absolute value.

### `relError`

- **In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

- **Call:**

```js
m.f64.relError(expected, got)
```

- **Single precision:** `m.f32.relError(expected, got)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected` | `number` | float | The right value. Finite, not 0. |
| `got` | `number` | float | The value to check. Finite. |

- **Result:** `number`. No unit (a ratio). `|got - expected| / |expected|`.

- **Errors:** a failed call throws `VerifyError`. It fails when: a value is NaN or infinite (`code` is `invalid_input`, `input` is `expected` or `got`). `expected` is 0 (`code` is `invalid_input`, `input` is `expected`). The result is too large (`code` is `no_value`).

- **Example:**

```js
console.log(m.f64.relError(2, 2.5));
```

Output:

```text
0.25
```

- **Method:** One subtraction and one division. It halves the values first when the difference would overflow.

### `check`

- **In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

- **Call:**

```js
m.f64.check(tolerance, expected, got)
```

- **Single precision:** `m.f32.check(tolerance, expected, got)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `tolerance` | `{ abs, rel }` or `{ ulps }` | none | `{ abs, rel }`: both finite and 0 or more. `{ ulps }`: a whole number from 0 to 2^64 - 1 (`number` or `bigint`). In C, `kind` is 0 for abs and rel, 1 for ULPs; the other fields are ignored. Not null. |
| `expected` | `number` | float | The right value. NaN and infinity are allowed. |
| `got` | `number` | float | The value to check. NaN and infinity are allowed. |

- **Result:** `boolean`. `true` when the case passes. No unit.

- **Errors:** a failed call throws `VerifyError`. It fails when: the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`code` is `invalid_input`, `input` is `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`code` is `invalid_input`, `input` is `expected`).

- **Example:**

```js
console.log(m.f64.check({ abs: 0.1, rel: 0 }, 1, 1.05));
console.log(m.f64.check({ ulps: 1n }, 1, 1.05));
```

Output:

```text
true
false
```

- **Method:** It compares the ULP distance with `n`, or the error with `abs + rel * |expected|`.

### `firstPassing`

- **In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

- **Call:**

```js
m.f64.firstPassing(expected, got, tiers)
```

- **Single precision:** `m.f32.firstPassing(expected, got, tiers)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected` | `number` | float | The right value. |
| `got` | `number` | float | The value to check. |
| `tiers` | `array of tolerance` | none | A list that is not empty, from strict to loose. In C, `len` is the number of tiers; the library reads the array and does not keep it. |

- **Result:** `number` or `null`: the position of the first tier that passes (the first tier is 0). `null` when no tier passes.

- **Errors:** a failed call throws `VerifyError`. It fails when: the list is empty (`code` is `invalid_input`, `input` is `tiers`). A tier fails in `check`. The first such error is returned at once.

- **Example:**

```js
console.log(m.f64.firstPassing(1, 1.05, [{ ulps: 1n }, { abs: 0.01, rel: 0 }, { abs: 0.1, rel: 0 }]));
console.log(m.f64.firstPassing(1, 2, [{ ulps: 1n }]));
```

Output:

```text
2
null
```

- **Method:** It calls `check` for each tier in order and stops at the first pass.

### `l2Norm`

- **In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

- **Call:**

```js
m.f64.l2Norm(x)
```

- **Single precision:** `m.f32.l2Norm(x)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `x` | `array of number` | float | A list that is not empty. Each value is finite. In C, `len` is the number of values. |

- **Result:** `number`. Unit: the unit of the values. The square root of the sum of the squares.

- **Errors:** a failed call throws `VerifyError`. It fails when: the list is empty, or a value is NaN or infinite (`code` is `invalid_input`, `input` is `x`). The norm is too large for the type (`code` is `no_value`).

- **Example:**

```js
console.log(m.f64.l2Norm([3, 4]));
```

Output:

```text
5
```

- **Method:** It divides each value by the largest one before it squares, so the squares do not overflow.

### `relL2Error`

- **In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

- **Call:**

```js
m.f64.relL2Error(expected, got)
```

- **Single precision:** `m.f32.relL2Error(expected, got)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected` | `array of number` | float | The right values. Finite, not empty, not all 0. |
| `got` | `array of number` | float | The values to check. Finite, with the same length as `expected`. |

- **Result:** `number`. No unit (a ratio): the l2 norm of `got - expected` divided by the l2 norm of `expected`.

- **Errors:** a failed call throws `VerifyError`. It fails when: `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`code` is `invalid_input`, `input` is `expected` or `got`). A norm or the quotient is too large (`code` is `no_value`).

- **Example:**

```js
console.log(m.f64.relL2Error([3, 4], [3, 4.5]));
```

Output:

```text
0.1
```

- **Method:** It subtracts value by value, then divides one l2 norm by the other.

### `relMaxError`

- **In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

- **Call:**

```js
m.f64.relMaxError(expected, got)
```

- **Single precision:** `m.f32.relMaxError(expected, got)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected` | `array of number` | float | The right values. Finite, not empty, not all 0. |
| `got` | `array of number` | float | The values to check. Finite, with the same length as `expected`. |

- **Result:** `number`. No unit (a ratio): the largest `|got_i - expected_i|` divided by the largest `|expected_i|`.

- **Errors:** a failed call throws `VerifyError`. It fails when: the same input rules fail as for `rel_l2_error` (`code` is `invalid_input`). A difference or the quotient is too large (`code` is `no_value`).

- **Example:**

```js
console.log(m.f64.relMaxError([3, 4], [3, 4.5]));
```

Output:

```text
0.125
```

- **Method:** It takes the largest difference and the largest expected value, and divides.

### `maxAbsError`

- **In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

- **Call:**

```js
m.f64.maxAbsError(expected, got)
```

- **Single precision:** `m.f32.maxAbsError(expected, got)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected` | `array of number` | float | The right values. Finite, not empty. They may all be 0. |
| `got` | `array of number` | float | The values to check. Finite, with the same length as `expected`. |

- **Result:** `{ value, index }`: `value` (`number`) is the largest `|got_i - expected_i|`, in the unit of the inputs. `index` (`number`) is the first position (from 0) where it occurs.

- **Errors:** a failed call throws `VerifyError`. It fails when: `expected` is empty or not finite, or `got` has another length or is not finite (`code` is `invalid_input`, `input` is `expected` or `got`). A difference is too large (`code` is `no_value`).

- **Example:**

```js
console.log(m.f64.maxAbsError([1, 2, 3], [1, 2.5, 3]));
```

Output:

```text
{ value: 0.5, index: 1 }
```

- **Method:** It goes through the lists once and keeps the largest difference.

### `xBin`

- **In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

- **Call:**

```js
m.f64.xBin(axis, bins, x)
```

- **Single precision:** `m.f32.xBin(axis, bins, x)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `axis` | `{ scale, lo, hi }` | float | `scale` is `'linear'` or `'log10'`. `lo` and `hi` are finite and `hi` is larger than `lo`. For `log10`, `lo` is larger than 0. In C, `kind` is 0 (linear) or 1 (log10). Not null. |
| `bins` | `number` | count | The number of groups, from 1 to 65536. |
| `x` | `number` | float | The input value. Any `double`. |

- **Result:** `{ kind, index }`: `kind` is `'bin'`, `'under'`, `'over'` or `'nan'`. `index` is the bin number for `'bin'`, else 0.

- **Errors:** a failed call throws `VerifyError`. It fails when: `lo`, `hi` or `bins` is outside its range (`code` is `invalid_input`, `input` is `lo`, `hi` or `bins`).

- **Example:**

```js
console.log(m.f64.xBin({ scale: 'linear', lo: 0, hi: 10 }, 5, 7.5));
```

Output:

```text
{ kind: 'bin', index: 3 }
```

- **Method:** It scales `x` to a position from 0 to 1 on the axis and multiplies by `bins`.

### `errorBin`

- **In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

- **Call:**

```js
m.f64.errorBin(bins, ulps)
```

- **Single precision:** `m.f32.errorBin(bins, ulps)` takes the same arguments and has the same limits.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `bins` | `number` | count | The number of groups, from 3 to 66. |
| `ulps` | `bigint`, `number` or `null` | ULP | The ULP distance. `null` means no distance. In C, `present` is 0 for no distance; any other value uses `ulps`. |

- **Result:** `number`: the group number from 0 to `bins - 1`.

- **Errors:** a failed call throws `VerifyError`. It fails when: `bins` is below 3 or above 66 (`code` is `invalid_input`, `input` is `bins`).

- **Example:**

```js
console.log(m.f64.errorBin(8, 3n));
console.log(m.f64.errorBin(8, null));
```

Output:

```text
2
7
```

- **Method:** The group is the number of bits of the distance, with an upper limit.

### `writeSummary`

- **In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

- **Call:**

```js
m.f64.writeSummary(score)
```

- **Single precision:** `m.f32.writeSummary(score)` takes the same arguments and has the same limits.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `score` | `{ tiers, axis, cases }` | none | `tiers`: exactly three tolerances. `axis`: as for `xBin`. `cases`: a list of `{ index, input, expected, got }` (all numbers). In C, `cases` must not be null, also when `len` is 0. Not null. |

- **Result:** `string`: one line with the counts, the worst errors and the histogram.

- **Errors:** a failed call throws `VerifyError`. It fails when: never: the wrapper writes the text into a string.

- **Example:**

```js
const score = {
  tiers: [{ ulps: 1n }, { abs: 1e-12, rel: 0 }, { abs: 1e-6, rel: 0 }],
  axis: { scale: 'linear', lo: 0, hi: 10 },
  cases: [
    { index: 0, input: 1, expected: 1, got: 1 },
    { index: 1, input: 5, expected: 2, got: 2.0000000000000004 },
  ],
};
console.log(m.f64.writeSummary(score));
```

Output:

```text
cases=2;passed=2,0,0;failed=0;class=0;unscored=0;max_ulps=1@1;max_abs=0x3cc0000000000000@1;cells=0:0:1,2:1:1;under=0;over=0;nan=0
```

- **Method:** It writes each count in a fixed order.

### `writeMarkdown`

- **In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

- **Call:**

```js
m.f64.writeMarkdown(title, score)
```

- **Single precision:** `m.f32.writeMarkdown(title, score)` takes the same arguments and has the same limits.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `title` | `string` | UTF-8 text | The name of the table. |
| `score` | `{ tiers, axis, cases }` | none | `tiers`: exactly three tolerances. `axis`: as for `xBin`. `cases`: a list of `{ index, input, expected, got }` (all numbers). In C, `cases` must not be null, also when `len` is 0. Not null. |

- **Result:** `string`: a Markdown table with the cases, the passes of each tier, the fails, the worst errors and the histogram.

- **Errors:** a failed call throws `VerifyError`. It fails when: never: the wrapper writes the text into a string.

- **Example:**

```js
const score = {
  tiers: [{ ulps: 1n }, { abs: 1e-12, rel: 0 }, { abs: 1e-6, rel: 0 }],
  axis: { scale: 'linear', lo: 0, hi: 10 },
  cases: [
    { index: 0, input: 1, expected: 1, got: 1 },
    { index: 1, input: 5, expected: 2, got: 2.0000000000000004 },
  ],
};
console.log(m.f64.writeMarkdown('Demo', score));
```

Output:

```text
## Demo

| measure | value |
|---|---|
| cases | 2 |
| tier 1: 1 ULP | 2 |
| tier 2: abs 1e-12 + rel 0.0 | 0 |
| tier 3: abs 1e-06 + rel 0.0 | 0 |
| failed | 0 |
| class mismatch | 0 |
| no verdict | 0 |
| largest ULP distance | 1 (case 1) |
| largest absolute error | 4.440892098500626e-16 (case 1) |

| input bin | e0 | e1 | e2 | e3 | e4 | e5 | e6 | e7 |
|---|---|---|---|---|---|---|---|---|
| 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 2 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

outside the input range: under 0, over 0, NaN 0
```

- **Method:** It writes one table row for each measure.

### `parseTable`

- **In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

- **Call:**

```js
m.f64.parseTable(text)
```

- **Single precision:** `m.f32.parseTable(text)` takes the same arguments and has the same limits.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `text` | `string` | UTF-8 text | The text of the table: optional `#` header lines, one line of column names, then records. Tab-separated. In C, `len` is the number of bytes. |

- **Result:** `{ columns, headerLines, records }`: three whole numbers (counts).

- **Errors:** a failed call throws `VerifyError`. It fails when: a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`code` is `format`; `reason` names the line).

- **Example:**

```js
console.log(m.f64.parseTable('a\tb\n1\t2\n3\t4\n'));
```

Output:

```text
{ columns: 2, headerLines: 0, records: 2 }
```

- **Method:** It reads the text line by line and checks each line.

### `readFile`

- **In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

- **Call:**

```js
m.f64.readFile(path)
```

- **Single precision:** `m.f32.readFile(path)` takes the same arguments and has the same limits.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `path` | `string` | UTF-8 text | The path of a UTF-8 text file. A relative path starts at the current folder of the process. In C, `len` is the number of bytes. |

- **Result:** `string`: the text of the file. The WebAssembly module has no import and no file access: in the tests of this package every call throws `io`. Read the file in Node with `node:fs` and use `parseTable` on the text.

- **Errors:** a failed call throws `VerifyError`. It fails when: the file cannot be read or is not UTF-8 text (`code` is `io`).

- **Example:**

```js
for (const path of ['package.json', '/etc/hostname']) {
  try {
    console.log(m.f64.readFile(path));
  } catch (error) {
    console.log(path, error.code);
  }
}
```

Output:

```text
package.json io
/etc/hostname io
```

- **Method:** It calls the file reader of the Rust standard library.

### `parseF64`

- **In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

- **Call:**

```js
m.f64.parseF64(text)
```

- **Single precision:** `m.f32.parseF64(text)` takes the same arguments and has the same limits.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `text` | `string` | UTF-8 text | A number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. In C, `len` is the number of bytes. |

- **Result:** `number`: the nearest `f64` to the number. A number that is too large gives infinity.

- **Errors:** a failed call throws `VerifyError`. It fails when: the text is not a number (`code` is `invalid_input`, `input` is `text`).

- **Example:**

```js
console.log(m.f64.parseF64('2.5'));
```

Output:

```text
2.5
```

- **Method:** It uses the number reader of the Rust standard library.

### `parseF32`

- **In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

- **Call:**

```js
m.f64.parseF32(text)
```

- **Single precision:** `m.f32.parseF32(text)` takes the same arguments and has the same limits.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `text` | `string` | UTF-8 text | A number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. In C, `len` is the number of bytes. |

- **Result:** `number`: the nearest `f32` to the number. A number that is too large gives infinity.

- **Errors:** a failed call throws `VerifyError`. It fails when: the text is not a number (`code` is `invalid_input`, `input` is `text`).

- **Example:**

```js
console.log(m.f64.parseF32('0.1'));
```

Output:

```text
0.10000000149011612
```

- **Method:** It uses the number reader of the Rust standard library.

### `parseExpect`

- **In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

- **Call:**

```js
m.f64.parseExpect(text)
```

- **Single precision:** `m.f32.parseExpect(text)` takes the same arguments and has the same limits.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `text` | `string` | UTF-8 text | One of `-` (no error), `NoValue`, `Io`, `InvalidInput:<name>` or `Format:<line>`. |

- **Result:** `{ tag }` with `tag` one of `'Value'`, `'NoValue'`, `'Io'`, plus `name` (string) for `'InvalidInput'` or `line` (number) for `'Format'`.

- **Errors:** a failed call throws `VerifyError`. It fails when: the text is none of these forms (`code` is `invalid_input`, `input` is `text`).

- **Example:**

```js
console.log(m.f64.parseExpect('InvalidInput:x'));
console.log(m.f64.parseExpect('-'));
```

Output:

```text
{ tag: 'InvalidInput', name: 'x' }
{ tag: 'Value' }
```

- **Method:** It compares the text with each form.

### `list`

- **In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

- **Call:**

```js
m.f64.list(separator, text)
```

- **Single precision:** `m.f32.list(separator, text)` takes the same arguments and has the same limits.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `separator` | `string` | Unicode scalar | `','` or `';'`. In C, the code of the character. |
| `text` | `string` | UTF-8 text | The items with the separator between them. `-` is the empty list. |

- **Result:** `string[]`: the items.

- **Errors:** a failed call throws `VerifyError`. It fails when: `separator` is not `,` or `;` (`code` is `invalid_input`, `input` is `separator`). An item is empty (`code` is `invalid_input`, `input` is `text`).

- **Example:**

```js
console.log(m.f64.list(',', 'a,b,c'));
```

Output:

```text
[ 'a', 'b', 'c' ]
```

- **Method:** It splits the text at the separator.

### `writeReprF64`

- **In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

- **Call:**

```js
m.f64.writeReprF64(x)
```

- **Single precision:** `m.f32.writeReprF64(x)` rounds each float argument to `f32` in the module. Limits and errors are the same.

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `x` | `number` | float | Any value. In C, `w` is the writer function that receives the bytes and `ctx` is passed to it. A writer returns 0 for success. |

- **Result:** `string`: the text of `x` in the form of Python `repr`.

- **Errors:** a failed call throws `VerifyError`. It fails when: never: the wrapper writes the text into a string.

- **Example:**

```js
console.log(m.f64.writeReprF64(0.1));
console.log(m.f64.writeReprF64(1e-5));
```

Output:

```text
0.1
1e-05
```

- **Method:** It takes the shortest digits that give `x` back and sets the decimal point.

### Other members

These members have no plain-words text yet. Their types are in `verify.d.ts`.

| Member | One line |
| --- | --- |
| `call(name, args)` | Calls a function by name with argument slots. |
| `minAbs`, `minRel` | Smallest absolute and relative error of a result. |
| `signedUlpError`, `maxUlpError`, `maxUlpDistance` | ULP error against an oracle value, and the largest ULP error or distance of an array. |
| `relL1Error`, `l1Norm` | Relative l1 error and the l1 norm of an array. |
| `growthFit` | Fit of the error growth against the size. |
| `writeReprF32` | Writes an `f32` as text. |
| `mergeHistograms`, `histogramTotal`, `errorQuantile` | Error histograms. |

## Errors

A failed call throws `VerifyError` (it extends `Error`). It has these fields:

- `status`: the full status number.
- `code`: the name of the status kind, such as `invalid_input` or `bad_call`.
- `input`: the name of the argument at fault, when there is one.
- `reason`: a short text that explains the fault.

`STATUS` holds the kinds: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `FORMAT` 3, `IO` 4, `NULL_POINTER` 5, `PANIC` 6, `UNKNOWN_ERROR` 7 and `BAD_CALL` 100.
An argument list of more than 16,777,216 slots gives `BAD_CALL`.
A panic in the module is a `WebAssembly.RuntimeError`, not a `VerifyError`.
To correct an error, read `code` and `input`, then change that argument as the section of the function says.

## Number types

Plain members take JavaScript numbers. A distance or another unsigned 64-bit count
is a `bigint`. Use one instance for each thread.

The `F32` ending rounds each real input with `Math.fround`, uses the single
precision core, and rounds real results to single precision. Integer fields and
text keep their types. The existing `f32` object keeps its original behavior.

The `Ratio` ending accepts a `bigint` or `{ num, den }` for each real input,
including mixed calls. Numerators and integer inputs must fit a signed 64-bit
integer. Denominators may be signed 64-bit or unsigned 64-bit integers. A zero denominator
is an error. An integer must fit a JavaScript number exactly; for example,
`2n ** 53n + 1n` throws `VerifyError`. A ratio is rounded once before the core
call. These forms have rounded results in the shared list, so real results are
numbers. Flags and distances keep the plain result types. The `I64` ending
accepts only `bigint` inputs and applies the same integer checks.

```js
console.log(m.f64.absError(1, 1.5));
console.log(m.f64.absErrorF32(1, 1.5));
console.log(m.f64.absErrorI64(1n, 2n));
console.log(m.f64.absErrorRatio(1n, { num: 3n, den: 2n }));
```

Output:

```text
0.5
0.5
1
0.5
```

Only the forms marked present in the shared list have suffix members. Lists and
structures keep the forms carried by the existing slot ABI. These forms cannot
carry integer or ratio records without another library buffer:

<!-- number-form reasons -->
- `maxUlpErrorRatio`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `maxUlpErrorI64`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `xBinRatio`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `xBinI64`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `growthFitRatio`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `growthFitI64`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `checkRatio`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `checkI64`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `firstPassingRatio`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `firstPassingI64`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `l2NormRatio`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `l2NormI64`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `relL2ErrorRatio`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `relL2ErrorI64`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `relMaxErrorRatio`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `relMaxErrorI64`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `maxAbsErrorRatio`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `maxAbsErrorI64`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `l1NormRatio`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `l1NormI64`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `relL1ErrorRatio`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `relL1ErrorI64`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `maxUlpDistanceRatio`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
- `maxUlpDistanceI64`: the slot ABI carries floating lists and structures, not integer or ratio records; converting them needs a separate buffer.
<!-- end number-form reasons -->

## Accuracy

The table lists the reference rows that were run for each function. Each row has an input and a value that was computed in exact arithmetic. The largest error is the largest difference between the result of the function and that value, in the unit of the function; "exact (0)" means that every result was equal. The numbers come from `docs/validation-report.json` in the repository. A function with no float type has one count, in the f64 column.

| Function | f64 rows | f64 largest error | f32 rows | f32 largest error |
| --- | --- | --- | --- | --- |
| `ulp_distance` | 864 | exact (0) | 864 | exact (0) |
| `ulp_size` | 68 | exact (0) | 68 | exact (0) |
| `ulp_error` | 51 | exact (0) | 51 | exact (0) |
| `class` | 68 | exact (0) | 68 | exact (0) |
| `class_match` | 794 | exact (0) | 794 | exact (0) |
| `abs_error` | 173 | exact (0) | 173 | exact (0) |
| `rel_error` | 133 | 0.5 | 133 | 0.5 |
| `check` | 653 | exact (0) | 653 | exact (0) |
| `first_passing` | 120 | exact (0) | 120 | exact (0) |
| `l2_norm` | 26 | 0.8657 | 26 | 0.8153 |
| `rel_l2_error` | 47 | 475500000000000.0 | 47 | 528500.0 |
| `rel_max_error` | 47 | exact (0) | 47 | 0.4072 |
| `max_abs_error` | 47 | exact (0) | 47 | exact (0) |
| `x_bin` | - | - | - | - |
| `error_bin` | - | - | - | - |
| `write_summary` | 8 | exact (0) | 8 | exact (0) |
| `write_markdown` | 8 | exact (0) | 8 | exact (0) |
| `parse_table` | - | - | - | - |
| `read_file` | - | - | - | - |
| `parse_f64` | 82 | exact (0) | - | - |
| `parse_f32` | - | - | 82 | exact (0) |
| `parse_expect` | - | - | - | - |
| `list` | - | - | - | - |
| `write_repr_f64` | - | - | - | - |

The module gives the same bits as the native Rust build: a gate test runs the reference rows through the module and compares the bits of each result. The sign and payload bits of a NaN can differ between platforms; that is not part of this claim.

## Release notes

The newest release is first. Only what a user of this package can see is listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-verify/blob/main/CHANGELOG.md).

### 0.1.2 (2026-12-14)

- This page has a section for each function, with the call, inputs, result, errors, an example and the method.

### 0.1.1 (2026-12-11)

- First release of `@ricemath/verify` on npm. It runs the library as a WebAssembly module and has type declarations.
- The version number is 0.1.1.

### 0.1.0 (2026-12-08)

- Rust only. The JavaScript package did not exist.

## Help

Questions and faults: https://github.com/ricemath/ricemath-verify/issues

## Technical notes

- The wrapper computes nothing. Every number comes from the packaged `.wasm` file.
- The functions, the argument rules and the status codes are in https://github.com/ricemath/ricemath-verify/blob/main/docs/wasm.md
- The file `verify.d.ts` holds the types of all members. `STATUS` and `WASM_FILE` are also exported.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
