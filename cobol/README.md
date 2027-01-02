# ricemath-verify for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

This library measures how far your computed numbers are from the right numbers.
It gives errors in ULPs, absolute errors and relative errors, checks tolerances, and writes reports.
You use it from GnuCOBOL 3 or later, on 64-bit x86-64 or ARM64 systems.
COBOL calls the C library of ricemath-verify with `CALL`.

## Install

1. Install GnuCOBOL 3 or later and Rust.
2. Get the source: <https://github.com/ricemath/ricemath-verify>
3. Build the C library: `cargo build --release -p ricemath-verify-capi`
4. Build your program with the copybooks in `cobol/copy`:

```sh
cobc -x -free -fstatic-call -I cobol/copy -o example cobol/examples/example.cob \
  target/release/libricemath_verify_capi.a -ldl -lpthread -lm
```

The source folder is <https://github.com/ricemath/ricemath-verify/tree/main/cobol>

## Example

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. example.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "ricemath-status.cpy".
COPY "ricemath-types.cpy".
01 expected-values.
   05 expected-value    COMP-2 OCCURS 3.
01 got-values.
   05 got-value         COMP-2 OCCURS 3.
01 n                    BINARY-C-LONG UNSIGNED VALUE 3.
01 short-n              BINARY-C-LONG UNSIGNED VALUE 2.
01 result               COMP-2.
01 status-code          BINARY-LONG.
01 shown                PIC -9.999999.
01 argument-name        PIC X(32).
PROCEDURE DIVISION.
  MOVE 1 TO expected-value(1) got-value(1)
  MOVE 2 TO expected-value(2) got-value(2)
  MOVE 4 TO expected-value(3)
  MOVE 3 TO got-value(3)
  CALL "rm_verify_rel_max_error" USING
      BY REFERENCE expected-value(1) BY VALUE n
      BY REFERENCE got-value(1) BY VALUE n
      BY REFERENCE result RM-ERROR-DETAIL
      RETURNING status-code
  MOVE result TO shown
  DISPLAY "relative max error: " shown

*> Two lists of different length are rejected. The program goes on.
  CALL "rm_verify_rel_max_error" USING
      BY REFERENCE expected-value(1) BY VALUE n
      BY REFERENCE got-value(1) BY VALUE short-n
      BY REFERENCE result RM-ERROR-DETAIL
      RETURNING status-code
  IF status-code NOT = RM-VERIFY-OK
    MOVE SPACES TO argument-name
    UNSTRING RM-DETAIL-FIELD DELIMITED BY X"00" INTO argument-name
    IF FUNCTION MOD(status-code, 256) = RM-VERIFY-INVALID-INPUT
      DISPLAY "invalid input, argument: " FUNCTION TRIM(argument-name)
    END-IF
  END-IF
  MOVE 0 TO RETURN-CODE
  STOP RUN.
