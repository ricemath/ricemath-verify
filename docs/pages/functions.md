# ricemath-verify

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-verify/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md)

## In plain words

`ricemath-verify` is a small library that tells you how far a computer's answer is from the right answer. It also tells you if that error is small enough for your purpose.

### What you can do with it

- Count the steps between two numbers with [`ulp_distance`](#ulp_distance).
- Measure an error as a share of the answer with [`rel_error`](#rel_error), or as a plain distance with [`abs_error`](#abs_error).
- Say how much error you accept with [`Tolerance::abs_rel`](#toleranceabs_rel) or [`Tolerance::ulps`](#toleranceulps).
- Decide pass or fail for one case with [`check`](#check).
- Grade a result as strict, normal or loose with [`first_passing`](#first_passing).
- Compare two lists of numbers with [`rel_l2_error`](#rel_l2_error).
- Count passes and fails over many cases with [`Score::new`](#scorenew) and [`Score::add`](#scoreadd).
- Load test cases from a table of text with [`parse_table`](#parse_table).

### Who uses it

- Test writers who check a library that computes square roots or a [Fourier transform](https://en.wikipedia.org/wiki/Fourier_transform), and need a clear pass or fail.
- Scientists who move a program to a new computer, and need to know if the answers changed.
- Library authors who publish a limit of error, and need a way to show that it holds.
- Reviewers who read a test report, and need counts of passes, fails and worst errors.

### Main topics

- [Floating-point arithmetic](https://en.wikipedia.org/wiki/Floating-point_arithmetic): a computer keeps only a limited number of digits, so an answer is often a little wrong. The sections [Numbers and ULPs](#numbers-and-ulps) and [Single values and tolerance](#single-values-and-tolerance) measure that error.
- [Unit in the last place](https://en.wikipedia.org/wiki/Unit_in_the_last_place): the distance from one <abbr title="A number stored with a fixed number of digits">float</abbr> to the next. It is the natural ruler for the error of one number.
- [Norm](https://en.wikipedia.org/wiki/Norm_(mathematics)): one number that gives the size of a list. The section [Lists of numbers](#lists-of-numbers) uses it.
- [Histogram](https://en.wikipedia.org/wiki/Histogram): a table of counts. The sections [Histograms](#histograms) and [Scores and reports](#scores-and-reports) use it.
- [Approximation error](https://en.wikipedia.org/wiki/Approximation_error): the gap between an answer and a reference value. [Single values and tolerance](#single-values-and-tolerance) sets limits on that gap.
- [Reading test data](#reading-test-data): the cases come from a table of text, with fields separated by tabs ([tab-separated values](https://en.wikipedia.org/wiki/Tab-separated_values)).

### Worked example

Suppose a function must give `2.0`, and it gives `2.000000000000001` instead. For 64-bit numbers, [`ulp_distance`](#ulp_distance) counts `2` steps between them. With a limit of `4` steps, [`check`](#check) passes the answer. The number between them is `2.0000000000000004`, one step above the expected answer.

## Words to know

- **[Float](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a number that a computer stores with a fixed number of digits. This library uses the two common sizes: 32 [bits](https://en.wikipedia.org/wiki/Bit) (`f32`) and 64 bits (`f64`).
- **Expected value:** the answer that you know is right.
- **Got value:** the answer that your program gave.
- **[Absolute error](https://en.wikipedia.org/wiki/Approximation_error):** the distance between the expected value and the got value.
- **[Relative error](https://en.wikipedia.org/wiki/Approximation_error):** the absolute error divided by the size of the expected value. It shows the error as a share of the answer.
- **[ULP](https://en.wikipedia.org/wiki/Unit_in_the_last_place):** "unit in the last place". It is the distance from one float to the next float. It is a natural ruler for float errors.
- **[ULP distance](https://en.wikipedia.org/wiki/Unit_in_the_last_place):** the number of floats between two values. A distance of 0 means the two values are equal.
- **<abbr title="The largest error that you accept">Tolerance</abbr>:** the error that you accept. A tolerance can be an absolute and relative limit, or a number of ULPs.
- **<abbr title="One accepted error limit in an ordered list from strict to loose">Tier</abbr>:** one tolerance in a list. A list of tiers goes from strict to loose.
- **<abbr title="The kind of a stored number">Class</abbr>:** the kind of a float: zero, <abbr title="A finite nonzero number stored with full precision">normal</abbr>, [subnormal](https://en.wikipedia.org/wiki/Subnormal_number) (very small), <abbr title="A stored value for positive or negative infinity">infinite</abbr> or [NaN](https://en.wikipedia.org/wiki/NaN) ("not a number").
- **[NaN](https://en.wikipedia.org/wiki/NaN):** the value that a computer gives for a result that has no number, for example 0 divided by 0.
- **[Norm](https://en.wikipedia.org/wiki/Norm_(mathematics)):** one number that gives the size of a list of numbers (a [vector](https://en.wikipedia.org/wiki/Euclidean_vector)).
- **[Vector](https://en.wikipedia.org/wiki/Euclidean_vector):** a list of numbers.
- **[Histogram](https://en.wikipedia.org/wiki/Histogram):** a table of counts. This library counts how many test cases fall in each group of input value and error size.
- **<abbr title="One group of values counted in a histogram">Bin</abbr>:** one group in a histogram.
- **[Axis](https://en.wikipedia.org/wiki/Coordinate_system):** the scale of the input values of a histogram. It is <abbr title="A scale with equal differences between steps">linear</abbr> (equal steps) or [logarithmic](https://en.wikipedia.org/wiki/Logarithmic_scale) (equal steps of the power of 10).

## How the parts fit together

The functions come in groups, and each group is a section of this page.

1. **Numbers and ULPs** measure the gap between two floats. [`ulp_distance`](#ulp_distance) gives whole steps. [`ulp_error`](#ulp_error) gives steps with a fraction, for an exact answer that lies between two floats.
2. **Single values and tolerance** turn a gap into a decision. First make a tolerance with [`Tolerance::abs_rel`](#toleranceabs_rel) or [`Tolerance::ulps`](#toleranceulps). Then call [`check`](#check) for one case, or [`first_passing`](#first_passing) for a list of tiers. [`class`](#class) and [`class_match`](#class_match) handle zero, infinity and NaN. [`abs_error`](#abs_error) and [`rel_error`](#rel_error) are alternatives when you want the error itself and not a decision.
3. **Lists of numbers** do the same for a whole vector: [`l2_norm`](#l2_norm), [`rel_l2_error`](#rel_l2_error), [`rel_max_error`](#rel_max_error) and [`max_abs_error`](#max_abs_error).
4. **Histograms** place inputs with [`x_bin`](#x_bin) and errors with [`error_bin`](#error_bin) into groups. **Scores and reports** collect many cases. Make a score with [`Score::new`](#scorenew), add each case with [`Score::add`](#scoreadd), then write it with [`write_summary`](#write_summary) (one line for a program) or [`write_markdown`](#write_markdown) (a page for a person).
5. **Reading test data** loads the cases with [`parse_table`](#parse_table) or [`read_file`](#read_file).

The usual order is: read the cases, make a tolerance, add each case to a score, write the report. Score::add checks each case and updates the counts, so a separate call to [`check`](#check) is optional. Use individual error functions when you need a measurement without a pass or fail, and use the list functions when the answer is a whole list.

![Read cases, choose error limits, then collect scores and write a report. Number errors, list errors and histograms support this flow rather than forming later steps.](../images/function-groups.svg)

## Numbers and ULPs

### ulp_distance

**In plain words:** Tells you how many steps lie between two floats. Use it when you want to measure an error in the natural unit of a float. A result of 0 means that the two numbers are the same.

**Inputs:** `a` and `b`: two floats of the same type (`f32` or `f64`). Any value is allowed, also NaN and infinity.

**Result:** the number of floats between `a` and `b`, as a whole number from 0 up. No result (`None`) when a value is NaN, or when exactly one value is infinite, or when the two infinities have opposite signs. The values +0 and -0 count as the same number.

**It fails when:** it never fails. It gives no result in the cases above.

**Method:** it puts the floats in one order by their bit patterns, and it subtracts the two positions.

### ulp_size

**In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

**Inputs:** `x`: a float of type `f32` or `f64`. It must be finite (not NaN, not infinity). The sign does not change the result.

**Result:** the distance from `|x|` to the next larger float, in the type of `x`. At 0 it is the smallest positive float.

**It fails when:** `x` is NaN or infinite (`InvalidInput`, name `x`).

**Method:** it reads the exponent of `x` from its bit pattern and builds the power of two that is the step.

### ulp_error

**In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

**Inputs:** `oracle`: the exact answer, as `f64`. It must be finite and not larger than the largest value of the type of `got`. `got`: the result to check, `f32` or `f64`. It must be finite.

**Result:** `|got - oracle|` divided by the size of one step of the type at `|oracle|`, as `f64`.

**It fails when:** `oracle` is NaN, infinite or too large for the type (`InvalidInput`, name `oracle`). `got` is NaN or infinite (`InvalidInput`, name `got`). The result is too large for `f64` (`NoValue`).

**Method:** it divides the difference by the exact power of two that is the step at the oracle.

## Single values and tolerance

### class

**In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

**Inputs:** `x`: a float of type `f32` or `f64`. Any value is allowed.

**Result:** one of `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`.

**It fails when:** it never fails.

**Method:** it reads the sign, exponent and fraction bits of `x`.

### class_match

**In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

**Inputs:** `expected` and `got`: two floats of the same type. Any value is allowed.

**Result:** `true` or `false`. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.

**It fails when:** it never fails.

**Method:** it compares the classes of the two values.

### abs_error

**In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

**Inputs:** `expected` and `got`: two finite floats of the same type.

**Result:** `|got - expected|`, in the same type, rounded once.

**It fails when:** `expected` or `got` is NaN or infinite (`InvalidInput`, name `expected` or `got`). The error is larger than the largest finite float (`NoValue`).

**Method:** one subtraction, then the absolute value.

### rel_error

**In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

**Inputs:** `expected` and `got`: two finite floats of the same type. `expected` must not be 0.

**Result:** `|got - expected| / |expected|`, in the same type.

**It fails when:** a value is NaN or infinite (`InvalidInput`, name `expected` or `got`). `expected` is 0 (`InvalidInput`, name `expected`). The result is too large (`NoValue`).

**Method:** one subtraction and one division. It halves the values first when the difference would overflow.

### Tolerance::abs_rel

**In plain words:** Builds a tolerance from an absolute limit and a relative limit. Use it when you accept a small error that can grow with the size of the answer.

**Inputs:** `abs`: the absolute limit, a finite float of 0 or more. `rel`: the relative limit, a finite float of 0 or more.

**Result:** a `Tolerance` that passes when `|got - expected| <= abs + rel * |expected|`.

**It fails when:** `abs` or `rel` is NaN, infinite or below 0 (`InvalidInput`, name `abs` or `rel`).

**Method:** it checks the two limits and stores them.

### Tolerance::ulps

**In plain words:** Builds a tolerance from a number of steps. Use it when you accept an error of some ULPs.

**Inputs:** `n`: the largest accepted ULP distance, a whole number from 0 to 2^64 - 1.

**Result:** a `Tolerance` that passes when the ULP distance is `n` or less.

**It fails when:** it never fails.

**Method:** it stores `n`.

### check

**In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

**Inputs:** `tolerance`: a `Tolerance`. `expected` and `got`: two floats of the same type. NaN and infinity are allowed.

**Result:** `true` when the case passes, else `false`. When a value is NaN or infinite, the answer is the result of `class_match`.

**It fails when:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`InvalidInput`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`InvalidInput`, name `expected`).

**Method:** it compares the ULP distance with `n`, or the error with `abs + rel * |expected|`.

### first_passing

**In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

**Inputs:** `tiers`: a list of tolerances that is not empty. `expected` and `got`: two floats of the same type.

**Result:** the position of the first tier that passes (the first tier is 0), or `None` when no tier passes.

**It fails when:** the list is empty (`InvalidInput`, name `tiers`). A tier fails in `check`. The first such error is returned at once.

**Method:** it calls `check` for each tier in order and stops at the first pass.

## Lists of numbers

### l2_norm

**In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

**Inputs:** `x`: a list of floats that is not empty. Each value must be finite. For a complex list, give the real and imaginary parts one after the other.

**Result:** the square root of the sum of the squares of the values, in the type of the list.

**It fails when:** the list is empty, or a value is NaN or infinite (`InvalidInput`, name `x`). The norm is too large for the type (`NoValue`).

**Method:** it divides each value by the largest one before it squares, so the squares do not overflow.

### rel_l2_error

**In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the l2 norm of `got - expected` divided by the l2 norm of `expected`.

**It fails when:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A norm or the quotient is too large (`NoValue`).

**Method:** it subtracts value by value, then divides one l2 norm by the other.

### rel_max_error

**In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the largest `|got_i - expected_i|` divided by the largest `|expected_i|`.

**It fails when:** the same input rules fail as for `rel_l2_error` (`InvalidInput`). A difference or the quotient is too large (`NoValue`).

**Method:** it takes the largest difference and the largest expected value, and divides.

### max_abs_error

**In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

**Inputs:** `expected`: the right values, finite and not empty. They may all be 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** a pair: the largest `|got_i - expected_i|` and the first position (from 0) where it occurs.

**It fails when:** `expected` is empty or not finite, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A difference is too large (`NoValue`).

**Method:** it goes through the lists once and keeps the largest difference.

## Histograms

### x_bin

**In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

**Inputs:** `axis`: `Linear { lo, hi }` or `Log10 { lo, hi }`. `lo` and `hi` are finite, and `hi` is larger than `lo`. For `Linear`, `hi - lo` is finite. For `Log10`, `lo` is larger than 0. `bins`: the number of groups, from 1 to 65536. `x`: the input value, any `f64`.

**Result:** `Bin(i)` with `i` from 0 to `bins - 1`, or `Under` (below `lo`), `Over` (above `hi`) or `Nan`. The value `hi` goes in the last bin.

**It fails when:** `lo`, `hi` or `bins` is outside its range (`InvalidInput`, name `lo`, `hi` or `bins`).

**Method:** it scales `x` to a position from 0 to 1 on the axis and multiplies by `bins`.

### error_bin

**In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

**Inputs:** `bins`: the number of groups, from 3 to 66. `ulps`: the ULP distance, a whole number, or `None` when there is no distance.

**Result:** the group number from 0 to `bins - 1`. A distance of 0 goes in group 0. A distance of 1 goes in group 1, a distance of 2 or 3 in group 2, and so on. Large distances go in group `bins - 2`. `None` goes in group `bins - 1`.

**It fails when:** `bins` is below 3 or above 66 (`InvalidInput`, name `bins`).

**Method:** the group is the number of bits of the distance, with an upper limit.

### Histogram::new

**In plain words:** Makes an empty histogram. Use it before you count test cases.

**Inputs:** `axis`: an `Axis` with the rules of `x_bin`. The type gives the number of input bins `X` (1 to 65536) and error bins `Y` (3 to 66).

**Result:** a histogram with all counts at 0.

**It fails when:** the axis or a size is outside its range (`InvalidInput`, name `lo`, `hi` or `bins`).

**Method:** it checks the rules and sets all counts to 0.

### Histogram::add

**In plain words:** Counts one test case in the histogram. Use it once for each case.

**Inputs:** `x`: the input value of the case, any `f64`. `ulps`: the ULP distance of the case, or `None` when there is none.

**Result:** none. One count goes up by 1. A count stops at the largest `u64` number.

**It fails when:** it never fails.

**Method:** it calls `x_bin` and `error_bin` and adds 1 to the cell. Inputs outside the axis go to the `under`, `over` or `nan` count.

### Histogram::axis

**In plain words:** Gives you back the axis of the histogram. Use it when you print a report.

**Inputs:** none.

**Result:** the `Axis` that you gave to `Histogram::new`.

**It fails when:** it never fails.

**Method:** it returns the stored axis.

### Histogram::cell

**In plain words:** Tells you how many cases are in one cell of the histogram. Use it to read the counts.

**Inputs:** `i`: the input bin, from 0 to `X - 1`. `j`: the error bin, from 0 to `Y - 1`.

**Result:** the count. It is 0 when `i` or `j` is outside the grid.

**It fails when:** it never fails.

**Method:** it reads the count from the grid.

### Histogram::under

**In plain words:** Tells you how many cases had an input below the axis.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

### Histogram::over

**In plain words:** Tells you how many cases had an input above the axis.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

### Histogram::nan

**In plain words:** Tells you how many cases had an input that is NaN.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

## Scores and reports

### Score::new

**In plain words:** Makes an empty score for a set of test cases. Use it before you add cases. A score keeps the counts of passes and fails, the worst errors and a histogram.

**Inputs:** `tiers`: a list of tolerances, at least one, from strict to loose. Each tolerance must have finite limits that are 0 or more. `histogram`: the histogram that the score fills.

**Result:** a score with no cases.

**It fails when:** the list of tiers is empty, or a tier has a limit that is NaN, infinite or below 0 (`InvalidInput`, name `tiers`).

**Method:** it checks the tiers and sets all counts to 0.

### Score::add

**In plain words:** Adds one test case to the score. Use it once for each case.

**Inputs:** `index`: the number of the case. `input`: the input value of the case, any `f64`. `expected` and `got`: the right answer and the answer that you got. Any value is allowed.

**Result:** none. The case counts as passed in the first tier that accepts it, as failed when no tier accepts it, or as unscored when a check gives an error. The score also keeps the largest ULP distance, the largest absolute error and the histogram.

**It fails when:** it never fails.

**Method:** it calls `first_passing`, `ulp_distance` and `abs_error`, then updates the counts.

### Score::cases

**In plain words:** Tells you how many cases you added.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

### Score::passed

**In plain words:** Tells you how many cases passed in one tier. A case counts only for the first tier that accepts it.

**Inputs:** `tier`: the position of the tier, from 0 to the number of tiers minus 1.

**Result:** a count. It is 0 when `tier` is outside the list.

**It fails when:** it never fails.

**Method:** it returns the stored count.

### Score::failed

**In plain words:** Tells you how many cases no tier accepted.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

### Score::class_mismatches

**In plain words:** Tells you how many cases gave the wrong kind of number, for example NaN where a number was right.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

### Score::unscored

**In plain words:** Tells you how many cases could not get a verdict, because the check gave an error.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

### Score::max_ulps

**In plain words:** Tells you the largest ULP distance and the case that has it. Use it to find the worst result.

**Inputs:** none.

**Result:** a pair of the distance and the case number, or `None` when no case had a distance. For a tie, the first case is kept.

**It fails when:** it never fails.

**Method:** it returns the stored pair.

### Score::max_abs

**In plain words:** Tells you the largest plain error and the case that has it.

**Inputs:** none.

**Result:** a pair of the error and the case number, or `None` when no case had an error. For a tie, the first case is kept.

**It fails when:** it never fails.

**Method:** it returns the stored pair.

### Score::tiers

**In plain words:** Gives you back the list of tolerances of the score. Use it when you print a report.

**Inputs:** none.

**Result:** the list that you gave to `Score::new`.

**It fails when:** it never fails.

**Method:** it returns the stored list.

### Score::histogram

**In plain words:** Gives you the histogram of the score. Use it to read the counts of the cases.

**Inputs:** none.

**Result:** the histogram, for reading only.

**It fails when:** it never fails.

**Method:** it returns the stored histogram.

### write_summary

**In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

**Inputs:** `w`: where to write the text (anything that takes text). `score`: the score to write.

**Result:** the line has the counts, the worst errors and the histogram, with `;` between the parts.

**It fails when:** the writer `w` gives an error.

**Method:** it writes each count in a fixed order.

### write_markdown

**In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

**Inputs:** `w`: where to write the text. `title`: the name of the table. `score`: the score to write.

**Result:** a Markdown table with the cases, the passes of each tier, the fails, the worst errors and the histogram.

**It fails when:** the writer `w` gives an error.

**Method:** it writes one table row for each measure.

## Reading test data

### parse_table

**In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

**Inputs:** `text`: the text of the table. Lines that start with `#` at the top are the header. The next line names the columns. The names must not be empty or repeated. Each later line is a record with the same number of fields. A `#` line after the column line is a comment.

**Result:** a `Table` that points into `text`. It gives the header lines, the columns and the records.

**It fails when:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`Format`, with the line number).

**Method:** it reads the text line by line and checks each line.

### read_file

**In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

**Inputs:** `path`: the path of the file. The file must be UTF-8 text.

**Result:** the text of the file.

**It fails when:** the file cannot be read or is not UTF-8 text (`Io`).

**Method:** it calls the file reader of the Rust standard library.

### Table::header_lines

**In plain words:** Tells you how many header lines the table has.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

### Table::header

**In plain words:** Gives you the header lines, one by one. Use it to read notes at the top of the data.

**Inputs:** none.

**Result:** the lines of the header, as written, with the `#` mark.

**It fails when:** it never fails.

**Method:** it goes through the first lines of the text.

### Table::column_count

**In plain words:** Tells you how many columns the table has.

**Inputs:** none.

**Result:** a count, 1 or more.

**It fails when:** it never fails.

**Method:** it counts the names on the column line.

### Table::column

**In plain words:** Tells you the position of a column when you know its name.

**Inputs:** `name`: the name of the column.

**Result:** the position (the first column is 0), or `None` when no column has this name.

**It fails when:** it never fails.

**Method:** it looks for the name on the column line.

### Table::column_name

**In plain words:** Tells you the name of a column when you know its position.

**Inputs:** `index`: the position of the column, from 0.

**Result:** the name, or `None` when the position is outside the table.

**It fails when:** it never fails.

**Method:** it reads the column line.

### Table::record_count

**In plain words:** Tells you how many records the table has.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the count that `parse_table` found.

### Table::records

**In plain words:** Gives you the records, one by one. Use it to go through all the test cases.

**Inputs:** none.

**Result:** a list of `Record` values, in the order of the text.

**It fails when:** it never fails.

**Method:** it goes through the lines after the column line and skips comments.

### Record::line

**In plain words:** Tells you the line number of a record in the text. Use it in a message about a bad case.

**Inputs:** none.

**Result:** the line number. The first line of the text is 1.

**It fails when:** it never fails.

**Method:** it returns the stored number.

### Record::field

**In plain words:** Gives you one field of a record when you know the column position.

**Inputs:** `index`: the position of the column, from 0.

**Result:** the text of the field, or `None` when the position is outside the record. A field can be empty.

**It fails when:** it never fails.

**Method:** it splits the line at the tab characters.

### Record::get

**In plain words:** Gives you one field of a record when you know the column name.

**Inputs:** `table`: the table that holds the record. `name`: the name of the column.

**Result:** the text of the field, or `None` when no column has this name.

**It fails when:** it never fails.

**Method:** it finds the column with `Table::column`, then reads the field.

### parse_f64

**In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

**Inputs:** `text`: a number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. Upper and lower case are both allowed.

**Result:** the nearest `f64` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

**Method:** it uses the number reader of the Rust standard library.

### parse_f32

**In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

**Inputs:** `text`: a number in the same forms as for `parse_f64`.

**Result:** the nearest `f32` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

**Method:** it uses the number reader of the Rust standard library.

### parse_expect

**In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

**Inputs:** `text`: one of `-` (no error), `NoValue`, `Io`, `InvalidInput:<name>` (the name has letters, digits and `_`) or `Format:<line>` (a whole number without a leading 0).

**Result:** the matching `Expect` value.

**It fails when:** the text is none of these forms (`InvalidInput`, name `text`).

**Method:** it compares the text with each form.

### list

**In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

**Inputs:** `text`: the items with a separator between them. The text `-` is the empty list. `separator`: the character `,` or `;`.

**Result:** the items, one by one, as text.

**It fails when:** `separator` is not `,` or `;` (`InvalidInput`, name `separator`). An item is empty (`InvalidInput`, name `text`).

**Method:** it splits the text at the separator.

### write_repr_f64

**In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

**Inputs:** `w`: where to write the text. `x`: any `f64`.

**Result:** text in the form of Python `repr`, for example `0.1`, `100.0`, `1e-05`, `nan` or `-inf`.

**It fails when:** the writer `w` gives an error.

**Method:** it takes the shortest digits that give `x` back and sets the decimal point.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
