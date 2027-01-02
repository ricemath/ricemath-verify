# C library (`ricemath-verify-capi`), for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

`ricemath-verify` is a small library that helps you check a number that a program gives you. A program that does maths on a computer often gives an answer that is a little wrong. The error is small, because a computer keeps only a limited number of digits. This library tells you how big the error is, and if the error is small enough for your purpose. Test writers use it to check maths code.
The C library (directory `capi/`) exports 65 C functions: 31 pairs (`f64` and `_f32`) of the functions of the library, plus `rm_verify_error_kind`, `rm_verify_error_kind_name` and `rm_verify_version`. It is thin: it holds no formula of its own. The header also works in C++ (C++11 or later).

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout (Linux; needs `cargo` and a C compiler):

```text
cargo build --release -p ricemath-verify-capi
```

This writes `target/release/libricemath_verify_capi.a` (static) and `libricemath_verify_capi.so` (shared). The version is 0.1.2 (`rm_verify_version` gives it). The header is C99 and also compiles as C++11.

```text
cc -std=c99 -I capi/include prog.c target/release/libricemath_verify_capi.a -ldl -lpthread -lm
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_verify_capi -lm
```

For the shared library, set `LD_LIBRARY_PATH` to `target/release` when you run the program.
The library names itself (SONAME on Linux, `@rpath` install name on macOS), so a program finds it through an rpath or a standard folder, not through the build folder.
Include line: `#include "ricemath_verify.h"`. The header is `capi/include/ricemath_verify.h`.

## Prebuilt archives

Download archives from [GitHub Releases](https://github.com/ricemath/ricemath-verify/releases).
The normal archive name is `ricemath-verify-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-verify-capi-<version>-<target>.zip`.
An archive for a fixed processor level adds `-<level>` after the target:
`ricemath-verify-capi-<version>-<target>-<level>.tar.gz`.

| Archive target | Level | System |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | baseline (normal, recommended) | Linux, x86-64, GNU libc |
| `aarch64-unknown-linux-gnu` | baseline (normal, recommended) | Linux, ARM64, GNU libc |
| `x86_64-apple-darwin` | baseline (normal, recommended) | macOS, Intel |
| `aarch64-apple-darwin` | baseline (normal, recommended) | macOS, Apple silicon |
| `x86_64-pc-windows-msvc` | baseline (normal, recommended) | Windows, x86-64, MSVC |
| `aarch64-pc-windows-msvc` | baseline (normal, recommended) | Windows, ARM64, MSVC |
| `x86_64-unknown-linux-gnu` | `x86-64-v3` | Linux, x86-64, GNU libc |
| `x86_64-unknown-linux-gnu` | `x86-64-v4` | Linux, x86-64, GNU libc |
| `x86_64-pc-windows-msvc` | `x86-64-v3` | Windows, x86-64, MSVC |
| `x86_64-pc-windows-msvc` | `x86-64-v4` | Windows, x86-64, MSVC |

The level archives are built with `-C target-cpu=<level> -C target-feature=-fma`.
No fused multiply-add is used, so a result has the same bits as in the normal archive.
The release workflow replays the reference results through each archive before it packs it.
A runner that has no `x86-64-v4` builds that archive and does not run it.
The release text then has a line `<target> x86-64-v4: built and not run`.

To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`.
The list at the end of the output shows `x86-64-v3 (supported, searched)` or
`x86-64-v4 (supported, searched)` for each level that the processor has.
A program that uses a level archive stops on a processor below that level.
Use the normal archive when you do not know the processor.

Each archive has a C99 header in `include/` and libraries in `lib/`.
It also has `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
Linux and macOS archives have shared and static libraries.
The Windows archive has a DLL and its `.dll.lib` import library.
It also has the static `.lib` library when the build produces it.

Download the archives and `SHA256SUMS.txt` to the same directory.
Check the files before extraction:

```text
sha256sum -c SHA256SUMS.txt
```

Each file must show `OK`.
Then extract the archive for your target.
Use its `include/` and `lib/` paths when you compile and link.
The Linux archives need GNU libc from Ubuntu 24.04 or a compatible system.
The macOS archives target macOS 11.0 or later.

Tag pushes with `v<version>` or `c-v<version>` attach the archives to a release.
The tag version must match both Cargo manifests.
A manual workflow run builds workflow artifacts only.

## Quick start

A program that gets a result:

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  double e;
  int32_t code = rm_verify_abs_error(1.5, 1.75, &e, NULL);
  printf("code %d, abs_error = %g\n", (int)code, e);
  return 0;
}
```

Output:

```text
code 0, abs_error = 0.25
```

A program that shows an error (read the detail):

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  double v;
  RmVerifyErrorDetail detail;
  int32_t code = rm_verify_parse_f64((const uint8_t *)"2.5x", 4, &v, &detail);
  printf("code %d, kind %d, position %d\n", (int)code, (int)(code & 255), (int)(code >> 8));
  printf("field %s, reason %s\n", detail.field, detail.reason);
  return 0;
}
```

Output:

```text
code 257, kind 1, position 1
field text, reason invalid f64 text
```

## Functions

The names are `rm_verify_<name>` for `f64` and `rm_verify_<name>_f32` for `f32`. Arrays are a pointer and a length counted in elements. Text is UTF-8 bytes and a length. The 62 operation functions return a code and write their results through output pointers (`out`). The three helpers return their values directly. A test compiles and runs each example below; the output block is its real output.