```

It prints:

<!-- expected output of cobol/examples/example.cob -->
```text
relative max error:  0.250000
invalid input, argument: got
```

## How to pass numbers

| C type | COBOL type | How to pass |
|---|---|---|
| `double` | `COMP-2` | `BY VALUE` |
| `float` | `RM-F32-PASS-A` or `-B` from `ricemath-float.cpy` | `BY VALUE` |
| `int32_t` | `BINARY-LONG` | `BY VALUE` |
| `uint32_t` | `BINARY-LONG UNSIGNED` | `BY VALUE` |
| `uint64_t` | `BINARY-DOUBLE UNSIGNED` | `BY VALUE` |
| `size_t` | `BINARY-C-LONG UNSIGNED` | `BY VALUE` |
| any pointer | the item or the struct | `BY REFERENCE` |

Do not pass a `COMP-1` item `BY VALUE`. GnuCOBOL sends it as a `double`, and the result is wrong.
Move your number to `RM-F32-A` and pass `RM-F32-PASS-A`.
For an array, pass its first item `BY REFERENCE`, then the number of items `BY VALUE`.
The structs are in `ricemath-types.cpy`. The codes are in `ricemath-status.cpy`.

## Functions that take a callback

`rm_verify_write_summary`, `rm_verify_write_markdown`, `rm_verify_write_repr_f64` and
`rm_verify_write_repr_f32` (and the `_f32` forms) send text to a COBOL program of yours.
Set a `PROCEDURE-POINTER` with `SET writer-pointer TO ENTRY "my-writer"`.
Your program has `PROCEDURE DIVISION USING context chunk BY VALUE chunk-length`.
It moves 0 to `RETURN-CODE` for success.

Every function of the C library can be called from COBOL.

## Read an error

Each function returns a status. 0 means success.
`FUNCTION MOD(status-code, 256)` is the kind of the error, for example `RM-VERIFY-INVALID-INPUT`.
`RM-DETAIL-FIELD` holds the name of the wrong argument and `RM-DETAIL-REASON` says why.
Both texts end at the first zero byte. Your program does not stop when input is rejected.

## Functions

Units: errors in ULPs count steps between floats. Absolute errors have the units of your numbers.
Relative errors have no unit. Lengths count items, and text lengths count bytes.
In the texts below, `f64` is a `COMP-2` number and `f32` is a `COMP-1` number.
`None` means that there is no result: the "present" item is 0.

### ulp_distance

**In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

**Inputs:** `a` and `b`: two floats of the same type (`f32` or `f64`). Any value is allowed, also NaN and infinity.

**Result:** the number of floats between `a` and `b`, as a whole number from 0 up. No result (`None`) when a value is NaN, or when exactly one value is infinite, or when the two infinities have opposite signs. The values +0 and -0 count as the same number.

**It fails when:** it never fails. It gives no result in the cases above.

**COBOL names:** `rm_verify_ulp_distance`, `rm_verify_ulp_distance_f32`

```cobol
CALL "rm_verify_ulp_distance" USING
    BY VALUE a
    b
    BY REFERENCE out
    present
    RM-ERROR-DETAIL
    RETURNING status-code
```

With `float` numbers:

```cobol
CALL "rm_verify_ulp_distance_f32" USING
    BY VALUE RM-F32-PASS-a
    RM-F32-PASS-b
    BY REFERENCE out
    present
    RM-ERROR-DETAIL
    RETURNING status-code
```

### ulp_size

**In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

**Inputs:** `x`: a float of type `f32` or `f64`. It must be finite (not NaN, not infinity). The sign does not change the result.

**Result:** the distance from `|x|` to the next larger float, in the type of `x`. At 0 it is the smallest positive float.

**It fails when:** `x` is NaN or infinite (`InvalidInput`, name `x`).

**COBOL names:** `rm_verify_ulp_size`, `rm_verify_ulp_size_f32`

```cobol
CALL "rm_verify_ulp_size" USING
    BY VALUE x
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

With `float` numbers:

```cobol
CALL "rm_verify_ulp_size_f32" USING
    BY VALUE RM-F32-PASS-x
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### ulp_error

**In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

**Inputs:** `oracle`: the exact answer, as `f64`. It must be finite and not larger than the largest value of the type of `got`. `got`: the result to check, `f32` or `f64`. It must be finite.

**Result:** `|got - oracle|` divided by the size of one step of the type at `|oracle|`, as `f64`.

**It fails when:** `oracle` is NaN, infinite or too large for the type (`InvalidInput`, name `oracle`). `got` is NaN or infinite (`InvalidInput`, name `got`). The result is too large for `f64` (`NoValue`).

**COBOL names:** `rm_verify_ulp_error`, `rm_verify_ulp_error_f32`

```cobol
CALL "rm_verify_ulp_error" USING
    BY VALUE oracle
    got
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

With `float` numbers:

