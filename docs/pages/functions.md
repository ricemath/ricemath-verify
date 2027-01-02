# ricemath-verify

**Languages:** [Rust](https://github.com/ricemath/ricemath-verify/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-verify/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-verify/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-verify/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-verify/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-verify/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-verify/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-verify/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-verify/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-verify/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-verify/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-verify/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-verify/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-verify/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-verify/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-verify/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-verify/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-verify/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-verify/blob/main/blood/README.md)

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

Each function `name` takes `f64`. Its `name_f32` form takes `f32` and rounds once; `name_u` takes measured numbers; `name_ratio` takes integers and exact ratios. A ratio result is exact when its list row gives an exact formula. Otherwise, it rounds each input once to `f64` and returns the plain function's result. For example, `abs_error(1.0_f64, 1.5)` returns `0.5`; `x_bin_f32(&Axis::Linear { lo: 0.0, hi: 8.0 }, 4, 1.0_f32)` returns `XBin::Bin(0)`; and `abs_error_ratio((1, 3), 1)` returns `0.6666666666666667` after input conversion. The `docs/number-forms.tsv` file has the complete list. A 64-bit integer that `f64` cannot hold exactly is an error.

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
- **<abbr title="The exact answer that you compare a result with">Oracle</abbr>:** the exact answer. It can lie between two floats.
- **<abbr title="A result too large for the number type">Overflow</abbr>:** a result that is too large for the type, so it becomes infinity.
- **[Power of two](https://en.wikipedia.org/wiki/Power_of_two):** a number like 1, 2, 4, 8 or 0.5. The step of a float is always a power of two.
- **[Markdown](https://en.wikipedia.org/wiki/Markdown):** a plain text form that web pages show as tables and headings.
- **<abbr title="A group of tolerances from strict to loose">Tiers</abbr>:** see Tier above. A case counts in the first tier that accepts it.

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

**More detail:** The result counts how many floats lie between `a` and `b`. The code maps each bit pattern to a position on one ordered line of floats, so equal neighbours differ by 1. This is the idea of [unit in the last place](https://en.wikipedia.org/wiki/Unit_in_the_last_place) distance. The two zeros give 0.

**How it fits:** [`ulp_size`](#ulp_size) gives the size of one step, while [`ulp_error`](#ulp_error) gives a fractional count when the exact answer is not a float. [`Tolerance::ulps`](#toleranceulps) and [`check`](#check) use the whole-number distance to decide a pass. **Sources:** gap, only a paid standard; closed by the owner's decision of 2026-12-25. Method: `docs/methods/ulp.md#ulp_distance`. All sources: [bibliography](bibliography.md).

### ulp_size

**In plain words:** Tells you the size of one step at a number. Use it when you want to know how fine the float scale is near a value.

**Inputs:** `x`: a float of type `f32` or `f64`. It must be finite (not NaN, not infinity). The sign does not change the result.

**Result:** the distance from `|x|` to the next larger float, in the type of `x`. At 0 it is the smallest positive float.

**It fails when:** `x` is NaN or infinite (`InvalidInput`, name `x`).

**Method:** it reads the exponent of `x` from its bit pattern and builds the power of two that is the step.

**More detail:** The step grows with the size of the number: floats near 1 are closer together than floats near 1000. The step is always a power of two, so the code builds it from the exponent bits. The sign is ignored, and at 0 the step is the smallest positive float.

**How it fits:** [`ulp_distance`](#ulp_distance) counts these steps between two floats. [`ulp_error`](#ulp_error) divides by this step to give a fractional error. **Sources:** gap, only a paid standard; closed by the owner's decision of 2026-12-25. Method: `docs/methods/ulp.md#ulp_size`. All sources: [bibliography](bibliography.md).

### ulp_error

**In plain words:** Tells you the error of a result in steps, with a fraction. Use it when your exact answer lies between two floats. The answer is a number like 0.25 steps, not a whole number.

**Inputs:** `oracle`: the exact answer, as `f64`. It must be finite and not larger than the largest value of the type of `got`. `got`: the result to check, `f32` or `f64`. It must be finite.

**Result:** `|got - oracle|` divided by the size of one step of the type at `|oracle|`, as `f64`.

**It fails when:** `oracle` is NaN, infinite or too large for the type (`InvalidInput`, name `oracle`). `got` is NaN or infinite (`InvalidInput`, name `got`). The result is too large for `f64` (`NoValue`).

**Method:** it divides the difference by the exact power of two that is the step at the oracle.

**More detail:** The result is the plain distance divided by one step, so it can have a fraction such as 0.25. Use it when the exact answer, the oracle, lies between two floats and a whole-number count would hide part of a step. The step is taken at the oracle, and it is a power of two. The oracle must fit in the type of `got`.

**How it fits:** [`ulp_distance`](#ulp_distance) is the whole-number choice when both values are floats. [`ulp_size`](#ulp_size) gives the step that this function divides by. **Sources:** complete. Method: `docs/methods/fractional.md#ulp_error`. All sources: [bibliography](bibliography.md).

## Single values and tolerance

### class

**In plain words:** Tells you what kind of number a float is. Use it when zero, infinity and NaN need special care.

**Inputs:** `x`: a float of type `f32` or `f64`. Any value is allowed.

**Result:** one of `Nan`, `NegInfinite`, `NegNormal`, `NegSubnormal`, `NegZero`, `PosZero`, `PosSubnormal`, `PosNormal`, `PosInfinite`.

**It fails when:** it never fails.

**Method:** it reads the sign, exponent and fraction bits of `x`.

**More detail:** The nine results keep each sign apart, and they keep the two zeros apart. The code reads the sign, exponent and fraction fields of the [IEEE 754](https://en.wikipedia.org/wiki/IEEE_754) bit pattern directly. A subnormal number is a very small number that has less precision than a normal one.

**How it fits:** [`class_match`](#class_match) compares the classes of two values. [`check`](#check) uses that comparison when a value is NaN or infinite. **Sources:** gap, only a paid standard; closed by the owner's decision of 2026-12-25. Method: `docs/methods/metric.md#class`. All sources: [bibliography](bibliography.md).

### class_match

**In plain words:** Tells you if the got value is the right kind of number. Use it for answers like NaN, infinity or zero, where a distance has no meaning.

**Inputs:** `expected` and `got`: two floats of the same type. Any value is allowed.

**Result:** `true` or `false`. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.

**It fails when:** it never fails.

**Method:** it compares the classes of the two values.

**More detail:** The function is for answers where a distance has no meaning. A NaN matches only a NaN, and an infinity matches only the same infinity. Two zeros match only when they have the same sign, and two finite nonzero values always match, whatever their size. The size of the difference is not measured here.

**How it fits:** [`class`](#class) gives the class of one value. [`check`](#check) calls this function for NaN and infinity, and [`abs_error`](#abs_error) or [`ulp_distance`](#ulp_distance) measure the gap for finite values. **Sources:** gap, only a paid standard; closed by the owner's decision of 2026-12-25. Method: `docs/methods/metric.md#class_match`. All sources: [bibliography](bibliography.md).

### abs_error

**In plain words:** Tells you how far the got value is from the expected value. Use it when you want the plain distance.

**Inputs:** `expected` and `got`: two finite floats of the same type.

**Result:** `|got - expected|`, in the same type, rounded once.

**It fails when:** `expected` or `got` is NaN or infinite (`InvalidInput`, name `expected` or `got`). The error is larger than the largest finite float (`NoValue`).

**Method:** one subtraction, then the absolute value.

**More detail:** The result is the plain distance between the two values, in the units of the values. The subtraction is rounded once. An absolute error is simple, but it does not show if the gap is large or small next to the answer.

**How it fits:** [`rel_error`](#rel_error) gives the same error as a share of the expected value. [`max_abs_error`](#max_abs_error) does this for a whole list, and [`Score::add`](#scoreadd) keeps the largest one. **Sources:** gap, only a paid standard; closed by the owner's decision of 2026-12-25. Method: `docs/methods/metric.md#abs_error`. All sources: [bibliography](bibliography.md).

### rel_error

**In plain words:** Tells you the error as a share of the expected value. Use it when a small error is only important next to a small answer.

**Inputs:** `expected` and `got`: two finite floats of the same type. `expected` must not be 0.

**Result:** `|got - expected| / |expected|`, in the same type.

**It fails when:** a value is NaN or infinite (`InvalidInput`, name `expected` or `got`). `expected` is 0 (`InvalidInput`, name `expected`). The result is too large (`NoValue`).

**Method:** one subtraction and one division. It halves the values first when the difference would overflow.

**More detail:** The result is the [relative error](https://en.wikipedia.org/wiki/Approximation_error): the absolute error divided by the size of the expected value. A relative error of 0.01 means that the got value is 1% off. The code halves both values first when the difference would overflow. The expected value cannot be 0, because the division has no result there.

**How it fits:** [`abs_error`](#abs_error) gives the plain distance, and it works when the expected value is 0. [`Tolerance::abs_rel`](#toleranceabs_rel) puts both kinds of limit into one tolerance. **Sources:** gap, only a paid standard; closed by the owner's decision of 2026-12-25. Method: `docs/methods/metric.md#rel_error`. All sources: [bibliography](bibliography.md).

### Tolerance::abs_rel

**In plain words:** Builds a tolerance from an absolute limit and a relative limit. Use it when you accept a small error that can grow with the size of the answer.

**Inputs:** `abs`: the absolute limit, a finite float of 0 or more. `rel`: the relative limit, a finite float of 0 or more.

**Result:** a `Tolerance` that passes when `|got - expected| <= abs + rel * |expected|`.

**It fails when:** `abs` or `rel` is NaN, infinite or below 0 (`InvalidInput`, name `abs` or `rel`).

**Method:** it checks the two limits and stores them.

**More detail:** A value passes when its absolute error is at most `abs + rel * |expected|`. The absolute part lets an answer near 0 pass with a small error. The relative part lets a large answer have a large error. Both limits must be finite and 0 or more.

**How it fits:** [`Tolerance::ulps`](#toleranceulps) is the choice when you want to count float steps. Pass the result to [`check`](#check) for one case, or put several in a list for [`first_passing`](#first_passing) and [`Score::new`](#scorenew). **Sources:** complete. Method: `docs/methods/tolerance.md#toleranceabs_rel`. All sources: [bibliography](bibliography.md).

### Tolerance::ulps

**In plain words:** Builds a tolerance from a number of steps. Use it when you accept an error of some ULPs.

**Inputs:** `n`: the largest accepted ULP distance, a whole number from 0 to 2^64 - 1.

**Result:** a `Tolerance` that passes when the ULP distance is `n` or less.

**It fails when:** it never fails.

**Method:** it stores `n`.

**More detail:** The tolerance stores one whole number. A case passes when the [ULP](https://en.wikipedia.org/wiki/Unit_in_the_last_place) distance is at most `n`. A value of 0 accepts only equal numbers, and larger values accept more. The ULP rule follows the float scale, so it is as strict near 1 as it is near 1000.

**How it fits:** [`Tolerance::abs_rel`](#toleranceabs_rel) is the choice for a plain error limit. [`check`](#check) applies the stored limit, and [`ulp_distance`](#ulp_distance) gives the distance that it compares. **Sources:** complete. Method: `docs/methods/tolerance.md#toleranceulps`. All sources: [bibliography](bibliography.md).

### check

**In plain words:** Tells you if a result is close enough to the expected value. Use it as the pass or fail test of one case.

**Inputs:** `tolerance`: a `Tolerance`. `expected` and `got`: two floats of the same type. NaN and infinity are allowed.

**Result:** `true` when the case passes, else `false`. When a value is NaN or infinite, the answer is the result of `class_match`.

**It fails when:** the tolerance has an `abs` or `rel` that is NaN, infinite or below 0 (`InvalidInput`, name `abs` or `rel`). The tolerance has only a relative limit and `expected` is 0 (`InvalidInput`, name `expected`).

**Method:** it compares the ULP distance with `n`, or the error with `abs + rel * |expected|`.

**More detail:** This function is the pass or fail test of one case. For finite values it compares the error with the limit of the tolerance, using the ULP distance or the absolute and relative rule. For NaN and infinity a distance has no meaning, so it asks if the two values have the same class.

**How it fits:** [`first_passing`](#first_passing) calls this function for each tier of a list. [`Score::add`](#scoreadd) does the check for you, so you need a separate call only to test one value alone. [`class_match`](#class_match) handles the special values. **Sources:** complete. Method: `docs/methods/tolerance.md#check`. All sources: [bibliography](bibliography.md).

### first_passing

**In plain words:** Tells you the first tolerance in a list that accepts a result. Use it to grade a result as strict, normal or loose.

**Inputs:** `tiers`: a list of tolerances that is not empty. `expected` and `got`: two floats of the same type.

**Result:** the position of the first tier that passes (the first tier is 0), or `None` when no tier passes.

**It fails when:** the list is empty (`InvalidInput`, name `tiers`). A tier fails in `check`. The first such error is returned at once.

**Method:** it calls `check` for each tier in order and stops at the first pass.

**More detail:** The tiers go from strict to loose, so the position of the first pass tells you how good the result is. Position 0 means that the strictest limit passed. The function stops at the first pass and does not test later tiers. It gives `None` when every tier fails.

**How it fits:** [`check`](#check) is the test of a single tier. [`Score::add`](#scoreadd) uses this function and counts the case in the tier that it finds. **Sources:** complete. Method: `docs/methods/tolerance.md#first_passing`. All sources: [bibliography](bibliography.md).

## Lists of numbers

### l2_norm

**In plain words:** Tells you the length of a list of numbers. Use it to give the size of a result that has many values.

**Inputs:** `x`: a list of floats that is not empty. Each value must be finite. For a complex list, give the real and imaginary parts one after the other.

**Result:** the square root of the sum of the squares of the values, in the type of the list.

**It fails when:** the list is empty, or a value is NaN or infinite (`InvalidInput`, name `x`). The norm is too large for the type (`NoValue`).

**Method:** it divides each value by the largest one before it squares, so the squares do not overflow.

**More detail:** The result is the [Euclidean norm](https://en.wikipedia.org/wiki/Norm_(mathematics)): the square root of the sum of the squares. It is the length of the list as an arrow in space. Dividing by the largest value first keeps the squares from overflowing.

**How it fits:** [`rel_l2_error`](#rel_l2_error) divides one of these norms by another. [`max_abs_error`](#max_abs_error) and [`rel_max_error`](#rel_max_error) look at single values and not at the whole length. **Sources:** complete. Method: `docs/methods/vector.md#l2_norm`. All sources: [bibliography](bibliography.md).

### rel_l2_error

**In plain words:** Tells you how far a list of results is from a list of right answers, as a share of the size of the right answers. Use it for results like a Fourier transform, where all values count together.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the l2 norm of `got - expected` divided by the l2 norm of `expected`.

**It fails when:** `expected` is empty, not finite or all 0, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A norm or the quotient is too large (`NoValue`).

**Method:** it subtracts value by value, then divides one l2 norm by the other.

**More detail:** The result is the length of the error list divided by the length of the right answers. It is a relative error for the whole list, so one small error in a large value counts less than the same error in a small value. This measure suits results like a [Fourier transform](https://en.wikipedia.org/wiki/Fourier_transform), where all values count together. Right answers that are all 0 fail, because the division has no result.

**How it fits:** [`l2_norm`](#l2_norm) gives each length. [`rel_max_error`](#rel_max_error) is the choice when you want the worst single value, and [`rel_error`](#rel_error) is the same idea for one number. **Sources:** complete. Method: `docs/methods/vector.md#rel_l2_error`. All sources: [bibliography](bibliography.md).

### rel_max_error

**In plain words:** Tells you the worst single error in a list, as a share of the largest right answer. Use it when you want to find the one value that is the most wrong.

**Inputs:** `expected`: the right values, finite, not empty, not all 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** the largest `|got_i - expected_i|` divided by the largest `|expected_i|`.

**It fails when:** the same input rules fail as for `rel_l2_error` (`InvalidInput`). A difference or the quotient is too large (`NoValue`).

**Method:** it takes the largest difference and the largest expected value, and divides.

**More detail:** The result is the largest single error divided by the largest right answer. It uses one scale for all values, so a small value that is far off does not give a huge number. It shows the worst case of the list. Right answers that are all 0 fail, because the division has no result.

**How it fits:** [`rel_l2_error`](#rel_l2_error) measures the whole list together. [`max_abs_error`](#max_abs_error) also tells you where the worst error is, and it accepts right answers that are all 0. **Sources:** complete. Method: `docs/methods/vector.md#rel_max_error`. All sources: [bibliography](bibliography.md).

### max_abs_error

**In plain words:** Tells you the largest plain error in a list and where it is. Use it when you want to find the worst value.

**Inputs:** `expected`: the right values, finite and not empty. They may all be 0. `got`: the values to check, finite, with the same length as `expected`.

**Result:** a pair: the largest `|got_i - expected_i|` and the first position (from 0) where it occurs.

**It fails when:** `expected` is empty or not finite, or `got` has another length or is not finite (`InvalidInput`, name `expected` or `got`). A difference is too large (`NoValue`).

**Method:** it goes through the lists once and keeps the largest difference.

**More detail:** The function goes through the lists once and keeps the largest difference. It also keeps the first position where that difference occurs, so you can find the worst value. Unlike the relative functions, it accepts right answers that are all 0.

**How it fits:** [`abs_error`](#abs_error) is the same measure for one pair. [`rel_max_error`](#rel_max_error) divides the largest error by the largest right answer, and [`Score::max_abs`](#scoremax_abs) keeps the largest error over many cases. **Sources:** complete. Method: `docs/methods/vector.md#max_abs_error`. All sources: [bibliography](bibliography.md).

## Histograms

### x_bin

**In plain words:** Tells you in which group an input value falls. Use it to sort test inputs on a scale.

**Inputs:** `axis`: `Linear { lo, hi }` or `Log10 { lo, hi }`. `lo` and `hi` are finite, and `hi` is larger than `lo`. For `Linear`, `hi - lo` is finite. For `Log10`, `lo` is larger than 0. `bins`: the number of groups, from 1 to 65536. `x`: the input value, any `f64`.

**Result:** `Bin(i)` with `i` from 0 to `bins - 1`, or `Under` (below `lo`), `Over` (above `hi`) or `Nan`. The value `hi` goes in the last bin.

**It fails when:** `lo`, `hi` or `bins` is outside its range (`InvalidInput`, name `lo`, `hi` or `bins`).

**Method:** it scales `x` to a position from 0 to 1 on the axis and multiplies by `bins`.

**More detail:** The function is a [histogram](https://en.wikipedia.org/wiki/Histogram) rule for the input scale. On a linear axis each bin has the same width. On a logarithmic axis each bin covers the same range of powers of 10, which suits inputs of many sizes. The value `hi` goes in the last bin, so the top edge is not lost.

**How it fits:** [`error_bin`](#error_bin) does the same for the error size. [`Histogram::add`](#histogramadd) calls both and counts the case in the matching cell. **Sources:** complete. Method: `docs/methods/histogram.md#x_bin`. All sources: [bibliography](bibliography.md).

### error_bin

**In plain words:** Tells you in which group an error size falls. Use it to sort errors by size: 0 steps, 1 step, 2 to 3 steps, 4 to 7 steps, and so on.

**Inputs:** `bins`: the number of groups, from 3 to 66. `ulps`: the ULP distance, a whole number, or `None` when there is no distance.

**Result:** the group number from 0 to `bins - 1`. A distance of 0 goes in group 0. A distance of 1 goes in group 1, a distance of 2 or 3 in group 2, and so on. Large distances go in group `bins - 2`. `None` goes in group `bins - 1`.

**It fails when:** `bins` is below 3 or above 66 (`InvalidInput`, name `bins`).

**Method:** the group is the number of bits of the distance, with an upper limit.

**More detail:** The group number is the number of bits in the ULP distance, with an upper limit. So the groups hold distances 0, 1, 2 to 3, 4 to 7, and so on, and each group covers twice as many distances as the one before. This is a [logarithmic scale](https://en.wikipedia.org/wiki/Logarithmic_scale) of the error. A case with no distance goes in the last group.

**How it fits:** [`x_bin`](#x_bin) sorts the input value. [`Histogram::add`](#histogramadd) calls this function with the distance from [`ulp_distance`](#ulp_distance). **Sources:** complete. Method: `docs/methods/histogram.md#error_bin`. All sources: [bibliography](bibliography.md).

### Histogram::new

**In plain words:** Makes an empty histogram. Use it before you count test cases.

**Inputs:** `axis`: an `Axis` with the rules of `x_bin`. The type gives the number of input bins `X` (1 to 65536) and error bins `Y` (3 to 66).

**Result:** a histogram with all counts at 0.

**It fails when:** the axis or a size is outside its range (`InvalidInput`, name `lo`, `hi` or `bins`).

**Method:** it checks the rules and sets all counts to 0.

**More detail:** The histogram is a grid with one row for each input bin and one column for each error bin. The sizes come from the type, so the grid has a fixed size. All counts, and the `under`, `over` and `nan` counts, start at 0.

**How it fits:** Make the histogram here, then pass it to [`Score::new`](#scorenew) or count into it with [`Histogram::add`](#histogramadd). Read it back with [`Histogram::cell`](#histogramcell). **Sources:** complete. Method: `docs/methods/histogram.md#histogramnew`. All sources: [bibliography](bibliography.md).

### Histogram::add

**In plain words:** Counts one test case in the histogram. Use it once for each case.

**Inputs:** `x`: the input value of the case, any `f64`. `ulps`: the ULP distance of the case, or `None` when there is none.

**Result:** none. One count goes up by 1. A count stops at the largest `u64` number.

**It fails when:** it never fails.

**Method:** it calls `x_bin` and `error_bin` and adds 1 to the cell. Inputs outside the axis go to the `under`, `over` or `nan` count.

**More detail:** The function finds the input bin and the error bin, then adds 1 to that cell. An input outside the axis goes to the `under`, `over` or `nan` count instead. A count stops at the largest `u64` number and does not wrap around.

**How it fits:** [`x_bin`](#x_bin) and [`error_bin`](#error_bin) do the sorting. [`Score::add`](#scoreadd) calls this function for each case, so you call it yourself only when you use a histogram alone. Read the counts with [`Histogram::cell`](#histogramcell). **Sources:** complete. Method: `docs/methods/histogram.md#histogramadd`. All sources: [bibliography](bibliography.md).

### Histogram::axis

**In plain words:** Gives you back the axis of the histogram. Use it when you print a report.

**Inputs:** none.

**Result:** the `Axis` that you gave to `Histogram::new`.

**It fails when:** it never fails.

**Method:** it returns the stored axis.

**More detail:** The function gives back the axis that you chose when you made the histogram. A report needs it to show the edges of each input bin. It does not change the histogram.

**How it fits:** [`Histogram::new`](#histogramnew) takes the axis. [`x_bin`](#x_bin) uses the same axis to place a value in a bin. **Sources:** complete. Method: `docs/methods/histogram.md#histogram-accessors`. All sources: [bibliography](bibliography.md).

### Histogram::cell

**In plain words:** Tells you how many cases are in one cell of the histogram. Use it to read the counts.

**Inputs:** `i`: the input bin, from 0 to `X - 1`. `j`: the error bin, from 0 to `Y - 1`.

**Result:** the count. It is 0 when `i` or `j` is outside the grid.

**It fails when:** it never fails.

**Method:** it reads the count from the grid.

**More detail:** The function reads one count from the grid. The index `i` is the input bin and `j` is the error bin. An index outside the grid gives 0, so a loop that goes too far does not fail.

**How it fits:** [`Histogram::add`](#histogramadd) fills the cells. [`Histogram::under`](#histogramunder), [`Histogram::over`](#histogramover) and [`Histogram::nan`](#histogramnan) give the counts that are outside the grid. **Sources:** complete. Method: `docs/methods/histogram.md#histogram-accessors`. All sources: [bibliography](bibliography.md).

### Histogram::under

**In plain words:** Tells you how many cases had an input below the axis.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

**More detail:** This count holds the cases whose input is below the lower edge `lo` of the axis. These cases are not in the grid, so add this count when you want the total.

**How it fits:** [`Histogram::over`](#histogramover) counts the inputs above the axis, and [`Histogram::nan`](#histogramnan) counts the NaN inputs. [`Histogram::cell`](#histogramcell) reads the cells inside the grid. **Sources:** complete. Method: `docs/methods/histogram.md#histogram-accessors`. All sources: [bibliography](bibliography.md).

### Histogram::over

**In plain words:** Tells you how many cases had an input above the axis.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

**More detail:** This count holds the cases whose input is above the upper edge `hi` of the axis. The value `hi` itself is in the last bin and is not counted here.

**How it fits:** [`Histogram::under`](#histogramunder) counts the inputs below the axis, and [`Histogram::nan`](#histogramnan) counts the NaN inputs. [`Histogram::add`](#histogramadd) fills this count. **Sources:** complete. Method: `docs/methods/histogram.md#histogram-accessors`. All sources: [bibliography](bibliography.md).

### Histogram::nan

**In plain words:** Tells you how many cases had an input that is NaN.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

**More detail:** This count holds the cases whose input is [NaN](https://en.wikipedia.org/wiki/NaN). A NaN is not below or above the axis, so it has its own count and it is not in the grid.

**How it fits:** [`Histogram::under`](#histogramunder) and [`Histogram::over`](#histogramover) count the inputs that are outside the axis. [`x_bin`](#x_bin) gives `Nan` for the same case. **Sources:** complete. Method: `docs/methods/histogram.md#histogram-accessors`. All sources: [bibliography](bibliography.md).

## Scores and reports

### merge_histograms

**In plain words:** Adds the counts of one error histogram to another. Use it to join the results of two runs.

**Inputs:** `into`: the histogram that receives the counts. `other`: the histogram that gives the counts. Both must have the same axis.

**Result:** nothing. Each cell, and the `under`, `over` and `nan` counts, of `into` grow by the count of `other`. A sum that is too large stays at the largest 64-bit value.

**It fails when:** the two axes are not equal (`InvalidInput`, name `from`). `into` does not change then.

**Method:** it adds the counts cell by cell with a saturating sum.

**How it fits:** [`Histogram::add`](#histogramadd) fills each histogram. [`histogram_total`](#histogram_total) counts the result. The C library, C#, Java, Python (both layers), Perl, MATLAB, R, Fortran, COBOL and Excel (XLL) call it with a 4 by 8 histogram that they build from a list of cases. **Sources:** complete. Method: `docs/methods/histogram.md#merge_histograms`. All sources: [bibliography](bibliography.md).

### histogram_total

**In plain words:** Tells you how many cases a histogram holds, in all cells and in the `under`, `over` and `nan` counts.

**Inputs:** `histogram`: the histogram.

**Result:** the total as a whole number. A sum that is too large stays at the largest 64-bit value.

**It fails when:** it does not fail.

**Method:** it adds all counts with a saturating sum.

**How it fits:** [`merge_histograms`](#merge_histograms) joins two histograms. [`error_quantile`](#error_quantile) uses the same counts to find a rank. **Sources:** complete. Method: `docs/methods/histogram.md#histogram_total`. All sources: [bibliography](bibliography.md).

### error_quantile

**In plain words:** Tells you the first error group at a given share of the cases. Use it to say that half, or 99 in 100, of the cases are in group 3 or lower.

**Inputs:** `histogram`: the histogram. `num` and `den`: the share `num / den`, two whole numbers.

**Result:** the number of the first error group at rank `max(1, ceil(num * n / den))`, where `n` is the sum of the cells (the `under`, `over` and `nan` counts are not in it). It is `None` when `n` is 0 or the counts of all groups do not reach the rank.

**It fails when:** `den` is 0 (`InvalidInput`, name `den`) or `num` is more than `den` (`InvalidInput`, name `num`).

**Method:** it walks the error groups and adds their counts until the sum reaches the rank.

**How it fits:** [`error_bin`](#error_bin) gives the group of each case. [`histogram_total`](#histogram_total) counts all cases. **Sources:** complete. Method: `docs/methods/histogram.md#error_quantile`. All sources: [bibliography](bibliography.md).

### Score::new

**In plain words:** Makes an empty score for a set of test cases. Use it before you add cases. A score keeps the counts of passes and fails, the worst errors and a histogram.

**Inputs:** `tiers`: a list of tolerances, at least one, from strict to loose. Each tolerance must have finite limits that are 0 or more. `histogram`: the histogram that the score fills.

**Result:** a score with no cases.

**It fails when:** the list of tiers is empty, or a tier has a limit that is NaN, infinite or below 0 (`InvalidInput`, name `tiers`).

**Method:** it checks the tiers and sets all counts to 0.

**More detail:** A score holds the tiers that you chose, the counts of passes and fails, the worst errors and one histogram. The tiers go from strict to loose, because a case counts in the first tier that accepts it. All counts start at 0, so you can add cases one by one.

**How it fits:** Build the tiers with [`Tolerance::abs_rel`](#toleranceabs_rel) or [`Tolerance::ulps`](#toleranceulps), and the histogram with [`Histogram::new`](#histogramnew). Then call [`Score::add`](#scoreadd) for each case. **Sources:** complete. Method: `docs/methods/score.md#scorenew`. All sources: [bibliography](bibliography.md).

### Score::add

**In plain words:** Adds one test case to the score. Use it once for each case.

**Inputs:** `index`: the number of the case. `input`: the input value of the case, any `f64`. `expected` and `got`: the right answer and the answer that you got. Any value is allowed.

**Result:** none. The case counts as passed in the first tier that accepts it, as failed when no tier accepts it, or as unscored when a check gives an error. The score also keeps the largest ULP distance, the largest absolute error and the histogram.

**It fails when:** it never fails.

**Method:** it calls `first_passing`, `ulp_distance` and `abs_error`, then updates the counts.

**More detail:** The function runs the whole check of one case. It finds the first passing tier, measures the ULP distance and the absolute error, and places the case in the histogram. A case whose check gives an error is counted as unscored, and it does not stop the run. For a tie in the worst error, the first case is kept.

**How it fits:** [`first_passing`](#first_passing), [`ulp_distance`](#ulp_distance) and [`abs_error`](#abs_error) do the measuring. When the cases are done, write the result with [`write_summary`](#write_summary) or [`write_markdown`](#write_markdown). **Sources:** complete. Method: `docs/methods/score.md#scoreadd`. All sources: [bibliography](bibliography.md).

### Score::cases

**In plain words:** Tells you how many cases you added.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

**More detail:** The count holds every case that you added, whatever the result. It is the total that the passed, failed and unscored counts relate to.

**How it fits:** [`Score::add`](#scoreadd) raises this count. [`Score::passed`](#scorepassed), [`Score::failed`](#scorefailed) and [`Score::unscored`](#scoreunscored) split the cases by result. **Sources:** complete. Method: `docs/methods/score.md#score-accessors`. All sources: [bibliography](bibliography.md).

### Score::passed

**In plain words:** Tells you how many cases passed in one tier. A case counts only for the first tier that accepts it.

**Inputs:** `tier`: the position of the tier, from 0 to the number of tiers minus 1.

**Result:** a count. It is 0 when `tier` is outside the list.

**It fails when:** it never fails.

**Method:** it returns the stored count.

**More detail:** A case counts in the first tier that accepts it, so the tiers do not count the same case twice. Many passes in a strict tier mean that the results are accurate. The sum over all tiers is the number of passes.

**How it fits:** [`first_passing`](#first_passing) chooses the tier. [`Score::failed`](#scorefailed) counts the cases that no tier accepted, and [`Score::tiers`](#scoretiers) gives the limits of each tier. **Sources:** complete. Method: `docs/methods/score.md#score-accessors`. All sources: [bibliography](bibliography.md).

### Score::failed

**In plain words:** Tells you how many cases no tier accepted.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

**More detail:** A failed case has a verdict, but no tier accepted it. It is not the same as an unscored case, which has no verdict.

**How it fits:** [`Score::passed`](#scorepassed) counts the passes. [`Score::unscored`](#scoreunscored) counts the cases without a verdict, and [`Score::class_mismatches`](#scoreclass_mismatches) counts the wrong kinds of number. **Sources:** complete. Method: `docs/methods/score.md#score-accessors`. All sources: [bibliography](bibliography.md).

### Score::class_mismatches

**In plain words:** Tells you how many cases gave the wrong kind of number, for example NaN where a number was right.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

**More detail:** A mismatch happens when the expected and got values are of different kinds, for example a NaN where a finite number was right. Such a case has no useful distance, so it is a separate count.

**How it fits:** [`class_match`](#class_match) makes this test. [`Score::add`](#scoreadd) updates the count, and [`Score::failed`](#scorefailed) counts the cases that failed. **Sources:** complete. Method: `docs/methods/score.md#score-accessors`. All sources: [bibliography](bibliography.md).

### Score::unscored

**In plain words:** Tells you how many cases could not get a verdict, because the check gave an error.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

**More detail:** An unscored case is one where a check gave an error, so the score has no pass or fail for it. Look at this count to find cases that the score did not test.

**How it fits:** [`Score::add`](#scoreadd) raises this count. [`Score::failed`](#scorefailed) counts the cases that did get a verdict and failed. **Sources:** complete. Method: `docs/methods/score.md#score-accessors`. All sources: [bibliography](bibliography.md).

### Score::max_ulps

**In plain words:** Tells you the largest ULP distance and the case that has it. Use it to find the worst result.

**Inputs:** none.

**Result:** a pair of the distance and the case number, or `None` when no case had a distance. For a tie, the first case is kept.

**It fails when:** it never fails.

**Method:** it returns the stored pair.

**More detail:** The function gives the worst [ULP](https://en.wikipedia.org/wiki/Unit_in_the_last_place) distance of all the cases, with the number of the case that you gave to `Score::add`. For a tie the first case is kept. It gives `None` when no case had a distance.

**How it fits:** [`Score::max_abs`](#scoremax_abs) is the same for the plain error. [`ulp_distance`](#ulp_distance) gives the distance of one case. **Sources:** complete. Method: `docs/methods/score.md#score-accessors`. All sources: [bibliography](bibliography.md).

### Score::max_abs

**In plain words:** Tells you the largest plain error and the case that has it.

**Inputs:** none.

**Result:** a pair of the error and the case number, or `None` when no case had an error. For a tie, the first case is kept.

**It fails when:** it never fails.

**Method:** it returns the stored pair.

**More detail:** The function gives the worst plain error of all the cases, with the number of the case. For a tie the first case is kept. It gives `None` when no case had an error.

**How it fits:** [`Score::max_ulps`](#scoremax_ulps) is the same for the ULP distance. [`abs_error`](#abs_error) gives the error of one case, and [`max_abs_error`](#max_abs_error) does this for a list. **Sources:** complete. Method: `docs/methods/score.md#score-accessors`. All sources: [bibliography](bibliography.md).

### Score::tiers

**In plain words:** Gives you back the list of tolerances of the score. Use it when you print a report.

**Inputs:** none.

**Result:** the list that you gave to `Score::new`.

**It fails when:** it never fails.

**Method:** it returns the stored list.

**More detail:** The function gives back the list that you gave to the score. A report needs it to label each tier with its limit.

**How it fits:** [`Score::new`](#scorenew) takes the list. [`Score::passed`](#scorepassed) gives the count for one tier. **Sources:** complete. Method: `docs/methods/score.md#score-accessors`. All sources: [bibliography](bibliography.md).

### Score::histogram

**In plain words:** Gives you the histogram of the score. Use it to read the counts of the cases.

**Inputs:** none.

**Result:** the histogram, for reading only.

**It fails when:** it never fails.

**Method:** it returns the stored histogram.

**More detail:** The function gives the histogram that the score filled. You can read it but not change it. Use it for your own report when the standard reports are not what you need.

**How it fits:** [`Histogram::cell`](#histogramcell) reads the cells of the result. [`Score::add`](#scoreadd) fills the histogram, and [`Histogram::axis`](#histogramaxis) gives its axis. **Sources:** complete. Method: `docs/methods/score.md#score-accessors`. All sources: [bibliography](bibliography.md).

### write_summary

**In plain words:** Writes the score as one short line of text. Use it when a program, not a person, reads the result.

**Inputs:** `w`: where to write the text (anything that takes text). `score`: the score to write.

**Result:** the line has the counts, the worst errors and the histogram, with `;` between the parts.

**It fails when:** the writer `w` gives an error.

**Method:** it writes each count in a fixed order.

**More detail:** The line has the counts, the worst errors and the histogram, with `;` between the parts. The order is fixed, so a program can read the line with a simple split.

**How it fits:** [`write_markdown`](#write_markdown) writes the same score as a table for a person. The numbers come from the score of [`Score::new`](#scorenew) and [`Score::add`](#scoreadd). **Sources:** complete. Method: `docs/methods/score.md#write_summary`. All sources: [bibliography](bibliography.md).

### write_markdown

**In plain words:** Writes the score as a table for a person to read. Use it to put the result in a report.

**Inputs:** `w`: where to write the text. `title`: the name of the table. `score`: the score to write.

**Result:** a Markdown table with the cases, the passes of each tier, the fails, the worst errors and the histogram.

**It fails when:** the writer `w` gives an error.

**Method:** it writes one table row for each measure.

**More detail:** The function writes a [Markdown](https://en.wikipedia.org/wiki/Markdown) table with one row for each measure. The title names the table, and each tier has its own row. You can place the text in a report page without more work.

**How it fits:** [`write_summary`](#write_summary) writes the same score as one line for a program. The numbers come from [`Score::passed`](#scorepassed), [`Score::failed`](#scorefailed), [`Score::max_ulps`](#scoremax_ulps) and the other score functions. **Sources:** complete. Method: `docs/methods/report.md#write_markdown`. All sources: [bibliography](bibliography.md).

## Reading test data

### parse_table

**In plain words:** Reads a table of test data from text. Use it to load the cases for a test. The columns are split by tab characters.

**Inputs:** `text`: the text of the table. Lines that start with `#` at the top are the header. The next line names the columns. The names must not be empty or repeated. Each later line is a record with the same number of fields. A `#` line after the column line is a comment.

**Result:** a `Table` that points into `text`. It gives the header lines, the columns and the records.

**It fails when:** a line has a wrong form: there is no column line, a column name is empty or repeated, or a record is empty or has the wrong number of fields (`Format`, with the line number).

**Method:** it reads the text line by line and checks each line.

**More detail:** The text has header lines that start with `#`, then one line of column names, then one record on each line. The function checks every line. The table points into the text and does not copy it, so the text must stay alive while you use the table.

**How it fits:** Get the text with [`read_file`](#read_file) or write it yourself. Then go through the table with [`Table::records`](#tablerecords), read fields with [`Record::get`](#recordget), and read numbers with [`parse_f64`](#parse_f64). **Sources:** complete. Method: `docs/methods/table.md#parse_table`. All sources: [bibliography](bibliography.md).

### read_file

**In plain words:** Reads a file into text. Use it before `parse_table` when your data is in a file. It is only in the build that has the `std` feature.

**Inputs:** `path`: the path of the file. The file must be UTF-8 text.

**Result:** the text of the file.

**It fails when:** the file cannot be read or is not UTF-8 text (`Io`).

**Method:** it calls the file reader of the Rust standard library.

**More detail:** The function is a thin step over the Rust standard library. It exists only in the build with the `std` feature. The result is the whole file as one text.

**How it fits:** Pass the text to [`parse_table`](#parse_table). **Sources:** complete. Method: `docs/methods/table.md#read_file`. All sources: [bibliography](bibliography.md).

### Table::header_lines

**In plain words:** Tells you how many header lines the table has.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the stored count.

**More detail:** The count holds the lines at the top of the text that start with `#`. These lines are notes, for example where the data came from. The count can be 0.

**How it fits:** [`Table::header`](#tableheader) gives the lines themselves. [`parse_table`](#parse_table) finds the count when it reads the text. **Sources:** complete. Method: `docs/methods/table.md#table-accessors`. All sources: [bibliography](bibliography.md).

### Table::header

**In plain words:** Gives you the header lines, one by one. Use it to read notes at the top of the data.

**Inputs:** none.

**Result:** the lines of the header, as written, with the `#` mark.

**It fails when:** it never fails.

**Method:** it goes through the first lines of the text.

**More detail:** The lines come in the order of the text, and each keeps its `#` mark. A header can say where the data came from or how it was made. The function reads the text again and does not copy it.

**How it fits:** [`Table::header_lines`](#tableheader_lines) gives how many lines there are. [`Table::column_name`](#tablecolumn_name) reads the names on the line after the header. **Sources:** complete. Method: `docs/methods/table.md#table-accessors`. All sources: [bibliography](bibliography.md).

### Table::column_count

**In plain words:** Tells you how many columns the table has.

**Inputs:** none.

**Result:** a count, 1 or more.

**It fails when:** it never fails.

**Method:** it counts the names on the column line.

**More detail:** Every record has this many fields. The count is at least 1. The function counts the names on the column line.

**How it fits:** [`Table::column_name`](#tablecolumn_name) gives each name. [`Record::field`](#recordfield) reads a field up to this count. **Sources:** complete. Method: `docs/methods/table.md#table-accessors`. All sources: [bibliography](bibliography.md).

### Table::column

**In plain words:** Tells you the position of a column when you know its name.

**Inputs:** `name`: the name of the column.

**Result:** the position (the first column is 0), or `None` when no column has this name.

**It fails when:** it never fails.

**Method:** it looks for the name on the column line.

**More detail:** The function looks for the name on the column line and gives its position. The first column has position 0. The position works with [`Record::field`](#recordfield).

**How it fits:** [`Table::column_name`](#tablecolumn_name) does the reverse and gives the name for a position. [`Record::get`](#recordget) calls this function so that you can read by name. **Sources:** complete. Method: `docs/methods/table.md#table-accessors`. All sources: [bibliography](bibliography.md).

### Table::column_name

**In plain words:** Tells you the name of a column when you know its position.

**Inputs:** `index`: the position of the column, from 0.

**Result:** the name, or `None` when the position is outside the table.

**It fails when:** it never fails.

**Method:** it reads the column line.

**More detail:** The function gives the name at one position of the column line. It gives `None` when the position is outside the table, so a loop that goes too far does not fail.

**How it fits:** [`Table::column`](#tablecolumn) does the reverse and gives the position for a name. [`Table::column_count`](#tablecolumn_count) gives the number of names. **Sources:** complete. Method: `docs/methods/table.md#table-accessors`. All sources: [bibliography](bibliography.md).

### Table::record_count

**In plain words:** Tells you how many records the table has.

**Inputs:** none.

**Result:** a count, from 0 up.

**It fails when:** it never fails.

**Method:** it returns the count that `parse_table` found.

**More detail:** The count is the number of records. It does not include the header, the column line or the comments. It can be 0, for a table with no cases.

**How it fits:** [`Table::records`](#tablerecords) gives the records themselves. [`Score::cases`](#scorecases) is a similar count of the cases that you scored. **Sources:** complete. Method: `docs/methods/table.md#table-accessors`. All sources: [bibliography](bibliography.md).

### Table::records

**In plain words:** Gives you the records, one by one. Use it to go through all the test cases.

**Inputs:** none.

**Result:** a list of `Record` values, in the order of the text.

**It fails when:** it never fails.

**Method:** it goes through the lines after the column line and skips comments.

**More detail:** Each record is one line of data, in the order of the text. The function skips comment lines that start with `#` after the column line. A record keeps its line number, so a message can point to the line.

**How it fits:** [`Table::record_count`](#tablerecord_count) says how many there are. Read the fields of each record with [`Record::field`](#recordfield) or [`Record::get`](#recordget), and the line number with [`Record::line`](#recordline). **Sources:** complete. Method: `docs/methods/table.md#table-accessors`. All sources: [bibliography](bibliography.md).

### Record::line

**In plain words:** Tells you the line number of a record in the text. Use it in a message about a bad case.

**Inputs:** none.

**Result:** the line number. The first line of the text is 1.

**It fails when:** it never fails.

**Method:** it returns the stored number.

**More detail:** The number counts from the first line of the text, which is line 1. Header and comment lines count too. So the number matches what a text editor shows.

**How it fits:** Use it in a message about a bad field from [`Record::get`](#recordget). [`Table::records`](#tablerecords) gives the records that have a line number. **Sources:** complete. Method: `docs/methods/table.md#record-accessors`. All sources: [bibliography](bibliography.md).

### Record::field

**In plain words:** Gives you one field of a record when you know the column position.

**Inputs:** `index`: the position of the column, from 0.

**Result:** the text of the field, or `None` when the position is outside the record. A field can be empty.

**It fails when:** it never fails.

**Method:** it splits the line at the tab characters.

**More detail:** The function splits the line at the tab characters and gives the field at the position. A field can be empty, so an empty text is not the same as `None`. A position outside the record gives `None`.

**How it fits:** [`Record::get`](#recordget) reads a field by the column name. [`Table::column`](#tablecolumn) gives the position of a name. **Sources:** complete. Method: `docs/methods/table.md#record-accessors`. All sources: [bibliography](bibliography.md).

### Record::get

**In plain words:** Gives you one field of a record when you know the column name.

**Inputs:** `table`: the table that holds the record. `name`: the name of the column.

**Result:** the text of the field, or `None` when no column has this name.

**It fails when:** it never fails.

**Method:** it finds the column with `Table::column`, then reads the field.

**More detail:** The function is the easy way to read a field, because your code names the column and not its position. It gives `None` when no column has the name. The field is still text, so parse it to get a number.

**How it fits:** It calls [`Table::column`](#tablecolumn) and then [`Record::field`](#recordfield). Use [`parse_f64`](#parse_f64) or [`parse_f32`](#parse_f32) for a number, and [`parse_expect`](#parse_expect) for an error word. **Sources:** complete. Method: `docs/methods/table.md#record-accessors`. All sources: [bibliography](bibliography.md).

### parse_f64

**In plain words:** Reads a decimal number from text and gives a 64-bit float. Use it to read numbers from data files.

**Inputs:** `text`: a number in the usual form, for example `1.5`, `-2e10`, `inf` or `nan`. Upper and lower case are both allowed.

**Result:** the nearest `f64` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

**Method:** it uses the number reader of the Rust standard library.

**More detail:** The function gives the nearest 64-bit float to the decimal text. A number that is too large gives infinity, and the words `inf` and `nan` are allowed. It uses the number reader of the Rust standard library.

**How it fits:** [`parse_f32`](#parse_f32) is the same for 32 bits. [`Record::get`](#recordget) gives the field text, and [`write_repr_f64`](#write_repr_f64) writes a float back as text. **Sources:** complete. Method: `docs/methods/field.md#parse_f64`. All sources: [bibliography](bibliography.md).

### parse_f32

**In plain words:** Reads a decimal number from text and gives a 32-bit float. Use it to read numbers from data files for the smaller type.

**Inputs:** `text`: a number in the same forms as for `parse_f64`.

**Result:** the nearest `f32` to the number. A number that is too large gives infinity.

**It fails when:** the text is not a number (`InvalidInput`, name `text`).

**Method:** it uses the number reader of the Rust standard library.

**More detail:** The function gives the nearest 32-bit float to the decimal text. The text goes straight to the 32-bit type, so there is no rounding to 64 bits first. A number that is too large gives infinity.

**How it fits:** [`parse_f64`](#parse_f64) is the same for 64 bits, and it accepts the same forms. [`Record::get`](#recordget) gives the field text. **Sources:** complete. All sources: [bibliography](bibliography.md).

### parse_expect

**In plain words:** Reads the word that tells which error a test case must give. Use it when a test checks an error and not a value.

**Inputs:** `text`: one of `-` (no error), `NoValue`, `Io`, `InvalidInput:<name>` (the name has letters, digits and `_`) or `Format:<line>` (a whole number without a leading 0).

**Result:** the matching `Expect` value.

**It fails when:** the text is none of these forms (`InvalidInput`, name `text`).

**Method:** it compares the text with each form.

**More detail:** A test may need an error and not a value. The function reads the word that names the kind of error, for example `NoValue`, or `InvalidInput:x` with the name of the input. The word `-` means no error.

**How it fits:** Take the word from a field with [`Record::get`](#recordget). [`parse_f64`](#parse_f64) reads a number from a field instead. **Sources:** complete. Method: `docs/methods/field.md#parse_expect`. All sources: [bibliography](bibliography.md).

### list

**In plain words:** Splits a text that holds a list into its items. Use it for a list in one field of a data table.

**Inputs:** `text`: the items with a separator between them. The text `-` is the empty list. `separator`: the character `,` or `;`.

**Result:** the items, one by one, as text.

**It fails when:** `separator` is not `,` or `;` (`InvalidInput`, name `separator`). An item is empty (`InvalidInput`, name `text`).

**Method:** it splits the text at the separator.

**More detail:** A table field is one text, but a test input can be a list. The function splits the text at the separator and gives each item as text. The text `-` is the empty list.

**How it fits:** [`Record::get`](#recordget) gives the field to split. Parse each item with [`parse_f64`](#parse_f64) or [`parse_f32`](#parse_f32). **Sources:** complete. Method: `docs/methods/field.md#list`. All sources: [bibliography](bibliography.md).

### write_repr_f64

**In plain words:** Writes a float as the shortest text that gives the same float back. Use it to print numbers that you can read in again without loss.

**Inputs:** `w`: where to write the text. `x`: any `f64`.

**Result:** text in the form of Python `repr`, for example `0.1`, `100.0`, `1e-05`, `nan` or `-inf`.

**It fails when:** the writer `w` gives an error.

**Method:** it takes the shortest digits that give `x` back and sets the decimal point.

**More detail:** The function writes the shortest digits that give the same `f64` back when read again. It follows the form of the Python `repr`. So `0.1` is written as `0.1` and not as a long string of digits.

**How it fits:** [`parse_f64`](#parse_f64) reads the text back to the same float. [`write_summary`](#write_summary) and [`write_markdown`](#write_markdown) also write numbers as text. **Sources:** gap, no source was read for the shortest-digit rule; the digits come from the Rust standard library. Method: `docs/methods/field.md#write_repr_f64`. All sources: [bibliography](bibliography.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-verify/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
