Mutants not caught before this row: 8; killed by this row: 1; listed as equivalent: 7. (Hand check: the `cargo mutants` command of step 1 was not run in this session; each mutant below was read in the code, and the killed one was applied by hand and the new tests failed.)

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/score.rs line 111 col 40 (growth_fit) | `-` to `+` | `growth_fit_of_a_constant_error_has_slope_zero_f64` and `_f32` in `tests/mutants_3_tolerance_histogram.rs`: with two equal errors the exact slope is 0; the mutant gives a nonzero slope (for sizes `[3, 7]` and error 3, bits `0x3CDF...` in f64), because the centred `u` values do not sum to exactly 0 after rounding. |

## Equivalent

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/histogram.rs line 194 col 45 (error_bin) | `-` to `+` | `bins - 2` at col 45 is the fallback of `usize::try_from(length)`, and `length` is a `u32` of at most 64, so the conversion never fails and the fallback is never used. |
| src/histogram.rs line 194 col 45 (error_bin) | `-` to `/` | Same fallback of `usize::try_from(length)`; it is never used. |
| src/tolerance.rs line 248 col 13 (min_rel) | `>` to `<` | The bisection of lines 239 to 245 ends with `low == high - 1`, `low` failing `x * scale < d`, so `pred(r) * scale >= d` is false and the loop body never runs, whatever the first condition is. |
| src/tolerance.rs line 248 col 13 (min_rel) | `>` to `==` | Same: the second condition is false at the first check, so the loop body never runs. |
| src/tolerance.rs line 248 col 13 (min_rel) | `>` to `>=` | `r` is `T::from_bits_u64(high)` with `high > low >= 0`, so `r > 0` and `r >= 0` are both true; and the loop body never runs. |
| src/ulp.rs line 46 col 19 (ulp_distance) | `\|\|` to `&&` | With one NaN input the next check `!a.is_finite() \|\| !b.is_finite()` is true (NaN is not finite) and compares bits, which differ because the other input is not NaN, so the result is `None` as before. |
| src/vector.rs line 92 col 36 (max_abs) | `>` to `>=` | When `a == m` both branches give the same value: the entries are finite and `abs` makes them non-negative, so `-0.0` never appears and equal values have equal bits. |

## Loops of the TIMEOUT list (19 mutants, src/tolerance.rs, min_rel, next, pred)

| Location | Mutation | Has the loop an iteration limit that stops it? |
|---|---|---|
| line 226 col 22 | `/` to `*` | No. The start value `d * scale` can be far below the answer, and the loop `while r * scale < d` (line 232) has no counter: it steps one bit pattern at a time (up to about 2^63 steps). |
| line 232 col 13 | `*` to `/` | No. Same loop at line 232; `r / scale < d` can stay true for up to about 2^63 single steps before `finite_value` fails at infinity. |
| line 232 col 21 | `<` to `<=` | No counter; the loop stops after at most one more step here, but then the bisection and the line 248 loop run; the line 248 loop has no counter. |
| line 232 col 21 | `<` to `==` | No counter in the loops at lines 232 and 248. |
| line 239 col 16 | `-` to `+` | No. `high + low > 1` stays true when `mid` stops moving, so the bisection has no limit. |
| line 239 col 22 | `>` to `<`, `==`, `>=` | No. With `<` or `==` the bisection is skipped, and the line 248 loop steps down one bit pattern at a time with no counter (up to about 2^63 steps); with `>=` the loop does not end when `high == low + 1` and `mid == low` fails. |
| line 240 col 23 | `+` to `*` | No. `mid = low * ...` is 0 while `low` is 0, so `low` and `high` can stop moving. |
| line 240 col 31 | `-` to `+` | No. `mid` can be above `high`, so the interval does not get smaller. |
| line 240 col 38 | `/` to `%` | No. `(high - low) % 2` is 0 or 1, so the bisection moves one bit pattern at a time (up to about 2^63 steps). |
| line 241 col 42 | `<` to `<=` | The bisection still halves (at most 64 steps), but `low` can then pass, and the line 248 loop has no counter. |
| line 248 col 34 | `*` to `+`, `*` to `/` | No. `pred(r) + scale >= d` (or `/`) can stay true until `r` reaches 0, one bit pattern at a time (up to about 2^63 steps). |
| line 248 col 42 | `>=` to `<` | No. `pred(r) * scale < d` stays true down to 0, one bit pattern at a time. |
| line 255 col 42 (next) | `+` to `*`, `+` to `-` | No. `bits * 1` gives `next(r) == r`, and `bits - 1` moves `r` down, so the line 232 loop never ends. |
| line 259 col 42 (pred) | `-` to `+`, `-` to `/` | No. `pred` moves `r` up or keeps it, so the line 248 loop does not reach 0. |

The real code ends: the line 232 loop stops when the product reaches `d` (the start value `d / scale` is within a few bit patterns of the answer), the bisection halves its interval (at most 64 steps), and the line 248 loop does not run. None of the three loops has an iteration counter, so each mutant above can make a loop run with no practical limit. This row changes no code of `src/`.
