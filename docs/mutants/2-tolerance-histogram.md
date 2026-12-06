Mutants not caught before this row: 9; killed by this row: 1; listed as equivalent: 8. (Hand check; `cargo mutants` is not installed on this machine, so the command of step 1 was not run.)

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/table.rs line 257 (read_file) | `==` to `!=` | `read_file_names_the_reason_of_the_failure` fails with the mutant (checked by hand). |

## Equivalent

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/histogram.rs line 194 col 45 (error_bin) | `-` to `+` | The value `bins - 2` is the fallback of `usize::try_from(length)`, and `length` is at most 64, so the conversion never fails. |
| src/histogram.rs line 194 col 45 (error_bin) | `-` to `/` | Same fallback; it is never used. |
| src/score.rs line 111 (growth_fit) | `-` to `+` | The centred values `u` sum to 0, so adding a constant to every `w` leaves `sum(u*w)` unchanged except for rounding noise. |
| src/tolerance.rs line 248 col 13 (min_rel) | `>` to `<` | The bisection before it already leaves `r` at the lowest passing bit pattern, so the loop body never runs. |
| src/tolerance.rs line 248 col 13 (min_rel) | `>` to `==` | Same: the loop body never runs, and `r` is never 0 there. |
| src/tolerance.rs line 248 col 13 (min_rel) | `>` to `>=` | `r` is at least one bit pattern there (`high > low`), and `pred` of it gives 0, so `0 * scale >= d` is false for `d > 0`. |
| src/ulp.rs line 46 (ulp_distance) | `\|\|` to `&&` | A NaN is not finite, so the next check (`!is_finite`) compares the bits and returns None for a NaN with a different bit pattern; two NaN with equal bits are caught by `&&` too. |
| src/vector.rs line 92 (max_abs) | `>` to `>=` | When `a == m` both branches give the same value, because both are non-negative and equal. |

## Loops of the TIMEOUT list (src/tolerance.rs, min_rel, next, pred)

- The loop `while r * scale < d` (line 232) has no iteration count limit. It stops when `finite_value(next(r))` fails at infinity, or when the product reaches `d`. A mutant of lines 226, 232, 255 can make it step one bit at a time over a large range.
- Line 255, `next`: `+` to `*` makes `next(r)` return `r` for bit pattern 1 and a doubled pattern otherwise; `+` to `-` moves `r` down. With `next(r) == r` the loop has no limit. Location reported to the owner.
- The bisection loop `while high - low > 1` (lines 239 to 241) has a limit of 64 steps for the real code. A mutant of `mid` (line 240) can make `mid` equal to `low` or `high`, and then the loop has no limit.
- The loop of line 248 and `pred` (line 259): `pred` mutants move `r` up or make bit patterns jump; the loop stops only when `r` reaches 0 or the product is below `d`, and has no counted limit.
- This row changes no code of `src/`.
