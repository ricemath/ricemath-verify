# pyrmathverify

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md)

`pyrmathverify` is the Python package of `ricemath-verify`. It is a small library that helps you check a number that a program gives you. A program that does maths on a computer often gives an answer that is a little wrong. The error is small, because a computer keeps only a limited number of digits. This library tells you how big the error is, and if the error is small enough for your purpose. Test writers use it to check maths code, for example a library that computes square roots or Fourier transforms. Here is an example. You write a function that must give 2.0, and it gives 2.0000000000000004. The library tells you that the two numbers are 1 step apart, and that the answer passes a limit of 4 steps.

You need no knowledge of Rust. You call plain Python functions with Python `float` values.

Some words that this page uses:

- **Float:** a number that a computer stores with a fixed number of digits. The package uses the two common sizes: 32 bits (`f32`) and 64 bits (`f64`). A Python `float` is a 64-bit float.
- **Expected value:** the answer that you know is right.
- **Got value:** the answer that your code gave.
- **ULP:** "unit in the last place". It is the distance from one float to the next float.
- **ULP distance:** the number of floats between two values. A distance of 0 means that the two values are equal.
- **Tolerance:** the error that you accept.
- **Tier:** one tolerance in a list. A list of tiers goes from strict to loose.

## Install

```sh
pip install pyrmathverify
```

- The package needs Python 3.11 or later.
- One wheel works with CPython 3.11 and later (an abi3 wheel).
- The wheels are for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (x64).
- A wheel has no other package that it needs.
- Import the package like this:

```python
import pyrmathverify as verify
```

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 and later) | wheels (abi3) | on PyPI |
| Other systems that have Rust (for example FreeBSD, riscv64 or ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t | wheels for 3.14t | built by the release workflow on request, not on PyPI |

Read the [install guide](https://github.com/ricemath/ricemath-verify/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-verify/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-verify/blob/main/docs/python-notes.md).

## Number types

Keep the same function name when you change number types. Python `float` arguments
use the original 64-bit calculation. Integers and `fractions.Fraction` arguments
use the checked ratio form where the C ABI supports it. Current ratio results are
rounded floats (or the original boolean or index); the inventory has no exact
result form. An integer must fit a float without loss. `bool` is refused.
A float beside an integer or fraction selects the plain form, with the integer
checked first. Ratio numerators and denominators must fit signed 64-bit integers.
A zero denominator is an error when constructing a `Fraction`.

```python
from fractions import Fraction
import pyrmathverify as verify

print(verify.abs_error(1.0, 1.5))  # 0.5
print(verify.abs_error(1, 2))  # 1.0
print(verify.abs_error(Fraction(1, 2), Fraction(3, 4)))  # 0.25
print(verify.abs_error_ratio(Fraction(1, 2), Fraction(3, 4)))  # 0.25
print(verify.abs_error_i64(1, 2))  # 1.0
```

If all real arguments are `numpy.float32`, the same name selects the 32-bit form.
The package does not import numpy. Explicit `_f32` names still work with Python
floats; finite values outside the 32-bit range raise an error.

```python
import numpy as np

print(verify.abs_error(np.float32(1), np.float32(1.5)))  # 0.5
print(verify.abs_error_f32(1.0, 1.5))  # 0.5
```

The forms marked `-` in `docs/number-forms.tsv` are absent. Text parsers keep
text arguments; `parse_f32` is the 32-bit parser. The representation writers keep
their existing explicit names. No ratio or integer form is available for
`max_ulp_error`, `x_bin`, `growth_fit`, `check`, `first_passing`, `l2_norm`,
`rel_l2_error`, `rel_max_error`, `max_abs_error`, `l1_norm`, `rel_l1_error`, or
`max_ulp_distance`: their C bindings take arrays or structures and have no ratio
ABI for those inputs. Caller-owned arrays and records retain their existing
plain and 32-bit forms. `write_summary` and `write_markdown` accept records and
return text, so they also keep only their existing forms.

## Quick start

This program gets a result:

```python
import pyrmathverify as verify

expected = 2.0
got = 2.0000000000000004
print(verify.abs_error(expected, got))
print(verify.ulp_distance(expected, got))
print(verify.check(verify.Tolerance(1, ulps=4), expected, got))
```

Output:

```text
4.440892098500626e-16
1
True
```

This program shows an error. The call is wrong, because a relative error needs an expected value that is not 0:

```python
import pyrmathverify as verify

try:
    verify.rel_error(0.0, 1.0)
except verify.InvalidInputError as error:
    print("bad input:", error.name)
    print("reason:", error.reason)
```

Output:

```text
bad input: expected
reason: must not be 0 for a relative error; use abs_error
```

## Functions

Most functions have a 64-bit form and a 32-bit form. The 32-bit form has the same name with `_f32` at the end. It rounds the inputs to 32-bit floats first. It still takes and gives Python `float` values. The Python name of `class` is `class_`, because `class` is a Python keyword.

| Function | What it does |
| --- | --- |
| [`ulp_distance`](#ulp_distance) | Tells you how many steps lie between two floats. |
| [`ulp_size`](#ulp_size) | Tells you the size of one step at a number. |
| [`ulp_error`](#ulp_error) | Tells you the error of a result in steps, with a fraction. |
| [`class_`](#class_) | Tells you what kind of number a float is. |
| [`class_match`](#class_match) | Tells you if the got value is the right kind of number. |
| [`abs_error`](#abs_error) | Tells you how far the got value is from the expected value. |
| [`rel_error`](#rel_error) | Tells you the error as a share of the expected value. |
| [`check`](#check) | Tells you if a result is close enough to the expected value. |
| [`first_passing`](#first_passing) | Tells you the first tolerance in a list that accepts a result. |
| [`l2_norm`](#l2_norm) | Tells you the length of a list of numbers. |
| [`rel_l2_error`](#rel_l2_error) | Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. |
| [`rel_max_error`](#rel_max_error) | Tells you the worst single error in a list, as a share of the largest right answer. |
| [`max_abs_error`](#max_abs_error) | Tells you the largest plain error in a list and where it is. |
| [`write_summary`](#write_summary) | Writes the score as one short line of text. |
| [`write_markdown`](#write_markdown) | Writes the score as a table for a person to read. |
| [`parse_table`](#parse_table) | Reads a table of test data from text. |
| [`read_file`](#read_file) | Reads a file into text. |
| [`parse_f64`](#parse_f64) | Reads a decimal number from text and gives a 64-bit float. |
| [`parse_f32`](#parse_f32) | Reads a decimal number from text and gives a 32-bit float. |
| [`signed_ulp_error`](#signed_ulp_error) | Tells you the error of a result in steps, with a sign. |
| [`max_ulp_error`](#max_ulp_error) | Tells you the largest error in steps in a list, and where it is. |
| [`max_ulp_distance`](#max_ulp_distance) | Tells you the largest ULP distance in a list of pairs, and where it is. |
| [`min_abs`](#min_abs) | Tells you the smallest absolute limit that accepts a result. |
| [`min_rel`](#min_rel) | Tells you the smallest relative limit that accepts a result. |
| [`l1_norm`](#l1_norm) | Tells you the sum of the sizes of a list of numbers. |
| [`rel_l1_error`](#rel_l1_error) | Tells you how far a list of results is from a list of right answers, as a share, with the sum of sizes. |
| [`growth_fit`](#growth_fit) | Tells you how fast an error grows when the problem gets bigger. |

### `ulp_distance`

- **In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

- **Call:** `ulp_distance(a: float, b: float) -> int | None`. The 32-bit form is `ulp_distance_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| a | float | none | the first float | any value, also NaN and infinity |
| b | float | none | the second float | any value, also NaN and infinity |

- **Result:** `int` or `None`. The number of floats between `a` and `b`, from 0 up. `None` when a value is NaN, when only one value is infinite, or when the two infinities have opposite signs. The values +0 and -0 count as the same number.
- **Errors:**

None. This function never raises an error.

- **Example:**

```python
import pyrmathverify as verify

print(verify.ulp_distance(1.0, 1.0 + 2.0**-52))
print(verify.ulp_distance(float("nan"), 1.0))
```

Output:

```text
1
None
```

- **Method:** It puts the floats in one order by their bit patterns, and it subtracts the two positions.

### `ulp_size`

- **In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

- **Call:** `ulp_size(x: float) -> float`. The 32-bit form is `ulp_size_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | float | same as your data | the number to measure at | finite (not NaN, not infinite); the sign does not change the result |

- **Result:** `float`. The distance from `|x|` to the next larger float. At 0 it is the smallest positive float.
- **Errors:**

- `InvalidInputError` (also `ValueError`), `name` is `x`: `x` is NaN or infinite. Give a finite number.

- **Example:**

```python
import pyrmathverify as verify

print(verify.ulp_size(1.0))
print(verify.ulp_size(1024.0))
```

Output:

```text
2.220446049250313e-16
2.2737367544323206e-13
```

- **Method:** It reads the exponent of `x` from its bit pattern and builds the power of two that is the step.

### `ulp_error`

- **In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

- **Call:** `ulp_error(oracle: float, got: float) -> float`. The 32-bit form is `ulp_error_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| oracle | float | same as your data | the exact answer | finite (not NaN, not infinite); not larger than the largest value of the type |
| got | float | same as your data | the result to check | finite (not NaN, not infinite) |

- **Result:** `float`. `|got - oracle|` divided by the size of one step at `|oracle|`. It can have a fraction, for example 0.25 steps.
- **Errors:**

- `InvalidInputError` (also `ValueError`), `name` is `oracle`: the oracle is NaN, infinite or too large for the type. Give a finite value.
- `InvalidInputError` (also `ValueError`), `name` is `got`: `got` is NaN or infinite. Check your code.
- `NoValueError` (also `ArithmeticError`): the result is too large for a `float`.

- **Example:**

```python
import pyrmathverify as verify

print(verify.ulp_error(2.0, 2.0000000000000004))
print(verify.ulp_error(1.0, 1.5))
```

Output:

```text
1.0
2251799813685248.0
```

- **Method:** It divides the difference by the exact power of two that is the step at the oracle.

### `class_`

- **In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

- **Call:** `class_(x: float) -> Class`. The 32-bit form is `class_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | float | none | the number to classify | any value |

- **Result:** `Class`, an `IntEnum`. One of `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`. The values go from 0 (`Nan`) to 8 (`PosInfinite`). Use `.name` for the text.
- **Errors:**

None. This function never raises an error.

- **Example:**

```python
import pyrmathverify as verify

print(verify.class_(1.0).name)
print(verify.class_(float("-inf")).name)
```

Output:

```text
PosNormal
NegInfinite
```

- **Method:** It reads the sign, exponent and fraction bits of `x`.

### `class_match`

- **In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

- **Call:** `class_match(expected: float, got: float) -> bool`. The 32-bit form is `class_match_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| expected | float | none | the right value | any value |
| got | float | none | the value to check | any value |

- **Result:** `bool`. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.
- **Errors:**

None. This function never raises an error.

- **Example:**

```python
import pyrmathverify as verify

print(verify.class_match(float("nan"), float("nan")))
print(verify.class_match(0.0, -0.0))
```

Output:

```text
True
False
```

- **Method:** It compares the classes of the two values.

### `abs_error`

- **In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

- **Call:** `abs_error(expected: float, got: float) -> float`. The 32-bit form is `abs_error_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| expected | float | same as your data | the answer that you know is right | finite (not NaN, not infinite) |
| got | float | same as your data | the answer that your code gave | finite (not NaN, not infinite) |

- **Result:** `float`. `|got - expected|`, rounded once.
- **Errors:**

- `InvalidInputError` (also `ValueError`), `name` is `expected` or `got`: a value is NaN or infinite. Give finite values.
- `NoValueError` (also `ArithmeticError`): the error is larger than the largest finite float.

- **Example:**

```python
import pyrmathverify as verify

print(verify.abs_error(1.0, 1.25))
```

Output:

```text
0.25
```

- **Method:** One subtraction, then the absolute value.

### `rel_error`

- **In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

- **Call:** `rel_error(expected: float, got: float) -> float`. The 32-bit form is `rel_error_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| expected | float | same as your data | the answer that you know is right | finite (not NaN, not infinite); not 0 |
| got | float | same as your data | the answer that your code gave | finite (not NaN, not infinite) |

- **Result:** `float`. `|got - expected| / |expected|`, as a share (0.25 means 25 percent).
- **Errors:**

- `InvalidInputError` (also `ValueError`), `name` is `expected` or `got`: a value is NaN or infinite. Give finite values.
- `InvalidInputError` (also `ValueError`), `name` is `expected`: `expected` is 0. Use `abs_error` instead.
- `NoValueError` (also `ArithmeticError`): the result is too large.

- **Example:**

```python
import pyrmathverify as verify

print(verify.rel_error(2.0, 2.5))
```

Output:

```text
0.25
```

- **Method:** One subtraction and one division. It halves the values first when the difference would overflow.

### `check`

- **In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

- **Call:** `check(tolerance: Tolerance, expected: float, got: float) -> bool`. The 32-bit form is `check_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| tolerance | Tolerance | none | the error that you accept | see the fields below |
| expected | float | same as your data | the right value | NaN and infinity are allowed |
| got | float | same as your data | the value to check | NaN and infinity are allowed |

- **Result:** `bool`. `True` when the case passes. When a value is NaN or infinite, the answer is the result of `class_match`.

`Tolerance` is a frozen record with these fields:

- `kind` (`int`): 0 for an absolute and relative limit, 1 for a limit in ULPs.
- `abs` (`float`, default 0.0): the absolute limit. It is used when `kind` is 0.
- `rel` (`float`, default 0.0): the relative limit. It is used when `kind` is 0.
- `ulps` (`int`, default 0): the largest accepted ULP distance. It is used when `kind` is 1.

With `kind` 0 a case passes when `|got - expected| <= abs + rel * |expected|`.
- **Errors:**

- `InvalidInputError` (also `ValueError`), `name` is `abs` or `rel`: the limit is NaN, infinite or below 0. Give a finite limit of 0 or more.
- `InvalidInputError` (also `ValueError`), `name` is `expected`: the tolerance has only a relative limit and `expected` is 0. Add an absolute limit.

- **Example:**

```python
import pyrmathverify as verify

tolerance = verify.Tolerance(1, ulps=4)
print(verify.check(tolerance, 2.0, 2.0000000000000004))
print(verify.check(tolerance, 2.0, 2.0000000000000044))
```

Output:

```text
True
False
```

- **Method:** It compares the ULP distance with `ulps`, or the error with `abs + rel * |expected|`.

### `first_passing`

- **In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

- **Call:** `first_passing(tiers: Sequence[Tolerance], expected: float, got: float) -> int | None`. The 32-bit form is `first_passing_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| tiers | Sequence[Tolerance] | none | tolerances from strict to loose | not empty |
| expected | float | same as your data | the right value | NaN and infinity are allowed |
| got | float | same as your data | the value to check | NaN and infinity are allowed |

- **Result:** `int` or `None`. The position of the first tier that passes (the first tier is 0). `None` when no tier passes.
- **Errors:**

- `InvalidInputError` (also `ValueError`), `name` is `tiers`: the list is empty. Give at least one tolerance.
- The errors of `check`: the first one is raised at once.

- **Example:**

```python
import pyrmathverify as verify

tiers = [verify.Tolerance(1, ulps=0), verify.Tolerance(1, ulps=4)]
print(verify.first_passing(tiers, 2.0, 2.0000000000000004))
print(verify.first_passing(tiers, 2.0, 3.0))
```

Output:

```text
1
None
```

- **Method:** It calls `check` for each tier in order and stops at the first pass.

### `l2_norm`

- **In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

- **Call:** `l2_norm(x: Sequence[float]) -> float`. The 32-bit form is `l2_norm_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | Sequence[float] | same as your data | the list of numbers | not empty; each value finite (not NaN, not infinite) |

- **Result:** `float`. The square root of the sum of the squares of the values.
- **Errors:**

- `InvalidInputError` (also `ValueError`), `name` is `x`: the list is empty, or a value is NaN or infinite. Give a non-empty list of finite numbers.
- `NoValueError` (also `ArithmeticError`): the norm is too large.

- **Example:**

```python
import pyrmathverify as verify

print(verify.l2_norm([3.0, 4.0]))
```

Output:

```text
5.0
```

- **Method:** It divides each value by the largest one before it squares, so the squares do not overflow.

### `rel_l2_error`

- **In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

- **Call:** `rel_l2_error(expected: Sequence[float], got: Sequence[float]) -> float`. The 32-bit form is `rel_l2_error_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| expected | Sequence[float] | same as your data | the right values | not empty; each value finite (not NaN, not infinite); not all 0 (except `max_abs_error`) |
| got | Sequence[float] | same as your data | the values to check | same length as `expected`; each value finite (not NaN, not infinite) |

- **Result:** `float`. The l2 norm of `got - expected` divided by the l2 norm of `expected`.
- **Errors:**

- `InvalidInputError` (also `ValueError`), `name` is `expected` or `got`: `expected` is empty, not finite or all 0, or `got` has another length or is not finite. Correct the lists.
- `NoValueError` (also `ArithmeticError`): a norm or the quotient is too large.

- **Example:**

```python
import pyrmathverify as verify

print(verify.rel_l2_error([3.0, 4.0], [3.0, 4.5]))
```

Output:

```text
0.1
```

- **Method:** It subtracts value by value, then divides one l2 norm by the other.

### `rel_max_error`

- **In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

- **Call:** `rel_max_error(expected: Sequence[float], got: Sequence[float]) -> float`. The 32-bit form is `rel_max_error_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| expected | Sequence[float] | same as your data | the right values | not empty; each value finite (not NaN, not infinite); not all 0 (except `max_abs_error`) |
| got | Sequence[float] | same as your data | the values to check | same length as `expected`; each value finite (not NaN, not infinite) |

- **Result:** `float`. The largest `|got_i - expected_i|` divided by the largest `|expected_i|`.
- **Errors:**

- `InvalidInputError` (also `ValueError`): the same input limits fail as for `rel_l2_error`. Correct the lists.
- `NoValueError` (also `ArithmeticError`): a difference or the quotient is too large.

- **Example:**

```python
import pyrmathverify as verify

print(verify.rel_max_error([3.0, 4.0], [3.0, 4.5]))
```

Output:

```text
0.125
```

- **Method:** It takes the largest difference and the largest expected value, and divides.

### `max_abs_error`

- **In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

- **Call:** `max_abs_error(expected: Sequence[float], got: Sequence[float]) -> AbsMaximum`. The 32-bit form is `max_abs_error_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| expected | Sequence[float] | same as your data | the right values | not empty; each value finite (not NaN, not infinite); not all 0 (except `max_abs_error`) |
| got | Sequence[float] | same as your data | the values to check | same length as `expected`; each value finite (not NaN, not infinite) |

- **Result:** `AbsMaximum`, a frozen record with two fields:

- `value` (`float`): the largest `|got_i - expected_i|`.
- `index` (`int`): the first position, from 0, where it occurs.
- **Errors:**

- `InvalidInputError` (also `ValueError`), `name` is `expected` or `got`: `expected` is empty or not finite, or `got` has another length or is not finite. Correct the lists.
- `NoValueError` (also `ArithmeticError`): a difference is too large.

- **Example:**

```python
import pyrmathverify as verify

result = verify.max_abs_error([1.0, 2.0, 3.0], [1.0, 2.5, 3.1])
print(result)
print(result.index)
```

Output:

```text
AbsMaximum(value=0.5, index=1)
1
```

- **Method:** It goes through the lists once and keeps the largest difference.

### `write_summary`

- **In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

- **Call:** `write_summary(w: Callable[[bytes], object], score: Score) -> int`. The 32-bit form is `write_summary_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| w | Callable[[bytes], object] | none | a function that takes `bytes`; it can be called many times | an error in it stops the call |
| score | Score | none | the score to write | see the fields below |

- **Result:** `int`. The number of bytes written. The text goes to `w`.

`Score` is a frozen record with these fields:

- `tiers` (`tuple[Tolerance, ...]`): exactly three tolerances, from strict to loose.
- `axis` (`int`): the scale of the input values. 0 is linear, 1 is logarithmic (steps of the power of 10).
- `lo`, `hi` (`float`): the lowest and highest input value of the histogram.
- `cases` (`tuple[Case, ...]`, default empty): the cases to score.

`Case` is a frozen record with the fields `index` (`int`), `input` (`float`), `expected` (`float`) and `got` (`float`).

The line has the counts, the worst errors and the histogram, with `;` between the parts.
- **Errors:**

- `IoError` (also `OSError`): `w` raised an error. Correct the writer.
- `InvalidInputError` (also `ValueError`): the score has a wrong form, for example an axis that is not 0 or 1, or not three tiers. Correct the score.

- **Example:**

```python
import pyrmathverify as verify

tiers = (verify.Tolerance(1, ulps=0), verify.Tolerance(1, ulps=4), verify.Tolerance(1, ulps=16))
score = verify.Score(tiers, 0, 1.0, 10.0, (verify.Case(0, 2.0, 2.0, 2.0000000000000004),))
chunks = []
size = verify.write_summary(chunks.append, score)
print(size == len(b"".join(chunks)))
print(b"".join(chunks).decode())
```

Output:

```text
True
cases=1;passed=0,1,0;failed=0;class=0;unscored=0;max_ulps=1@0;max_abs=0x3cc0000000000000@0;cells=0:1:1;under=0;over=0;nan=0
```

- **Method:** It writes each count in a fixed order.

### `write_markdown`

- **In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

- **Call:** `write_markdown(w: Callable[[bytes], object], title: str, score: Score) -> int`. The 32-bit form is `write_markdown_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| w | Callable[[bytes], object] | none | a function that takes `bytes` | an error in it stops the call |
| title | str | none | the name of the table | text |
| score | Score | none | the score to write | see `write_summary` |

- **Result:** `int`. The number of bytes written. The text goes to `w`. It is a Markdown table with the cases, the passes of each tier, the fails, the worst errors and the histogram.
- **Errors:**

- `IoError` (also `OSError`): `w` raised an error. Correct the writer.
- `InvalidInputError` (also `ValueError`): the score has a wrong form. Correct the score.

- **Example:**

```python
import pyrmathverify as verify

tiers = (verify.Tolerance(1, ulps=0), verify.Tolerance(1, ulps=4), verify.Tolerance(1, ulps=16))
score = verify.Score(tiers, 0, 1.0, 10.0, (verify.Case(0, 2.0, 2.0, 2.0000000000000004),))
chunks = []
verify.write_markdown(chunks.append, "Demo", score)
print(b"".join(chunks).decode()[:60])
```

Output:

```text
## Demo

| measure | value |
|---|---|
| cases | 1 |
| tier 
```

- **Method:** It writes one table row for each measure.

### `parse_table`

- **In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

- **Call:** `parse_table(text: str) -> Table`. The 32-bit form is `parse_table_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| text | str | none | the text of a tab-separated table | lines that start with `#` at the top are the header; the next line names the columns; the names are not empty or repeated; each record has the same number of fields |

- **Result:** `Table`, a frozen record with three fields:

- `columns` (`int`): the number of columns.
- `header` (`int`): the number of header lines.
- `records` (`int`): the number of records.
- **Errors:**

- `FormatError` (also `ValueError`): a line has a wrong form. `position` is the line number. Correct that line.

- **Example:**

```python
import pyrmathverify as verify

table = verify.parse_table("#note\na\tb\n1\t2\n3\t4\n")
print(table)
```

Output:

```text
Table(columns=2, header=1, records=2)
```

- **Method:** It reads the text line by line and checks each line.

### `read_file`

- **In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

- **Call:** `read_file(path: str) -> str`. The 32-bit form is `read_file_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| path | str | none | the path of the file | a UTF-8 text file |

- **Result:** `str`. The text of the file.
- **Errors:**

- `IoError` (also `OSError`): the file cannot be read or is not UTF-8 text. Check the path and the file.

- **Example:**

```python
import pyrmathverify as verify

import pathlib
import tempfile

with tempfile.TemporaryDirectory() as folder:
    path = pathlib.Path(folder) / "data.tsv"
    path.write_text("a\tb\n1\t2\n")
    print(repr(verify.read_file(str(path))))
```

Output:

```text
'a\tb\n1\t2\n'
```

- **Method:** It reads the whole file with the file reader of the C library.

### `parse_f64`

- **In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

- **Call:** `parse_f64(text: str) -> float`. The 32-bit form is `parse_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| text | str | none | a decimal number | forms such as `1.5`, `-2e10`, `inf` or `nan`; upper and lower case are allowed |

- **Result:** `float`. The nearest 64-bit float to the number. A number that is too large gives infinity.
- **Errors:**

- `InvalidInputError` (also `ValueError`), `name` is `text`: the text is not a number. Correct the text.

- **Example:**

```python
import pyrmathverify as verify

print(verify.parse_f64("1.5"))
print(verify.parse_f64("1e400"))
```

Output:

```text
1.5
inf
```

- **Method:** It uses the number reader of the Rust standard library.

### `parse_f32`

- **In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

- **Call:** `parse_f32(text: str) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| text | str | none | a decimal number | the same forms as for `parse_f64` |

- **Result:** `float`. The nearest 32-bit float to the number, as a Python `float`. A number that is too large gives infinity.
- **Errors:**

- `InvalidInputError` (also `ValueError`), `name` is `text`: the text is not a number. Correct the text.

- **Example:**

```python
import pyrmathverify as verify

print(verify.parse_f32("0.1"))
```

Output:

```text
0.10000000149011612
```

- **Method:** It uses the number reader of the Rust standard library.

### `signed_ulp_error`

- **In plain words:** Tells you the error of a result in steps, with a sign. Use it to see if your result is too high (plus) or too low (minus).

- **Call:** `signed_ulp_error(oracle: float, got: float) -> float`. The 32-bit form is `signed_ulp_error_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| oracle | float | same as your data | the exact answer | finite (not NaN, not infinite) |
| got | float | same as your data | the result to check | finite (not NaN, not infinite) |

- **Result:** `float`. Like `ulp_error`, with the sign of `got - oracle`.
- **Errors:**

- `InvalidInputError` (also `ValueError`): the limits of `ulp_error` fail. Give finite values.
- `NoValueError` (also `ArithmeticError`): the result is too large.

- **Example:**

```python
import pyrmathverify as verify

print(verify.signed_ulp_error(1.0, 0.5))
```

Output:

```text
-2251799813685248.0
```

- **Method:** It is `ulp_error` with the sign of the difference.

### `max_ulp_error`

- **In plain words:** Tells you the largest error in steps in a list, and where it is.

- **Call:** `max_ulp_error(oracle: Sequence[float], got: Sequence[float]) -> UlpMaximum`. The 32-bit form is `max_ulp_error_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| oracle | Sequence[float] | same as your data | the exact answers | not empty; each value finite (not NaN, not infinite) |
| got | Sequence[float] | same as your data | the results to check | same length as `oracle`; finite |

- **Result:** `UlpMaximum`, a frozen record with two fields:

- `value` (`float`): the largest `ulp_error`.
- `index` (`int`): the first position, from 0, where it occurs.
- **Errors:**

- `InvalidInputError` (also `ValueError`): a list is empty, has another length or has a value that is not finite. Correct the lists.
- `NoValueError` (also `ArithmeticError`): an error is too large.

- **Example:**

```python
import pyrmathverify as verify

print(verify.max_ulp_error([1.0, 2.0], [1.0, 2.0000000000000004]))
```

Output:

```text
UlpMaximum(value=1.0, index=1)
```

- **Method:** It applies `ulp_error` to each pair and keeps the largest.

### `max_ulp_distance`

- **In plain words:** Tells you the largest ULP distance in a list of pairs, and where it is.

- **Call:** `max_ulp_distance(expected: Sequence[float], got: Sequence[float]) -> UlpMaximum`. The 32-bit form is `max_ulp_distance_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| expected | Sequence[float] | none | the right values | not empty |
| got | Sequence[float] | none | the values to check | same length as `expected` |

- **Result:** `UlpMaximum` with a whole number in `value` (the largest ULP distance) and `index` (the first position, from 0).
- **Errors:**

- `InvalidInputError` (also `ValueError`): a list is empty, has another length, or a pair has no ULP distance (NaN, for example). Correct the lists.

- **Example:**

```python
import pyrmathverify as verify

print(verify.max_ulp_distance([1.0, 2.0], [1.0, 2.0000000000000004]))
```

Output:

```text
UlpMaximum(value=1, index=1)
```

- **Method:** It applies `ulp_distance` to each pair and keeps the largest.

### `min_abs`

- **In plain words:** Tells you the smallest absolute limit that accepts a result. Use it to find the tolerance that your result needs.

- **Call:** `min_abs(expected: float, got: float) -> float`. The 32-bit form is `min_abs_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| expected | float | same as your data | the answer that you know is right | finite (not NaN, not infinite) |
| got | float | same as your data | the answer that your code gave | finite (not NaN, not infinite) |

- **Result:** `float`. `|got - expected|`, the smallest `abs` limit for which `check` passes.
- **Errors:**

- `InvalidInputError` (also `ValueError`): a value is NaN or infinite. Give finite values.
- `NoValueError` (also `ArithmeticError`): the result is too large.

- **Example:**

```python
import pyrmathverify as verify

print(verify.min_abs(1.0, 1.5))
```

Output:

```text
0.5
```

- **Method:** It measures the difference in the type of the call.

### `min_rel`

- **In plain words:** Tells you the smallest relative limit that accepts a result.

- **Call:** `min_rel(expected: float, got: float) -> float`. The 32-bit form is `min_rel_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| expected | float | same as your data | the right value | finite (not NaN, not infinite); not 0 |
| got | float | same as your data | the answer that your code gave | finite (not NaN, not infinite) |

- **Result:** `float`. The first finite `rel` of 0 or more for which `check` passes with `abs` 0.
- **Errors:**

- `InvalidInputError` (also `ValueError`): a value is NaN or infinite, or `expected` is 0. Correct the values.
- `NoValueError` (also `ArithmeticError`): the result is too large.

- **Example:**

```python
import pyrmathverify as verify

print(verify.min_rel(1.0, 1.5))
```

Output:

```text
0.5
```

- **Method:** It finds the first `r` for which `r * |expected|`, rounded, is at least the difference.

### `l1_norm`

- **In plain words:** Tells you the sum of the sizes of a list of numbers.

- **Call:** `l1_norm(x: Sequence[float]) -> float`. The 32-bit form is `l1_norm_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| x | Sequence[float] | same as your data | the list of numbers | not empty; each value finite (not NaN, not infinite) |

- **Result:** `float`. The sum of `|x_i|`.
- **Errors:**

- `InvalidInputError` (also `ValueError`): the list is empty or a value is NaN or infinite. Correct the list.
- `NoValueError` (also `ArithmeticError`): the sum is too large.

- **Example:**

```python
import pyrmathverify as verify

print(verify.l1_norm([1.0, -2.0]))
```

Output:

```text
3.0
```

- **Method:** It adds the absolute values.

### `rel_l1_error`

- **In plain words:** Tells you how far a list of results is from a list of right answers, as a share, with the sum of sizes.

- **Call:** `rel_l1_error(expected: Sequence[float], got: Sequence[float]) -> float`. The 32-bit form is `rel_l1_error_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| expected | Sequence[float] | same as your data | the right values | not empty; each value finite (not NaN, not infinite); not all 0 (except `max_abs_error`) |
| got | Sequence[float] | same as your data | the values to check | same length as `expected`; each value finite (not NaN, not infinite) |

- **Result:** `float`. The l1 norm of `got - expected` divided by the l1 norm of `expected`.
- **Errors:**

- `InvalidInputError` (also `ValueError`): the same limits fail as for `rel_l2_error`. Correct the lists.
- `NoValueError` (also `ArithmeticError`): a sum or the quotient is too large.

- **Example:**

```python
import pyrmathverify as verify

print(verify.rel_l1_error([1.0, 2.0], [1.0, 3.0]))
```

Output:

```text
0.3333333333333333
```

- **Method:** It divides one l1 norm by the other.

### `growth_fit`

- **In plain words:** Tells you how fast an error grows when the problem gets bigger.

- **Call:** `growth_fit(sizes: Sequence[float], errors: Sequence[float]) -> Growth`. The 32-bit form is `growth_fit_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| sizes | Sequence[float] | same as your data | the problem sizes | finite, above 0 |
| errors | Sequence[float] | same as your data | the error at each size | same length as `sizes`; finite, above 0 |

- **Result:** `Growth`, a frozen record with two fields:

- `exponent` (`float`): the slope of the fitted line in log2 space.
- `intercept` (`float`): the height of that line at size 1, in log2 space.
- **Errors:**

- `InvalidInputError` (also `ValueError`): a list is too short, has another length or has a value that does not fit. Correct the lists.
- `NoValueError` (also `ArithmeticError`): the fit is too large.

- **Example:**

```python
import pyrmathverify as verify

print(verify.growth_fit([1.0, 2.0, 4.0], [2.0, 4.0, 8.0]))
```

Output:

```text
Growth(exponent=1.0, intercept=1.0)
```

- **Method:** It fits a straight line to the logarithms (base 2) of the errors and the sizes, by least squares.

## Errors

A failed call raises a subclass of `VerifyError`. Each subclass is also a built-in error class:

| Class | Also | Meaning |
| --- | --- | --- |
| `InvalidInputError` | `ValueError` | An argument breaks a rule of the function. |
| `NoValueError` | `ArithmeticError` | The result does not fit in a float. |
| `FormatError` | `ValueError` | The text of a table has a wrong form. |
| `IoError` | `OSError` | A file or a writer failed. |
| `NullPointerError` | `ValueError` | A required value is missing. |
| `PanicError` | `RuntimeError` | The library stopped on an internal fault. |
| `UnknownError` | `RuntimeError` | An error code that the package does not know. |

`LibraryNotFoundError` (also `OSError`) is raised when the package cannot load its library.

A `VerifyError` has these attributes:

- `status` (`int`): the error code.
- `kind` (`int`) and `kind_name` (`str`): the kind of the error, for example 1 and `invalid_input`.
- `name` (`str`): the name of the argument that is wrong. It can be empty.
- `reason` (`str`): the cause, in words.
- `position` (`int` or `None`): the line number for a `FormatError`, else `None` or 0.

```python
import pyrmathverify as verify

try:
    verify.ulp_size(float("nan"))
except verify.VerifyError as error:
    print(type(error).__name__)
    print(isinstance(error, ValueError))
    print(error.status, error.kind, error.kind_name)
    print(error.name, "-", error.reason)
    print(error.position)
```

Output:

```text
InvalidInputError
True
257 1 invalid_input
x - must be finite
0
```

Read more in the [Python guide](https://github.com/ricemath/ricemath-verify/blob/main/docs/python.md).

## Number types

- The functions take Python `float` values. A Python `int` also works.
- The `_f32` forms round the inputs to 32-bit floats and give a result with 32-bit precision.
- A list argument can be any sequence of numbers, for example a `list` or a `tuple`.
- A text argument is a `str`.
- A whole-number result is a Python `int` with its full width.
- `Class` is an `IntEnum`. `Tolerance`, `Score`, `Case`, `UlpMaximum`, `AbsMaximum`, `Growth` and `Table` are frozen records.

## Accuracy

The tests replay every function against test data from an independent exact model. The validation report has 39 entries (a function in 64-bit or 32-bit form) and 7439 test rows in all. In 32 of the 39 entries the `worst` value is 0. The `worst` value is not 0 in 7 entries: `rel_error` (0.5 in both forms), `l2_norm` (0.8657 and 0.8153), `rel_max_error` in 32-bit form (0.4072) and `rel_l2_error` (475500000000000.0 in 64-bit form, 528500.0 in 32-bit form). The largest `worst` value is the one of `rel_l2_error` in 64-bit form. The result bits of the Python package are equal to the bits of the Rust core. The validation report lists the test rows and the largest measured error of each function. It does not tell you how a function behaves on other inputs. Read the [validation report](https://github.com/ricemath/ricemath-verify/blob/main/docs/validation-report.json) and the [Python guide](https://github.com/ricemath/ricemath-verify/blob/main/docs/python.md).

## Release notes

Newest first. Read the full list in the [CHANGELOG](https://github.com/ricemath/ricemath-verify/blob/main/CHANGELOG.md).

### 0.1.2 (2026-12-14)

- A new page explains the library and each function in plain words. This page now has a section for each function.

### 0.1.1 (Python, 2026-12-10)

- First release of `pyrmathverify` on PyPI. It has the same functions as the Rust crate `ricemath-verify`.
- The Rust crate is on [crates.io](https://crates.io/crates/ricemath-verify). The version number is 0.1.1 in all packages.

Not in this language: error_bin, list, parse_expect, write_repr_f64, x_bin

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-verify/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