```cobol
CALL "rm_verify_ulp_error_f32" USING
    BY VALUE oracle
    RM-F32-PASS-got
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### class

**In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

**Inputs:** `x`: a float of type `f32` or `f64`. Any value is allowed.

**Result:** one of `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`.

**It fails when:** it never fails.

**COBOL names:** `rm_verify_class`, `rm_verify_class_f32`

```cobol
CALL "rm_verify_class" USING
    BY VALUE x
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

With `float` numbers:

```cobol
CALL "rm_verify_class_f32" USING
    BY VALUE RM-F32-PASS-x
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### class_match

**In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

**Inputs:** `expected` and `got`: two floats of the same type. Any value is allowed.

**Result:** `true` or `false`. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.

**It fails when:** it never fails.

**COBOL names:** `rm_verify_class_match`, `rm_verify_class_match_f32`

```cobol
CALL "rm_verify_class_match" USING
    BY VALUE expected
    got
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

With `float` numbers:

```cobol
CALL "rm_verify_class_match_f32" USING
    BY VALUE RM-F32-PASS-expected
    RM-F32-PASS-got
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### abs_error

**In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

**Inputs:** `expected` and `got`: two finite floats of the same type.

**Result:** `|got - expected|`, in the same type, rounded once.

**It fails when:** `expected` or `got` is NaN or infinite (`InvalidInput`, name `expected` or `got`). The error is larger than the largest finite float (`NoValue`).

**COBOL names:** `rm_verify_abs_error`, `rm_verify_abs_error_f32`

```cobol
CALL "rm_verify_abs_error" USING
    BY VALUE expected
    got
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

With `float` numbers:

```cobol
CALL "rm_verify_abs_error_f32" USING
    BY VALUE RM-F32-PASS-expected
    RM-F32-PASS-got
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### rel_error

**In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

**Inputs:** `expected` and `got`: two finite floats of the same type. `expected` must not be 0.

**Result:** `|got - expected| / |expected|`, in the same type.

**It fails when:** a value is NaN or infinite (`InvalidInput`, name `expected` or `got`). `expected` is 0 (`InvalidInput`, name `expected`). The result is too large (`NoValue`).

**COBOL names:** `rm_verify_rel_error`, `rm_verify_rel_error_f32`

```cobol
CALL "rm_verify_rel_error" USING
    BY VALUE expected
    got
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

With `float` numbers:

```cobol
CALL "rm_verify_rel_error_f32" USING
    BY VALUE RM-F32-PASS-expected
    RM-F32-PASS-got
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### check

**In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

**Inputs:** `tolerance`: a `Tolerance`. `expected` and `got`: two floats of the same type. NaN and infinity are allowed.

**Result:** `true` when the case passes, else `false`. When a value is NaN or infinite, the answer is the result of `class_match`.

**It fails when:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`InvalidInput`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`InvalidInput`, name `expected`).

**COBOL names:** `rm_verify_check`, `rm_verify_check_f32`

```cobol
CALL "rm_verify_check" USING
    BY REFERENCE tolerance
    BY VALUE expected
    got
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

With `float` numbers:

```cobol
CALL "rm_verify_check_f32" USING
    BY REFERENCE tolerance
    BY VALUE RM-F32-PASS-expected
    RM-F32-PASS-got
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### first_passing

**In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

**Inputs:** `tiers`: a list of tolerances that is not empty. `expected` and `got`: two floats of the same type.

**Result:** the position of the first tier that passes (the first tier is 0), or `None` when no tier passes.

**It fails when:** the list is empty (`InvalidInput`, name `tiers`). A tier fails in `check`. The first such error is returned at once.

**COBOL names:** `rm_verify_first_passing`, `rm_verify_first_passing_f32`

```cobol
CALL "rm_verify_first_passing" USING
    BY REFERENCE tiers
    BY VALUE len
    expected
    got
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

With `float` numbers:

```cobol
CALL "rm_verify_first_passing_f32" USING
    BY REFERENCE tiers
    BY VALUE len
    RM-F32-PASS-expected
    RM-F32-PASS-got
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### l2_norm

**In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

**Inputs:** `x`: a list of floats that is not empty. Each value must be finite. For a complex list, give the real and imaginary parts one after the other.

**Result:** the square root of the sum of the squares of the values, in the type of the list.

**It fails when:** the list is empty, or a value is NaN or infinite (`InvalidInput`, name `x`). The norm is too large for the type (`NoValue`).

**COBOL names:** `rm_verify_l2_norm`, `rm_verify_l2_norm_f32`

```cobol
CALL "rm_verify_l2_norm" USING
    BY REFERENCE x
    BY VALUE len
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

With `float` numbers:

```cobol
CALL "rm_verify_l2_norm_f32" USING
    BY REFERENCE x
    BY VALUE len
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### rel_l2_error

**In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the l2 norm of `got - expected` divided by the l2 norm of `expected`.

**It fails when:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A norm or the quotient is too large (`NoValue`).

**COBOL names:** `rm_verify_rel_l2_error`, `rm_verify_rel_l2_error_f32`

```cobol
CALL "rm_verify_rel_l2_error" USING
    BY REFERENCE expected
    BY VALUE expected-len
    BY REFERENCE got
    BY VALUE got-len
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

With `float` numbers:

```cobol
CALL "rm_verify_rel_l2_error_f32" USING
    BY REFERENCE expected
    BY VALUE expected-len
    BY REFERENCE got
    BY VALUE got-len
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### rel_max_error

**In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the largest `|got_i - expected_i|` divided by the largest `|expected_i|`.

**It fails when:** the same input rules fail as for `rel_l2_error` (`InvalidInput`). A difference or the quotient is too large (`NoValue`).

**COBOL names:** `rm_verify_rel_max_error`, `rm_verify_rel_max_error_f32`

```cobol
CALL "rm_verify_rel_max_error" USING
    BY REFERENCE expected
    BY VALUE expected-len
    BY REFERENCE got
    BY VALUE got-len
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

With `float` numbers:

```cobol
CALL "rm_verify_rel_max_error_f32" USING
    BY REFERENCE expected
    BY VALUE expected-len
    BY REFERENCE got
    BY VALUE got-len
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### max_abs_error

**In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

**Inputs:** `expected`: the right values, finite and not empty. They may all be 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** a pair: the largest `|got_i - expected_i|` and the first position (from 0) where it occurs.

**It fails when:** `expected` is empty or not finite, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A difference is too large (`NoValue`).

**COBOL names:** `rm_verify_max_abs_error`, `rm_verify_max_abs_error_f32`

```cobol
CALL "rm_verify_max_abs_error" USING
    BY REFERENCE expected
    BY VALUE expected-len
    BY REFERENCE got
    BY VALUE got-len
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### x_bin

**In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

**Inputs:** `axis`: `Linear { lo, hi }` or `Log10 { lo, hi }`. `lo` and `hi` are finite, and `hi` is larger than `lo`. For `Linear`, `hi - lo` is finite. For `Log10`, `lo` is larger than 0. `bins`: the number of groups, from 1 to 65536. `x`: the input value, any `f64`.

**Result:** `Bin(i)` with `i` from 0 to `bins - 1`, or `Under` (below `lo`), `Over` (above `hi`) or `Nan`. The value `hi` goes in the last bin.

**It fails when:** `lo`, `hi` or `bins` is outside its range (`InvalidInput`, name `lo`, `hi` or `bins`).

**COBOL names:** `rm_verify_x_bin`, `rm_verify_x_bin_f32`