| Function | What it does |
| --- | --- |
| [`rm_verify_ulp_distance`](#ulp_distance-rm_verify_ulp_distance) | Tells you how many steps lie between two floats. |
| [`rm_verify_ulp_size`](#ulp_size-rm_verify_ulp_size) | Tells you the size of one step at a number. |
| [`rm_verify_ulp_error`](#ulp_error-rm_verify_ulp_error) | Tells you the error of a result in steps, with a fraction. |
| [`rm_verify_class`](#class-rm_verify_class) | Tells you what kind of number a float is. |
| [`rm_verify_class_match`](#class_match-rm_verify_class_match) | Tells you if the got value is the right kind of number. |
| [`rm_verify_abs_error`](#abs_error-rm_verify_abs_error) | Tells you how far the got value is from the expected value. |
| [`rm_verify_rel_error`](#rel_error-rm_verify_rel_error) | Tells you the error as a share of the expected value. |
| [`rm_verify_check`](#check-rm_verify_check) | Tells you if a result is close enough to the expected value. |
| [`rm_verify_first_passing`](#first_passing-rm_verify_first_passing) | Tells you the first tolerance in a list that accepts a result. |
| [`rm_verify_l2_norm`](#l2_norm-rm_verify_l2_norm) | Tells you the length of a list of numbers. |
| [`rm_verify_rel_l2_error`](#rel_l2_error-rm_verify_rel_l2_error) | Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. |
| [`rm_verify_rel_max_error`](#rel_max_error-rm_verify_rel_max_error) | Tells you the worst single error in a list, as a share of the largest right answer. |
| [`rm_verify_max_abs_error`](#max_abs_error-rm_verify_max_abs_error) | Tells you the largest plain error in a list and where it is. |
| [`rm_verify_x_bin`](#x_bin-rm_verify_x_bin) | Tells you in which group an input value falls. |
| [`rm_verify_error_bin`](#error_bin-rm_verify_error_bin) | Tells you in which group an error size falls. |
| [`rm_verify_merge_histograms`](#merge_histograms-rm_verify_merge_histograms) | Joins the counts of two lists of cases on the same axis. |
| [`rm_verify_histogram_total`](#histogram_total-rm_verify_histogram_total) | Tells you how many cases a list of cases holds in all. |
| [`rm_verify_error_quantile`](#error_quantile-rm_verify_error_quantile) | Tells you the error group below which a given share of cases lies. |
| [`rm_verify_write_summary`](#write_summary-rm_verify_write_summary) | Writes the score as one short line of text. |
| [`rm_verify_write_markdown`](#write_markdown-rm_verify_write_markdown) | Writes the score as a table for a person to read. |
| [`rm_verify_parse_table`](#parse_table-rm_verify_parse_table) | Reads a table of test data from text. |
| [`rm_verify_read_file`](#read_file-rm_verify_read_file) | Reads a file into text. |
| [`rm_verify_parse_f64`](#parse_f64-rm_verify_parse_f64) | Reads a decimal number from text and gives a 64-bit float. |
| [`rm_verify_parse_f32`](#parse_f32-rm_verify_parse_f32) | Reads a decimal number from text and gives a 32-bit float. |
| [`rm_verify_parse_expect`](#parse_expect-rm_verify_parse_expect) | Reads the word that tells which error a test case must give. |
| [`rm_verify_list`](#list-rm_verify_list) | Splits a text that holds a list into its items. |
| [`rm_verify_write_repr_f64`](#write_repr_f64-rm_verify_write_repr_f64) | Writes a float as the shortest text that gives the same float back. |

### `ulp_distance` (`rm_verify_ulp_distance`)

- **In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

- **Call:**

```c
int32_t rm_verify_ulp_distance(double a, double b, uint64_t *out, int32_t *present, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_ulp_distance_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `a` | `double` | float | A float. Any value. |
| `b` | `double` | float | A float. Any value. |

- **Result:** Return: the code. `*out` (`uint64_t`): the distance in ULP. `*present` (`int32_t`): 1 when `*out` is a distance, 0 when there is none.

- **Errors:** the return code is not 0 when the call fails. It fails when: it never fails. It gives no result in the cases above. A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  uint64_t d;
  int32_t present;
  int32_t code = rm_verify_ulp_distance(1.0, 1.0000000000000002, &d, &present, NULL);
  printf("code %d, distance %llu, present %d\n", (int)code, (unsigned long long)d, (int)present);
  return 0;
}
```

Output:

```text
code 0, distance 1, present 1
```

- **Method:** It puts the floats in one order by their bit patterns, and it subtracts the two positions.

### `ulp_size` (`rm_verify_ulp_size`)

- **In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

- **Call:**

```c
int32_t rm_verify_ulp_size(double x, double *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_ulp_size_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `x` | `double` | float | A finite float. The sign does not change the result. |

- **Result:** Return: the code. `*out` (`double`): the step size, in the unit of `x`.

- **Errors:** the return code is not 0 when the call fails. It fails when: `x` is NaN or infinite (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `x`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  double step;
  int32_t code = rm_verify_ulp_size(1.0, &step, NULL);
  printf("code %d, ulp_size = %g\n", (int)code, step);
  return 0;
}
```

Output:

```text
code 0, ulp_size = 2.22045e-16
```

- **Method:** It reads the exponent of `x` from its bit pattern and builds the power of two that is the step.

### `ulp_error` (`rm_verify_ulp_error`)

- **In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

- **Call:**

```c
int32_t rm_verify_ulp_error(double oracle, double got, double *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_ulp_error_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `oracle` | `double` | float (always double precision) | The exact answer. Finite, and not larger than the largest value of the type of `got`. |
| `got` | `double` | float | The result to check. Finite. |

- **Result:** Return: the code. `*out` (`double`): the error in ULP, with a fraction.

- **Errors:** the return code is not 0 when the call fails. It fails when: `oracle` is NaN, infinite or too large for the type (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `oracle`). `got` is NaN or infinite (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `got`). The result is too large for `f64` (kind `RM_VERIFY_NO_VALUE`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  double e;
  int32_t code = rm_verify_ulp_error(1.0, 1.0000000000000004, &e, NULL);
  printf("code %d, ulp_error = %g\n", (int)code, e);
  return 0;
}
```

Output:

```text
code 0, ulp_error = 2
```

- **Method:** It divides the difference by the exact power of two that is the step at the oracle.

### `class` (`rm_verify_class`)

- **In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

- **Call:**

```c
int32_t rm_verify_class(double x, int32_t *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_class_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `x` | `double` | float | Any value. |

- **Result:** Return: the code. `*out` (`int32_t`): the class tag from 0 to 8, in the order `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`.

- **Errors:** the return code is not 0 when the call fails. It fails when: it never fails. A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  int32_t tag;
  int32_t code = rm_verify_class(1.5, &tag, NULL);
  printf("code %d, class tag = %d\n", (int)code, (int)tag);
  return 0;
}
```

Output:

```text
code 0, class tag = 7
```

- **Method:** It reads the sign, exponent and fraction bits of `x`.

### `class_match` (`rm_verify_class_match`)

- **In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

- **Call:**

```c
int32_t rm_verify_class_match(double expected, double got, int32_t *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_class_match_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected` | `double` | float | Any value. |
| `got` | `double` | float | Any value. |

- **Result:** Return: the code. `*out` (`int32_t`): 1 when the classes match, else 0.

- **Errors:** the return code is not 0 when the call fails. It fails when: it never fails. A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  int32_t same;
  int32_t code = rm_verify_class_match(0.0, -0.0, &same, NULL);
  printf("code %d, match = %d\n", (int)code, (int)same);
  return 0;
}
```

Output:

```text
code 0, match = 0
```

- **Method:** It compares the classes of the two values.

### `abs_error` (`rm_verify_abs_error`)

- **In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

- **Call:**

```c
int32_t rm_verify_abs_error(double expected, double got, double *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_abs_error_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected` | `double` | float | The right value. Finite. |
| `got` | `double` | float | The value to check. Finite. |

- **Result:** Return: the code. `*out` (`double`): `|got - expected|`, in the unit of the inputs.

- **Errors:** the return code is not 0 when the call fails. It fails when: `expected` or `got` is NaN or infinite (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `expected` or `got`). The error is larger than the largest finite float (kind `RM_VERIFY_NO_VALUE`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  double e;
  int32_t code = rm_verify_abs_error(1.5, 1.75, &e, NULL);
  printf("code %d, abs_error = %g\n", (int)code, e);
  return 0;
}
```

Output:

```text
code 0, abs_error = 0.25
```

- **Method:** One subtraction, then the absolute value.

### `rel_error` (`rm_verify_rel_error`)

- **In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

- **Call:**

```c
int32_t rm_verify_rel_error(double expected, double got, double *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_rel_error_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected` | `double` | float | The right value. Finite, not 0. |
| `got` | `double` | float | The value to check. Finite. |

- **Result:** Return: the code. `*out` (`double`): `|got - expected| / |expected|`. No unit.

- **Errors:** the return code is not 0 when the call fails. It fails when: a value is NaN or infinite (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `expected` or `got`). `expected` is 0 (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `expected`). The result is too large (kind `RM_VERIFY_NO_VALUE`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  double e;
  int32_t code = rm_verify_rel_error(2.0, 2.5, &e, NULL);
  printf("code %d, rel_error = %g\n", (int)code, e);
  return 0;
}
```

Output:

```text
code 0, rel_error = 0.25
```

- **Method:** One subtraction and one division. It halves the values first when the difference would overflow.

### `check` (`rm_verify_check`)

- **In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

- **Call:**

```c
int32_t rm_verify_check(const RmVerifyTolerance *tolerance, double expected, double got, int32_t *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_check_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `tolerance` | `const RmVerifyTolerance *` | none | `{ abs, rel }`: both finite and 0 or more. `{ ulps }`: a whole number from 0 to 2^64 - 1 (`number` or `bigint`). In C, `kind` is 0 for abs and rel, 1 for ULPs; the other fields are ignored. Not null. |
| `expected` | `double` | float | The right value. NaN and infinity are allowed. |
| `got` | `double` | float | The value to check. NaN and infinity are allowed. |

- **Result:** Return: the code. `*out` (`int32_t`): 1 when the case passes, else 0.

- **Errors:** the return code is not 0 when the call fails. It fails when: the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `expected`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  RmVerifyTolerance tol = {0, 0.1, 0.0, 0};
  int32_t pass;
  int32_t code = rm_verify_check(&tol, 1.0, 1.05, &pass, NULL);
  printf("code %d, pass = %d\n", (int)code, (int)pass);
  return 0;
}
```

Output:

```text
code 0, pass = 1
```

- **Method:** It compares the ULP distance with `n`, or the error with `abs + rel * |expected|`.

### `first_passing` (`rm_verify_first_passing`)

- **In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

- **Call:**

```c
int32_t rm_verify_first_passing(const RmVerifyTolerance *tiers, size_t len, double expected, double got, RmVerifyTier *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_first_passing_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected` | `double` | float | The right value. |
| `got` | `double` | float | The value to check. |
| `tiers, len` | `const RmVerifyTolerance *, size_t` | none | A list that is not empty, from strict to loose. In C, `len` is the number of tiers; the library reads the array and does not keep it. |

- **Result:** Return: the code. `*out` (`RmVerifyTier`): `present` is 1 and `value` is the position, or `present` is 0 when no tier passes.

- **Errors:** the return code is not 0 when the call fails. It fails when: the list is empty (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `tiers`). A tier fails in `check`. The first such error is returned at once. A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  RmVerifyTolerance tiers[3] = {{1, 0.0, 0.0, 1}, {0, 0.01, 0.0, 0}, {0, 0.1, 0.0, 0}};
  RmVerifyTier tier;
  int32_t code = rm_verify_first_passing(tiers, 3, 1.0, 1.05, &tier, NULL);
  printf("code %d, present %d, tier %zu\n", (int)code, (int)tier.present, tier.value);
  return 0;
}
```

Output:

```text
code 0, present 1, tier 2
```

- **Method:** It calls `check` for each tier in order and stops at the first pass.

### `l2_norm` (`rm_verify_l2_norm`)

- **In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

- **Call:**

```c
int32_t rm_verify_l2_norm(const double *x, size_t len, double *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_l2_norm_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `x, len` | `const double *, size_t` | float | A list that is not empty. Each value is finite. In C, `len` is the number of values. |

- **Result:** Return: the code. `*out` (`double`): the norm.

- **Errors:** the return code is not 0 when the call fails. It fails when: the list is empty, or a value is NaN or infinite (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `x`). The norm is too large for the type (kind `RM_VERIFY_NO_VALUE`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  double x[2] = {3.0, 4.0};
  double norm;
  int32_t code = rm_verify_l2_norm(x, 2, &norm, NULL);
  printf("code %d, l2_norm = %g\n", (int)code, norm);
  return 0;
}
```

Output:

```text
code 0, l2_norm = 5
```

- **Method:** It divides each value by the largest one before it squares, so the squares do not overflow.

### `rel_l2_error` (`rm_verify_rel_l2_error`)

- **In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

- **Call:**

```c
int32_t rm_verify_rel_l2_error(const double *expected, size_t expected_len, const double *got, size_t got_len, double *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_rel_l2_error_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected, expected_len` | `const double *, size_t` | float | The right values. Finite, not empty, not all 0. |
| `got, got_len` | `const double *, size_t` | float | The values to check. Finite, with the same length as `expected`. |

- **Result:** Return: the code. `*out` (`double`): the l2 norm of `got - expected` divided by the l2 norm of `expected`. No unit.

- **Errors:** the return code is not 0 when the call fails. It fails when: `expected` is empty, not finite or all 0, or `got` has another length or is not finite (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `expected` or `got`). A norm or the quotient is too large (kind `RM_VERIFY_NO_VALUE`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  double expected[2] = {3.0, 4.0};
  double got[2] = {3.0, 4.5};
  double e;
  int32_t code = rm_verify_rel_l2_error(expected, 2, got, 2, &e, NULL);
  printf("code %d, rel_l2_error = %g\n", (int)code, e);
  return 0;
}
```

Output:

```text
code 0, rel_l2_error = 0.1
```

- **Method:** It subtracts value by value, then divides one l2 norm by the other.

### `rel_max_error` (`rm_verify_rel_max_error`)

- **In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

- **Call:**

```c
int32_t rm_verify_rel_max_error(const double *expected, size_t expected_len, const double *got, size_t got_len, double *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_rel_max_error_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected, expected_len` | `const double *, size_t` | float | The right values. Finite, not empty, not all 0. |
| `got, got_len` | `const double *, size_t` | float | The values to check. Finite, with the same length as `expected`. |

- **Result:** Return: the code. `*out` (`double`): the largest `|got_i - expected_i|` divided by the largest `|expected_i|`. No unit.

- **Errors:** the return code is not 0 when the call fails. It fails when: the same input rules fail as for `rel_l2_error` (kind `RM_VERIFY_INVALID_INPUT`). A difference or the quotient is too large (kind `RM_VERIFY_NO_VALUE`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  double expected[2] = {3.0, 4.0};
  double got[2] = {3.0, 4.5};
  double e;
  int32_t code = rm_verify_rel_max_error(expected, 2, got, 2, &e, NULL);
  printf("code %d, rel_max_error = %g\n", (int)code, e);
  return 0;
}
```

Output:

```text
code 0, rel_max_error = 0.125
```

- **Method:** It takes the largest difference and the largest expected value, and divides.

### `max_abs_error` (`rm_verify_max_abs_error`)

- **In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

- **Call:**

```c
int32_t rm_verify_max_abs_error(const double *expected, size_t expected_len, const double *got, size_t got_len, RmVerifyAbsMaximum *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_max_abs_error_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `expected, expected_len` | `const double *, size_t` | float | The right values. Finite, not empty. They may all be 0. |
| `got, got_len` | `const double *, size_t` | float | The values to check. Finite, with the same length as `expected`. |

- **Result:** Return: the code. `*out` (`RmVerifyAbsMaximum`): `value` (`double`) is the largest `|got_i - expected_i|`; `index` (`size_t`) is the first position (from 0) where it occurs.

- **Errors:** the return code is not 0 when the call fails. It fails when: `expected` is empty or not finite, or `got` has another length or is not finite (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `expected` or `got`). A difference is too large (kind `RM_VERIFY_NO_VALUE`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  double expected[3] = {1.0, 2.0, 3.0};
  double got[3] = {1.0, 2.5, 3.0};
  RmVerifyAbsMaximum worst;
  int32_t code = rm_verify_max_abs_error(expected, 3, got, 3, &worst, NULL);
  printf("code %d, value %g at index %zu\n", (int)code, worst.value, worst.index);
  return 0;
}
```

Output:

```text
code 0, value 0.5 at index 1
```

- **Method:** It goes through the lists once and keeps the largest difference.

### `x_bin` (`rm_verify_x_bin`)

- **In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

- **Call:**

```c
int32_t rm_verify_x_bin(const RmVerifyAxis *axis, size_t bins, double x, RmVerifyXBin *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_x_bin_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `axis` | `const RmVerifyAxis *` | float | `scale` is `'linear'` or `'log10'`. `lo` and `hi` are finite and `hi` is larger than `lo`. For `log10`, `lo` is larger than 0. In C, `kind` is 0 (linear) or 1 (log10). Not null. |
| `bins` | `size_t` | count | The number of groups, from 1 to 65536. |
| `x` | `double` | float | The input value. Any `double`. |

- **Result:** Return: the code. `*out` (`RmVerifyXBin`): `kind` is 0 (bin), 1 (under), 2 (over) or 3 (NaN). `index` (`size_t`) is the bin number for kind 0, else 0.

- **Errors:** the return code is not 0 when the call fails. It fails when: `lo`, `hi` or `bins` is outside its range (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `lo`, `hi` or `bins`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  RmVerifyAxis axis = {0, 0.0, 10.0};
  RmVerifyXBin bin;
  int32_t code = rm_verify_x_bin(&axis, 5, 7.5, &bin, NULL);
  printf("code %d, kind %d, index %zu\n", (int)code, (int)bin.kind, bin.index);
  return 0;
}
```

Output:

```text
code 0, kind 0, index 3
```

- **Method:** It scales `x` to a position from 0 to 1 on the axis and multiplies by `bins`.

### `error_bin` (`rm_verify_error_bin`)

- **In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

- **Call:**

```c
int32_t rm_verify_error_bin(size_t bins, uint64_t ulps, int32_t present, size_t *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_error_bin_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `bins` | `size_t` | count | The number of groups, from 3 to 66. |
| `ulps, present` | `uint64_t, int32_t` | ULP | The ULP distance. `null` means no distance. In C, `present` is 0 for no distance; any other value uses `ulps`. |

- **Result:** Return: the code. `*out` (`size_t`): the group number from 0 to `bins - 1`.

- **Errors:** the return code is not 0 when the call fails. It fails when: `bins` is below 3 or above 66 (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `bins`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  size_t group;
  int32_t code = rm_verify_error_bin(8, 3, 1, &group, NULL);
  printf("code %d, group %zu\n", (int)code, group);
  return 0;
}
```

Output:

```text
code 0, group 2
```

- **Method:** The group is the number of bits of the distance, with an upper limit.

### `merge_histograms` (`rm_verify_merge_histograms`)

- **In plain words:** Joins the counts of two lists of cases that use the same axis. Use it to join the counts of two runs.

- **Call:**

```c
int32_t rm_verify_merge_histograms(const RmVerifyAxis *axis, const RmVerifyHistCase *cases, size_t len, const RmVerifyAxis *from, const RmVerifyHistCase *from_cases, size_t from_len, uint64_t *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_merge_histograms_f32` has the same arguments. The histogram has no float values, so it gives the same result.

- **Inputs:** the C library has no histogram object. It builds a histogram of 4 input bins and 8 error bins from a list of cases, in the way that `Score` does. Each `RmVerifyHistCase` has `x` (`double`), `ulps` (`uint64_t`) and `present` (0 means no distance). `out` has room for 35 `uint64_t` values: 32 cells row by row (input bin first), then the under, over and NaN counts. Counts add and stop at the largest `uint64_t`.

- **Errors:** the axes must be equal. If not, the kind is `RM_VERIFY_INVALID_INPUT` and `detail->field` is `from`. A bad axis gives `axis`, `lo` or `hi`. A null pointer gives `RM_VERIFY_NULL_POINTER`. `out` is not written on an error.

### `histogram_total` (`rm_verify_histogram_total`)

- **In plain words:** Tells you how many cases a list of cases holds in all, with the cases outside the axis.

- **Call:**

```c
int32_t rm_verify_histogram_total(const RmVerifyAxis *axis, const RmVerifyHistCase *cases, size_t len, uint64_t *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_histogram_total_f32` has the same arguments and the same result.

- **Inputs:** as for `rm_verify_merge_histograms`. `*out` is the total.

- **Errors:** a bad axis gives `RM_VERIFY_INVALID_INPUT`; a null pointer gives `RM_VERIFY_NULL_POINTER`.

### `error_quantile` (`rm_verify_error_quantile`)

- **In plain words:** Tells you the first error group that reaches the rank `max(1, ceil(num * n / den))` among the `n` cases inside the axis.

- **Call:**

```c
int32_t rm_verify_error_quantile(const RmVerifyAxis *axis, const RmVerifyHistCase *cases, size_t len, uint64_t num, uint64_t den, RmVerifyTier *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_error_quantile_f32` has the same arguments and the same result.

- **Result:** `out->present` is 1 and `out->value` is the error bin; or `present` is 0 when no case is inside the axis.

- **Errors:** `den` is 0, or `num` is more than `den`: kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `den` or `num`.

### `write_summary` (`rm_verify_write_summary`)

- **In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

- **Call:**

```c
int32_t rm_verify_write_summary(RmVerifyWriter w, void *ctx, const RmVerifyScore *score, size_t *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_write_summary_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `score` | `const RmVerifyScore *` | none | `tiers`: exactly three tolerances. `axis`: as for `xBin`. `cases`: a list of `{ index, input, expected, got }` (all numbers). In C, `cases` must not be null, also when `len` is 0. Not null. |

- **Result:** Return: the code. The text goes to the writer `w` in pieces. `*out` (`size_t`): the number of bytes written.

- **Errors:** the return code is not 0 when the call fails. It fails when: the writer `w` returns a value other than 0 (the output can hold a written prefix). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

static int32_t sink(void *ctx, const uint8_t *bytes, size_t len) {
  (void)ctx;
  fwrite(bytes, 1, len, stdout);
  return 0;
}

int main(void) {
  RmVerifyCase cases[2] = {{0, 1.0, 1.0, 1.0}, {1, 5.0, 2.0, 2.0000000000000004}};
  RmVerifyScore score = {{{1, 0.0, 0.0, 1}, {0, 1e-12, 0.0, 0}, {0, 1e-6, 0.0, 0}}, 0, 0.0, 10.0, cases, 2};
  size_t n;
  int32_t code = rm_verify_write_summary(sink, NULL, &score, &n, NULL);
  printf("\ncode %d, %zu bytes\n", (int)code, n);
  return 0;
}
```

Output:

```text
cases=2;passed=2,0,0;failed=0;class=0;unscored=0;max_ulps=1@1;max_abs=0x3cc0000000000000@1;cells=0:0:1,2:1:1;under=0;over=0;nan=0
code 0, 129 bytes
```

- **Method:** It writes each count in a fixed order.

### `write_markdown` (`rm_verify_write_markdown`)

- **In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

- **Call:**

```c
int32_t rm_verify_write_markdown(RmVerifyWriter w, void *ctx, const uint8_t *title, size_t title_len, const RmVerifyScore *score, size_t *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_write_markdown_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `title, title_len` | `const uint8_t *, size_t` | UTF-8 text | The name of the table. |
| `score` | `const RmVerifyScore *` | none | `tiers`: exactly three tolerances. `axis`: as for `xBin`. `cases`: a list of `{ index, input, expected, got }` (all numbers). In C, `cases` must not be null, also when `len` is 0. Not null. |

- **Result:** Return: the code. The text goes to the writer `w` in pieces. `*out` (`size_t`): the number of bytes written.

- **Errors:** the return code is not 0 when the call fails. It fails when: the writer `w` returns a value other than 0 (the output can hold a written prefix). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

static int32_t sink(void *ctx, const uint8_t *bytes, size_t len) {
  (void)ctx;
  fwrite(bytes, 1, len, stdout);
  return 0;
}

int main(void) {
  RmVerifyCase cases[2] = {{0, 1.0, 1.0, 1.0}, {1, 5.0, 2.0, 2.0000000000000004}};
  RmVerifyScore score = {{{1, 0.0, 0.0, 1}, {0, 1e-12, 0.0, 0}, {0, 1e-6, 0.0, 0}}, 0, 0.0, 10.0, cases, 2};
  size_t n;
  int32_t code = rm_verify_write_markdown(sink, NULL, (const uint8_t *)"Demo", 4, &score, &n, NULL);
  printf("\ncode %d, %zu bytes\n", (int)code, n);
  return 0;
}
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

code 0, 596 bytes
```

- **Method:** It writes one table row for each measure.

### `parse_table` (`rm_verify_parse_table`)

- **In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

- **Call:**

```c
int32_t rm_verify_parse_table(const uint8_t *text, size_t len, RmVerifyTable *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_parse_table_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `text, len` | `const uint8_t *, size_t` | UTF-8 text | The text of the table: optional `#` header lines, one line of column names, then records. Tab-separated. In C, `len` is the number of bytes. |

- **Result:** Return: the code. `*out` (`RmVerifyTable`): `columns`, `header` (header lines) and `records`, each a `size_t` count.

- **Errors:** the return code is not 0 when the call fails. It fails when: a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (kind `RM_VERIFY_FORMAT`; `detail->index` is the line number). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  const char *text = "a\tb\n1\t2\n3\t4\n";
  RmVerifyTable table;
  int32_t code = rm_verify_parse_table((const uint8_t *)text, strlen(text), &table, NULL);
  printf("code %d, columns %zu, header %zu, records %zu\n", (int)code, table.columns, table.header, table.records);
  return 0;
}
```

Output:

```text
code 0, columns 2, header 0, records 2
```

- **Method:** It reads the text line by line and checks each line.

### `read_file` (`rm_verify_read_file`)

- **In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

- **Call:**

```c
int32_t rm_verify_read_file(const uint8_t *path, size_t len, uint8_t *buffer, size_t capacity, size_t *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_read_file_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `path, len` | `const uint8_t *, size_t` | UTF-8 text | The path of a UTF-8 text file. A relative path starts at the current folder of the process. In C, `len` is the number of bytes. |
| `buffer, capacity` | `uint8_t *, size_t` | bytes | C only: the buffer that receives the bytes, and its size. The library writes no terminator. |

- **Result:** Return: the code. The file bytes are in `buffer`. `*out` (`size_t`): the number of bytes written. When the buffer is too small, the buffer and `*out` do not change.

- **Errors:** the return code is not 0 when the call fails. It fails when: the file cannot be read or is not UTF-8 text (kind `RM_VERIFY_IO`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  static uint8_t buffer[1 << 20];
  const char *path = "CHANGELOG.md";
  size_t n;
  int32_t code = rm_verify_read_file((const uint8_t *)path, strlen(path), buffer, sizeof buffer, &n, NULL);
  printf("code %d, first bytes: %.9s\n", (int)code, (const char *)buffer);
  return 0;
}
```

Output:

```text
code 0, first bytes: # Release
```

- **Method:** It calls the file reader of the Rust standard library.

### `parse_f64` (`rm_verify_parse_f64`)

- **In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

- **Call:**

```c
int32_t rm_verify_parse_f64(const uint8_t *text, size_t len, double *out, RmVerifyErrorDetail *detail);
```

  The `f32` form is `rm_verify_parse_f32` (see its own section).

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `text, len` | `const uint8_t *, size_t` | UTF-8 text | A number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. In C, `len` is the number of bytes. |

- **Result:** Return: the code. `*out` (`double`): the nearest `f64` to the number.

- **Errors:** the return code is not 0 when the call fails. It fails when: the text is not a number (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `text`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  double v;
  int32_t code = rm_verify_parse_f64((const uint8_t *)"2.5", 3, &v, NULL);
  printf("code %d, value %g\n", (int)code, (double)v);
  return 0;
}
```

Output:

```text
code 0, value 2.5
```

- **Method:** It uses the number reader of the Rust standard library.

### `parse_f32` (`rm_verify_parse_f32`)

- **In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

- **Call:**

```c
int32_t rm_verify_parse_f32(const uint8_t *text, size_t len, float *out, RmVerifyErrorDetail *detail);
```

  This is the `f32` form of `rm_verify_parse_f64`.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `text, len` | `const uint8_t *, size_t` | UTF-8 text | A number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. In C, `len` is the number of bytes. |

- **Result:** Return: the code. `*out` (`float`): the nearest `f32` to the number.

- **Errors:** the return code is not 0 when the call fails. It fails when: the text is not a number (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `text`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  float v;
  int32_t code = rm_verify_parse_f32((const uint8_t *)"0.1", 3, &v, NULL);
  printf("code %d, value %.9g\n", (int)code, (double)v);
  return 0;
}
```

Output:

```text
code 0, value 0.100000001
```

- **Method:** It uses the number reader of the Rust standard library.

### `parse_expect` (`rm_verify_parse_expect`)

- **In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

- **Call:**

```c
int32_t rm_verify_parse_expect(const uint8_t *text, size_t len, RmVerifyExpect *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_parse_expect_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `text, len` | `const uint8_t *, size_t` | UTF-8 text | One of `-` (no error), `NoValue`, `Io`, `InvalidInput:<name>` or `Format:<line>`. |

- **Result:** Return: the code. `*out` (`RmVerifyExpect`): `kind` is 0 (value), 1 (`NoValue`), 2 (`InvalidInput`), 3 (`Format`) or 4 (`Io`); `name` (`RmVerifyText`) borrows the text of the input; `line` (`size_t`) is the line number.

- **Errors:** the return code is not 0 when the call fails. It fails when: the text is none of these forms (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `text`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  const char *text = "InvalidInput:x";
  RmVerifyExpect expect;
  int32_t code = rm_verify_parse_expect((const uint8_t *)text, strlen(text), &expect, NULL);
  printf("code %d, kind %d, name %.*s\n", (int)code, (int)expect.kind, (int)expect.name.len, (const char *)expect.name.data);
  return 0;
}
```

Output:

```text
code 0, kind 2, name x
```

- **Method:** It compares the text with each form.

### `list` (`rm_verify_list`)

- **In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

- **Call:**

```c
int32_t rm_verify_list(const uint8_t *text, size_t len, uint32_t separator, RmVerifyText *buffer, size_t capacity, size_t *out, RmVerifyErrorDetail *detail);
```

- **Single precision:** `rm_verify_list_f32` has the same arguments, with `float` in place of `double` for the values (a coordinate or an `oracle` stays `double`). Limits and errors are the same.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `separator` | `uint32_t` | Unicode scalar | `','` or `';'`. In C, the code of the character. |
| `text, len` | `const uint8_t *, size_t` | UTF-8 text | The items with the separator between them. `-` is the empty list. |
| `buffer, capacity` | `RmVerifyText *, size_t` | count | C only: the array that receives the items, and its size. Each item borrows the text of the input: keep the input alive and unchanged. |

- **Result:** Return: the code. `buffer` holds the items; `*out` (`size_t`) is the number of items. When the capacity is too small, the buffer and `*out` do not change.

- **Errors:** the return code is not 0 when the call fails. It fails when: `separator` is not `,` or `;` (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `separator`). An item is empty (kind `RM_VERIFY_INVALID_INPUT`, `detail->field` is `text`). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

int main(void) {
  const char *text = "a,b,c";
  RmVerifyText items[8];
  size_t n;
  size_t i;
  int32_t code = rm_verify_list((const uint8_t *)text, strlen(text), (uint32_t)',', items, 8, &n, NULL);
  printf("code %d, %zu items:", (int)code, n);
  for (i = 0; i < n; i++) {
    printf(" %.*s", (int)items[i].len, (const char *)items[i].data);
  }
  printf("\n");
  return 0;
}
```

Output:

```text
code 0, 3 items: a b c
```

- **Method:** It splits the text at the separator.

### `write_repr_f64` (`rm_verify_write_repr_f64`)

- **In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

- **Call:**

```c
int32_t rm_verify_write_repr_f64(RmVerifyWriter w, void *ctx, double x, size_t *out, RmVerifyErrorDetail *detail);
```

  The `f32` form is `rm_verify_write_repr_f32`: `float x` in place of `double x`.

- **Inputs:** every function also takes `RmVerifyErrorDetail *detail` as its last argument (`NULL` is allowed). Pointers that read data may not be null. The caller owns all memory. The library keeps no pointer after the call.

| Name | Type | Unit | Meaning and limits |
| --- | --- | --- | --- |
| `w, ctx, x` | `RmVerifyWriter, void *, double` | float | Any value. In C, `w` is the writer function that receives the bytes and `ctx` is passed to it. A writer returns 0 for success. |

- **Result:** Return: the code. The bytes go to the writer `w`. `*out` (`size_t`): the number of bytes written.

- **Errors:** the return code is not 0 when the call fails. It fails when: the writer `w` returns a value other than 0 (the output can hold a written prefix). A null pointer gives kind `RM_VERIFY_NULL_POINTER`: give a valid pointer.

- **Example:**

```c
#include <stdio.h>
#include <string.h>
#include "ricemath_verify.h"

static int32_t sink(void *ctx, const uint8_t *bytes, size_t len) {
  (void)ctx;
  fwrite(bytes, 1, len, stdout);
  return 0;
}

int main(void) {
  size_t n;
  int32_t code = rm_verify_write_repr_f64(sink, NULL, 0.1, &n, NULL);
  printf("\ncode %d, %zu bytes\n", (int)code, n);
  return 0;
}
```

Output:

```text
0.1
code 0, 3 bytes
```

- **Method:** It takes the shortest digits that give `x` back and sets the decimal point.

### Other functions

The header has more functions that have no plain-words text yet: `rm_verify_signed_ulp_error`, `rm_verify_max_ulp_error`, `rm_verify_min_abs`, `rm_verify_min_rel`, `rm_verify_growth_fit`, `rm_verify_rel_l1_error`, `rm_verify_l1_norm`, `rm_verify_max_ulp_distance`, the three helpers and the `_f32` forms. Their declarations are in `capi/include/ricemath_verify.h`.

## Errors

Every operation returns a code. `code & 255` is the kind: `RM_VERIFY_OK` 0, `RM_VERIFY_INVALID_INPUT` 1, `RM_VERIFY_NO_VALUE` 2, `RM_VERIFY_FORMAT` 3, `RM_VERIFY_IO` 4, `RM_VERIFY_NULL_POINTER` 5, `RM_VERIFY_PANIC` 6, `RM_VERIFY_UNKNOWN_ERROR` 7. `code >> 8` is the one-based position of the parameter at fault, or 0 when none is named; the zero-based position is `code / 256 - 1`.
`rm_verify_error_kind(code)` gives the kind and `rm_verify_error_kind_name(code)` gives its name as a static string.

The last parameter of each operation is `RmVerifyErrorDetail *detail` (caller-owned or `NULL`). Read these fields:

- `code`: the full code.
- `set`: presence bits `RM_VERIFY_DETAIL_*` for the numbers `expected`, `found`, `index`, `expected_value` and `found_value`.
- `field[32]`: the name of the argument at fault. `reason[128]`: a short explanation.

Unset fields are zero. Success clears every detail field. The texts are zero-terminated UTF-8, shortened at character boundaries when needed. The fixed helpers `rm_verify_error_kind`, `rm_verify_error_kind_name` and `rm_verify_version` have no detail argument.
To correct an error, read the kind and `detail.field`, then change that argument as the section of the function says. No error state is stored.

## Number types

The forms use the plain function's name with an ending:
`rm_verify_<name>_f32`, `rm_verify_<name>_ratio`, or `rm_verify_<name>_i64`.
The list below names the forms that are unavailable and explains why.

The plain form takes `double`. The `_f32` form uses `float` where the existing binding
has a generic real value. Mixed-precision oracle coordinates and the axis of `x_bin`
keep their existing `double` type. For example, `rm_verify_abs_error_f32(1.0f,
1.5f, &out, NULL)` gives `0.5f`.

The `_ratio` form takes `rm_ratio`, with signed `int64_t num` and `den` fields.
A zero denominator is an input error. The index currently marks every available
ratio calculation as rounded, so its real result is `double`, rounded through the
plain function. An exact formula would return `rm_ratio` and fail if the result
cannot fit its fields; no such formula is marked in the current index.
For example, `rm_verify_abs_error_ratio((rm_ratio){1, 1}, (rm_ratio){3, 2}, &out,
NULL)` gives `0.5`.

The `_i64` form takes an `int64_t` for each scalar real input and has the same
outputs as `_ratio`. It is necessary because C changes an `int64_t` to `double`
without a message, including above 2^53. Every `int32_t` fits `_i64` without loss.
For example, `rm_verify_abs_error_i64(4, 5, &out, NULL)` gives `1.0`.
Both integer inputs and integer-valued ratios refuse 2^53 + 1, rather than round
it silently. A fractional ratio is rounded once on input. Error details follow
the plain function, and outputs stay untouched on invalid input.
A finite calculation outside the range of `float` gives a no-value error in
fallible float forms; the existing mixed-precision outputs remain `double`.


```c
#include <stdio.h>
#include "ricemath_verify.h"
int main(void) {
  float single = 0.0f;
  double ratio = 0.0, integer = 0.0;
  if (rm_verify_abs_error_f32(1.0f, 1.5f, &single, NULL) != 0) return 1;
  if (rm_verify_abs_error_ratio((rm_ratio){1, 1}, (rm_ratio){3, 2}, &ratio, NULL) != 0) return 1;
  if (rm_verify_abs_error_i64(4, 5, &integer, NULL) != 0) return 1;
  printf("float %g, ratio %g, integer %g\n", (double)single, ratio, integer);
  return 0;
}
```

Output:

```text
float 0.5, ratio 0.5, integer 1
```

The index defines no ratio or integer forms for `class`, `write_repr_f64`,
`write_summary`, or `write_markdown`. Parsing takes text: `parse_f64` offers
float and double results. Functions without real-number inputs retain their
existing entry points.

These indexed forms have no added C entry point:

- `rm_verify_parse_f64_f32`: use `rm_verify_parse_f32`, the existing float parser.
- `rm_verify_max_ulp_error_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_max_ulp_error_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_x_bin_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_x_bin_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_growth_fit_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_growth_fit_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_check_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_check_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_first_passing_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_first_passing_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_l2_norm_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_l2_norm_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_rel_l2_error_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_rel_l2_error_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_rel_max_error_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_rel_max_error_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_max_abs_error_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_max_abs_error_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_l1_norm_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_l1_norm_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_rel_l1_error_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_rel_l1_error_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_max_ulp_distance_ratio`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.
- `rm_verify_max_ulp_distance_i64`: the present binding uses arrays or structures; converting their real fields needs a new caller-buffer ABI.

- `double` and `float` for the values. `uint64_t` for ULP distances and bounds. `size_t` for lengths, counts, indexes and bins. `int32_t` for codes, tags and flags.
- Null pointers: `detail` may be `NULL`. All other pointers may not be null. A `cases` pointer in a score must not be null, also for 0 cases.
- Memory: the caller owns every buffer. Array inputs are read-only. The library keeps no pointer after the call. Text from `rm_verify_error_kind_name` and `rm_verify_version` is owned by the library and lives for the whole program. A list item (`RmVerifyText`) points into your input text: keep that text alive and unchanged while you use the items.
- Threads: the library stores no state; calls from different threads with different buffers do not interfere.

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

A gate test replays the reference rows through the exported C functions and compares each result with the Rust core.

## Release notes

The newest release is first. Only what a C user can see is listed. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-verify/blob/main/CHANGELOG.md).

### 0.1.2 (2026-12-14)

- The C library is in this repository. It is in no package registry. Build it from a checkout.
- This page has a section for each function.

### 0.1.1 (2026-12-10)

- The version number is 0.1.1 in all packages. The C library is not released as a package.

### 0.1.0 (2026-12-08)

- Rust only. The C library was not part of the release.

## Help

Questions and faults: https://github.com/ricemath/ricemath-verify/issues

## Technical notes

The header `capi/include/ricemath_verify.h` is made by `python3 -I tools/gen_capi.py`; the gate runs it with `--check`. Do not edit it by hand.

### All functions

| C function | Arguments | Outputs | Rust function |
|---|---|---|---|
| `rm_verify_class` | `T x` | `int32_t` class tag 0..8 | `metric::class` |
| `rm_verify_class_match` | `T expected, got` | `int32_t` 0 or 1 | `metric::class_match` |
| `rm_verify_abs_error` | `T expected, got` | `T` | `metric::abs_error` |
| `rm_verify_rel_error` | `T expected, got` | `T` | `metric::rel_error` |
| `rm_verify_ulp_distance` | `T a, b` | `uint64_t`, `int32_t present` | `ulp::ulp_distance` |
| `rm_verify_ulp_size` | `T x` | `T` | `ulp::ulp_size` |
| `rm_verify_parse_f64`, `rm_verify_parse_f32` | UTF-8 `text, len` | `double` or `float` | `field::parse_f64`, `field::parse_f32` |
| `rm_verify_parse_expect` | UTF-8 `text, len` | `RmVerifyExpect` tag, borrowed name, line | `field::parse_expect` |
| `rm_verify_list` | UTF-8 `text, len`, Unicode scalar `separator`, slice buffer and capacity | borrowed `RmVerifyText` slices, written count | `field::list` |
| `rm_verify_write_repr_f64`, `rm_verify_write_repr_f32` | writer, context, `T x` | callback bytes, written count | `field::write_repr_f64`, `field::write_repr_f32` |
| `rm_verify_x_bin` | axis pointer, `bins`, `double x` | `RmVerifyXBin` tag and index | `histogram::x_bin` |
| `rm_verify_error_bin` | `bins`, `uint64_t ulps`, `int32_t present` | bin index | `histogram::error_bin` |
| `rm_verify_abs_error_batch` | `expected, got` slices with lengths, `output` slice | `output` filled; first invalid index in `detail` | `batch::abs_error_batch` |
| `rm_verify_rel_error_batch` | `expected, got` slices with lengths, `output` slice | `output` filled; first invalid index in `detail` | `batch::rel_error_batch` |
| `rm_verify_ulp_error_batch` | `oracle, got` slices with lengths, `output` slice | `output` filled; first invalid index in `detail` | `batch::ulp_error_batch` |
| `rm_verify_signed_ulp_error_batch` | `oracle, got` slices with lengths, `output` slice | `output` filled; first invalid index in `detail` | `batch::signed_ulp_error_batch` |
| `rm_verify_ulp_size_batch` | `x` slice with length, `output` slice | `output` filled; first invalid index in `detail` | `batch::ulp_size_batch` |
| `rm_verify_ulp_error` | `double oracle`, `T got` | `double` | `fractional::ulp_error` |
| `rm_verify_signed_ulp_error` | `double oracle`, `T got` | `double` | `fractional::signed_ulp_error` |
| `rm_verify_max_ulp_error` | `double *oracle, oracle_len`, `T *got, got_len` | `RmVerifyUlpMaximum` | `fractional::max_ulp_error` |
| `rm_verify_parse_table` | UTF-8 `text, len` | `RmVerifyTable` counts | `table::parse_table` |
| `rm_verify_read_file` | UTF-8 `path, len`, `buffer, capacity` | buffer bytes, `size_t` byte count | `table::read_file` |
| `rm_verify_check` | tolerance pointer, `T expected, got` | `int32_t` 0 or 1 | `tolerance::check` |
| `rm_verify_first_passing` | tolerance array `tiers, len`, `T expected, got` | `RmVerifyTier` | `tolerance::first_passing` |
| `rm_verify_min_abs` | `T expected, got` | `T` | `tolerance::min_abs` |
| `rm_verify_min_rel` | `T expected, got` | `T` | `tolerance::min_rel` |
| `rm_verify_growth_fit` | `T *sizes, sizes_len`, `T *errors, errors_len` | `RmVerifyGrowth` | `score::growth_fit` |
| `rm_verify_write_summary` | writer, context, score pointer | callback bytes, `size_t` byte count | `score::write_summary` |
| `rm_verify_write_markdown` | writer, context, UTF-8 `title, title_len`, score pointer | callback bytes, `size_t` byte count | `report::write_markdown` |
| `rm_verify_l2_norm` | `T *x, len` | `T` | `vector::l2_norm` |
| `rm_verify_l1_norm` | `T *x, len` | `T` | `vector::l1_norm` |
| `rm_verify_rel_l2_error` | `T *expected, expected_len`, `T *got, got_len` | `T` | `vector::rel_l2_error` |
| `rm_verify_rel_max_error` | `T *expected, expected_len`, `T *got, got_len` | `T` | `vector::rel_max_error` |
| `rm_verify_max_abs_error` | `T *expected, expected_len`, `T *got, got_len` | `RmVerifyAbsMaximum` | `vector::max_abs_error` |
| `rm_verify_rel_l1_error` | `T *expected, expected_len`, `T *got, got_len` | `T` | `vector::rel_l1_error` |
| `rm_verify_max_ulp_distance` | `T *expected, expected_len`, `T *got, got_len` | `RmVerifyDistanceMaximum` | `vector::max_ulp_distance` |
| `rm_verify_error_kind` | `int32_t code` | return: low-byte kind | C boundary helper |
| `rm_verify_error_kind_name` | `int32_t code` | return: static `const char *` | C boundary helper |
| `rm_verify_version` | none | return: static `const char *` | `VERSION` |

`parse_f32` already had its C export and is retained. The histogram aliases use the same
core types: double precision coordinates and endpoints, and integer ULP distances.
`present == 0` means no distance; any other value supplies the distance. List buffers hold
borrowed UTF-8 slices; keep input text alive and unchanged while using them. Capacity failures
leave both the slice buffer and count unchanged. No text terminator is added.

`merge_histograms`, `histogram_total` and `error_quantile` are exported for a fixed histogram of 4
input bins and 8 error bins: the caller gives a case list (`RmVerifyHistCase`) and the library builds
the histogram, so no Rust layout crosses the C boundary. See their sections above.

Array inputs are read-only. Text returned by the two string helpers remains library-owned. Writer
callbacks return 0 on success; a failed callback can leave a written prefix. File reads write bytes
without a terminator; insufficient capacity leaves the buffer and output count unchanged.

### Full example

The program `capi/examples/example.c` prints the lines below. The gate builds it against the static and the shared library and compares the output with the block.

<!-- expected output of capi/examples/example.c -->
```text
abs_error(1, 1.25) = 0.25
ulp_distance(1, 1 + eps) = 1 present 1
l2_norm({3, 4}) = 5
parse_f64("2.5") = 2.5
rel_error_f32(1, 1.1) = 0.1
parse_f64("2.5x") code 257 kind 1 (invalid_input)
position 0 field "text" reason "invalid f64 text"
max_abs_error with 2 and 3 values: code 769 kind invalid_input position 2 field "got"
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