```cobol
CALL "rm_verify_x_bin" USING
    BY REFERENCE axis
    BY VALUE bins
    x
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### error_bin

**In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

**Inputs:** `bins`: the number of groups, from 3 to 66. `ulps`: the ULP distance, a whole number, or `None` when there is no distance.

**Result:** the group number from 0 to `bins - 1`. A distance of 0 goes in group 0. A distance of 1 goes in group 1, a distance of 2 or 3 in group 2, and so on. Large distances go in group `bins - 2`. `None` goes in group `bins - 1`.

**It fails when:** `bins` is below 3 or above 66 (`InvalidInput`, name `bins`).

**COBOL names:** `rm_verify_error_bin`, `rm_verify_error_bin_f32`

```cobol
CALL "rm_verify_error_bin" USING
    BY VALUE bins
    ulps
    present
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### write_summary

**In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

**Inputs:** `w`: where to write the text (anything that takes text). `score`: the score to write.

**Result:** the line has the counts, the worst errors and the histogram, with `;` between the parts.

**It fails when:** the writer `w` gives an error.

**COBOL names:** `rm_verify_write_summary`, `rm_verify_write_summary_f32`

```cobol
CALL "rm_verify_write_summary" USING
    BY VALUE writer-pointer
    BY REFERENCE ctx
    score
    out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### write_markdown

**In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

**Inputs:** `w`: where to write the text. `title`: the name of the table. `score`: the score to write.

**Result:** a Markdown table with the cases, the passes of each tier, the fails, the worst errors and the histogram.

**It fails when:** the writer `w` gives an error.

**COBOL names:** `rm_verify_write_markdown`, `rm_verify_write_markdown_f32`

```cobol
CALL "rm_verify_write_markdown" USING
    BY VALUE writer-pointer
    BY REFERENCE ctx
    title
    BY VALUE title-len
    BY REFERENCE score
    out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### parse_table

**In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

**Inputs:** `text`: the text of the table. Lines that start with `#` at the top are the header. The next line names the columns. The names must not be empty or repeated. Each later line is a record with the same number of fields. A `#` line after the column line is a comment.

**Result:** a `Table` that points into `text`. It gives the header lines, the columns and the records.

**It fails when:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`Format`, with the line number).

**COBOL names:** `rm_verify_parse_table`, `rm_verify_parse_table_f32`

```cobol
CALL "rm_verify_parse_table" USING
    BY REFERENCE text
    BY VALUE len
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### read_file

**In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

**Inputs:** `path`: the path of the file. The file must be UTF-8 text.

**Result:** the text of the file.

**It fails when:** the file cannot be read or is not UTF-8 text (`Io`).

**COBOL names:** `rm_verify_read_file`, `rm_verify_read_file_f32`

```cobol
CALL "rm_verify_read_file" USING
    BY REFERENCE path
    BY VALUE len
    BY REFERENCE buffer
    BY VALUE capacity
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### parse_f64

**In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

**Inputs:** `text`: a number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. Upper and lower case are both allowed.

**Result:** the nearest `f64` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

**COBOL names:** `rm_verify_parse_f64`

```cobol
CALL "rm_verify_parse_f64" USING
    BY REFERENCE text
    BY VALUE len
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### parse_f32

**In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

**Inputs:** `text`: a number in the same forms as for `parse_f64`.

**Result:** the nearest `f32` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

**COBOL names:** `rm_verify_parse_f32`

```cobol
CALL "rm_verify_parse_f32" USING
    BY REFERENCE text
    BY VALUE len
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

With `float` numbers:

```cobol
CALL "rm_verify_parse_f32" USING
    BY REFERENCE text
    BY VALUE len
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### parse_expect

**In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

**Inputs:** `text`: one of `-` (no error), `NoValue`, `Io`, `InvalidInput:<name>` (the name has letters, digits and `_`) or `Format:<line>` (a whole number without a leading 0).

**Result:** the matching `Expect` value.

**It fails when:** the text is none of these forms (`InvalidInput`, name `text`).

**COBOL names:** `rm_verify_parse_expect`, `rm_verify_parse_expect_f32`

```cobol
CALL "rm_verify_parse_expect" USING
    BY REFERENCE text
    BY VALUE len
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### list

**In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

**Inputs:** `text`: the items with a separator between them. The text `-` is the empty list. `separator`: the character `,` or `;`.

**Result:** the items, one by one, as text.

**It fails when:** `separator` is not `,` or `;` (`InvalidInput`, name `separator`). An item is empty (`InvalidInput`, name `text`).

**COBOL names:** `rm_verify_list`, `rm_verify_list_f32`

```cobol
CALL "rm_verify_list" USING
    BY REFERENCE text
    BY VALUE len
    separator
    BY REFERENCE buffer
    BY VALUE capacity
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

### write_repr_f64

**In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

**Inputs:** `w`: where to write the text. `x`: any `f64`.

**Result:** text in the form of Python `repr`, for example `0.1`, `100.0`, `1e-05`, `nan` or `-inf`.

**It fails when:** the writer `w` gives an error.

**COBOL names:** `rm_verify_write_repr_f64`

```cobol
CALL "rm_verify_write_repr_f64" USING
    BY VALUE writer-pointer
    BY REFERENCE ctx
    BY VALUE x
    BY REFERENCE out
    RM-ERROR-DETAIL
    RETURNING status-code
```

Not in this language: none

### merge_histograms

**In plain words:** Joins the counts of two lists of cases on the same axis. Use it to add the results of two test runs.

**Inputs:** `RM-AXIS` and a list of `RM-HIST-CASES` for each side (`x`, ULP distance, present flag). The histogram has 4 input bins and 8 error bins.

**Result:** 35 counts in `RM-HIST-OUT` (32 cells row by row, then under, over and NaN).

**It fails when:** an axis or a case is not valid (`InvalidInput`).

**COBOL names:** `rm_verify_merge_histograms`, `rm_verify_merge_histograms_f32`

```cobol
CALL "rm_verify_merge_histograms" USING
    BY REFERENCE RM-AXIS
    BY REFERENCE RM-HIST-CASES BY VALUE len
    BY REFERENCE RM-AXIS
    BY REFERENCE RM-HIST-CASES BY VALUE len
    BY REFERENCE RM-HIST-OUT RM-ERROR-DETAIL
    RETURNING status-code
```

### histogram_total

**In plain words:** Tells you how many cases a list of cases holds in all.

**Inputs:** `RM-AXIS` and `RM-HIST-CASES` with `len` cases.

**Result:** the count, as `BINARY-DOUBLE UNSIGNED`.

**It fails when:** an axis or a case is not valid (`InvalidInput`).

**COBOL names:** `rm_verify_histogram_total`, `rm_verify_histogram_total_f32`

```cobol
CALL "rm_verify_histogram_total" USING
    BY REFERENCE RM-AXIS
    BY REFERENCE RM-HIST-CASES BY VALUE len
    BY REFERENCE total RM-ERROR-DETAIL
    RETURNING status-code
```

### error_quantile

**In plain words:** Finds the error size below which a part of the cases lie.

**Inputs:** `RM-AXIS`, `RM-HIST-CASES` with `len` cases, and a part `num` / `den`. `den` is more than 0 and `num` is not more than `den`.

**Result:** `RM-TIER`: the error size and a flag for "has a value".

**It fails when:** `den` is 0 or the part is more than 1 (`InvalidInput`).

**COBOL names:** `rm_verify_error_quantile`, `rm_verify_error_quantile_f32`

```cobol
CALL "rm_verify_error_quantile" USING
    BY REFERENCE RM-AXIS
    BY REFERENCE RM-HIST-CASES BY VALUE len num den
    BY REFERENCE RM-TIER RM-ERROR-DETAIL
    RETURNING status-code
```

The COBOL replay (`cobol/tests/replay.cob`) replays every row of `tests/data/histogram_merge.tsv` through `rm_verify_merge_histograms`, `rm_verify_histogram_total` and `rm_verify_error_quantile` (and their `_f32` twins), and `cobol/tests/checks.cob` also checks counts and rejected input.

Pass each array by reference to its first entry and each length as `BINARY-C-LONG UNSIGNED` by value. Scalar `out` items below are `COMP-2`; `status-code` is `BINARY-LONG`. The named result records are in `ricemath-types.cpy`.

### signed_ulp_error

**In plain words:** Tells you how far a result lies above or below a trusted value, measured against the spacing of stored numbers near that value. Use it when checking whether a calculation tends to give answers that are too high or too low.

**Inputs:** `oracle` and `got`: finite `COMP-2` numbers.

**Result:** `(got - oracle) / u`, where `u` is the step size at `|oracle|`, as `COMP-2`. A positive value means that `got` is above `oracle`.

**It fails when:** An input is not finite (`InvalidInput`, name `oracle` or `got`), or the difference or result is not finite (`NoValue`).

**COBOL name:** `rm_verify_signed_ulp_error`

```cobol
CALL "rm_verify_signed_ulp_error" USING
    BY VALUE oracle got
    BY REFERENCE out RM-ERROR-DETAIL
    RETURNING status-code
```

### max_ulp_error

**In plain words:** Finds the largest error in a list and its first position, measured against the spacing of stored numbers near each trusted value. Fractions of that spacing count too. Use it to locate the worst result in a calculation report.

**Inputs:** `oracle` and `got`: arrays of finite `COMP-2` values. `oracle-len` is positive and `got-len` equals it.

**Result:** `RM-ULP-MAXIMUM`: `RM-ULPMAX-VALUE` is the largest fractional ULP error and `RM-ULPMAX-INDEX` is its first position, counted from 0.

**It fails when:** The oracle is empty or an entry is not finite (`InvalidInput`, name `oracle` or `got`), the lengths differ (`InvalidInput`, name `got`), or an entry gives `NoValue` as in `ulp_error`.

**COBOL name:** `rm_verify_max_ulp_error`

```cobol
CALL "rm_verify_max_ulp_error" USING
    BY REFERENCE oracle(1) BY VALUE oracle-len
    BY REFERENCE got(1) BY VALUE got-len
    BY REFERENCE RM-ULP-MAXIMUM RM-ERROR-DETAIL
    RETURNING status-code
```

### min_abs

**In plain words:** Finds the smallest allowed difference that lets a result pass a check against a trusted value. Use it when setting an error limit in the same units as a measurement.

**Inputs:** `expected` and `got`: finite `COMP-2` numbers.

**Result:** The smallest finite absolute bound that passes `check` with the relative bound set to 0, as `COMP-2`. It has the units of the input.

**It fails when:** An input is not finite (`InvalidInput`, name `expected` or `got`), or no finite bound passes (`NoValue`).

**COBOL name:** `rm_verify_min_abs`

```cobol
CALL "rm_verify_min_abs" USING
    BY VALUE expected got
    BY REFERENCE out RM-ERROR-DETAIL
    RETURNING status-code
```

### min_rel

**In plain words:** Finds the smallest allowed difference relative to a trusted value that lets a result pass a check. Use it when setting an error limit for measurements of different sizes; the trusted value must not be zero.

**Inputs:** `expected` and `got`: finite `COMP-2` numbers; `expected` must be nonzero.

**Result:** The smallest finite relative bound that passes `check` with the absolute bound set to 0, as `COMP-2`. It has no unit.

**It fails when:** An input is not finite or `expected` is 0 (`InvalidInput`, name `expected` or `got`), the difference is not finite, or no finite bound passes (`NoValue`).

**COBOL name:** `rm_verify_min_rel`

```cobol
CALL "rm_verify_min_rel" USING
    BY VALUE expected got
    BY REFERENCE out RM-ERROR-DETAIL
    RETURNING status-code
```

### l1_norm

**In plain words:** Gives you the total size of a list by adding the size of each entry without its sign. Use it when summarizing changes in a worksheet without letting increases and decreases cancel each other.

**Inputs:** `x`: a nonempty array of finite `COMP-2` values; `len` counts entries.

**Result:** The sum of the absolute values in array order, as `COMP-2`, with the units of the input.

**It fails when:** `x` is empty or contains a nonfinite entry (`InvalidInput`, name `x`), or the sum is not finite (`NoValue`).

**COBOL name:** `rm_verify_l1_norm`

```cobol
CALL "rm_verify_l1_norm" USING
    BY REFERENCE x(1) BY VALUE len
    BY REFERENCE out RM-ERROR-DETAIL
    RETURNING status-code
```

### rel_l1_error

**In plain words:** Tells you the total size of the differences between two lists relative to the total size of the trusted list, ignoring signs in both totals. Use it when comparing a worksheet of calculated results with trusted results.

**Inputs:** `expected` and `got`: arrays of finite `COMP-2` values with equal lengths. `expected` is nonempty and not all 0.

**Result:** The sum of absolute rounded differences divided by the sum of absolute expected values, as `COMP-2`. It has no unit.

**It fails when:** `expected` is empty, nonfinite or all 0, or `got` has another length or a nonfinite entry (`InvalidInput`, name `expected` or `got`). A difference, sum or quotient is not finite (`NoValue`).

**COBOL name:** `rm_verify_rel_l1_error`

```cobol
CALL "rm_verify_rel_l1_error" USING
    BY REFERENCE expected(1) BY VALUE expected-len
    BY REFERENCE got(1) BY VALUE got-len
    BY REFERENCE out RM-ERROR-DETAIL
    RETURNING status-code
```

### max_ulp_distance

**In plain words:** Counts the largest gap between matching entries in two lists in whole steps between stored numbers, and gives its first position. Use it to find which calculation result is furthest from its trusted result by this count.

**Inputs:** `expected` and `got`: arrays of finite `COMP-2` values with equal lengths; `expected` is nonempty.

**Result:** `RM-DISTANCE-MAXIMUM`: `RM-DISTMAX-VALUE` is the largest whole ULP distance, a `BINARY-DOUBLE UNSIGNED`; `RM-DISTMAX-INDEX` is its first position, counted from 0. Signed zeros have distance 0.

**It fails when:** An array is empty, the lengths differ, or an entry is not finite (`InvalidInput`, name `expected` or `got`). A pair without a distance gives `NoValue`.

**COBOL name:** `rm_verify_max_ulp_distance`

```cobol
CALL "rm_verify_max_ulp_distance" USING
    BY REFERENCE expected(1) BY VALUE expected-len
    BY REFERENCE got(1) BY VALUE got-len
    BY REFERENCE RM-DISTANCE-MAXIMUM RM-ERROR-DETAIL
    RETURNING status-code
```

### growth_fit

**In plain words:** Estimates how calculation errors change as the amount of work grows. Use it when comparing errors from calculations on shorter and longer lists.

**Inputs:** `sizes` and `errors`: arrays of positive finite `COMP-2` values with equal lengths of at least two. The sizes must not all be equal.

**Result:** `RM-GROWTH`: `RM-GROWTH-EXPONENT` and `RM-GROWTH-INTERCEPT`, the slope and intercept of the least-squares fit of `log2(errors)` against `log2(sizes)`. Both are `COMP-2`.

**It fails when:** The input rules fail (`InvalidInput`, name `sizes` or `errors`), or a fit result is not finite (`NoValue`).

**COBOL name:** `rm_verify_growth_fit`

```cobol
CALL "rm_verify_growth_fit" USING
    BY REFERENCE sizes(1) BY VALUE sizes-len
    BY REFERENCE errors(1) BY VALUE errors-len
    BY REFERENCE RM-GROWTH RM-ERROR-DETAIL
    RETURNING status-code
```

### Other calls

`rm_verify_version` returns a pointer to the version text.
`rm_verify_error_kind` returns the kind of a status.
`rm_verify_error_kind_name` returns a pointer to the name of the kind.
Each of these texts ends at a zero byte.

## Release notes

- First COBOL release: copybooks for the C library and an example.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
