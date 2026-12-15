Mutants not caught before this row: 7; killed by this row: 0; listed as equivalent: 7.

(Hand check: cargo mutants was not re-run in this session.)

The 7 mutants are the same places as in `docs/mutants/4-tolerance-histogram.md`. Each one below was
read in the code; no test can tell it from the real code. `tests/mutants_7_tolerance_histogram.rs`
adds boundary tests at these places (NaN inputs of `ulp_distance`, the end bins of `error_bin`, the
smallest passing bound of `min_rel` for normal, subnormal and extreme inputs, equal magnitudes in
`l2_norm`); they pass with the real code and with each of these mutants.

## Equivalent

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/histogram.rs line 194 col 45 (error_bin) | `-` to `+` | `bins - 2` at col 45 is the fallback of `usize::try_from(length)`, and `length` is a `u32` of at most 64, so the conversion never fails and the fallback is never used. |
| src/histogram.rs line 194 col 45 (error_bin) | `-` to `/` | The same fallback of `usize::try_from(length)` is never used. |
| src/tolerance.rs line 248 col 13 (min_rel) | `>` to `<` | Rounded multiplication by the positive `scale` is monotone in `r`, so the bisection of lines 239 to 245 ends with `high` the smallest passing bit pattern and `pred(r) * scale >= d` false, and the loop body never runs whatever the first condition is. |
| src/tolerance.rs line 248 col 13 (min_rel) | `>` to `==` | The second condition is false at the first check (see the line above), so the loop body never runs. |
| src/tolerance.rs line 248 col 13 (min_rel) | `>` to `>=` | `r` is `T::from_bits_u64(high)` with `high > low >= 0`, so `r > 0` and `r >= 0` are both true, and the loop body never runs. |
| src/ulp.rs line 46 col 19 (ulp_distance) | `\|\|` to `&&` | With one NaN input the check at line 49 `!a.is_finite() \|\| !b.is_finite()` is true (NaN is not finite) and compares bits, which differ because only one input is NaN, so the result is `None` as before. |
| src/vector.rs line 92 col 36 (max_abs) | `>` to `>=` | When `a == m` both branches give the same bits: the entries are finite and `T::abs` makes them non-negative, so `-0.0` never appears and equal values have equal bits. |

## Loops of the TIMEOUT list (src/tolerance.rs: min_rel, next, pred)

The task lists 19 mutants. The run of this row (cargo-mutants 27.1.0, test timeout set by the tool to 27 s)
reported 21: the 19 below and two more, at line 232 col 13 and line 248 col 23.

None of the three loops of `min_rel` (line 232 `while r * scale < d`, line 239 bisection, line 248
`while r > 0 && pred(r) * scale >= d`) has an iteration counter. In the real code the line 232 loop
starts at `d / scale`, a few bit patterns from the answer, the bisection halves its interval (at most
64 steps) and the line 248 loop does not run. "Bounded" below means the loop ends only by the bit
patterns of the type running out (up to about 2^63 steps); "no limit" means it can run for ever.

| Location | Mutation | Has the loop an iteration limit that stops it? |
|---|---|---|
| line 226 col 22 | `/` to `*` | No counter. The start `d * scale` can be far below the answer; the line 232 loop steps one bit pattern at a time (bounded). |
| line 232 col 13 | `*` to `/` | No counter. `r / scale < d` can stay true for many single steps (bounded by `finite_value` at infinity). |
| line 232 col 13 | `*` to `+` | No counter. `r + scale < d` steps `r` up one bit pattern at a time (bounded). |
| line 232 col 21 | `<` to `<=` | No counter. The loop also steps over a plateau of rounded products equal to `d` (bounded). |
| line 232 col 21 | `<` to `==` | No counter. Same plateau, one bit pattern at a time (bounded). |
| line 239 col 16 | `-` to `+` | No limit. `high + low > 1` stays true when `high == low + 1`, `mid == low` and `low` does not move. |
| line 239 col 22 | `>` to `<`, `==` | No counter. The bisection is skipped, and the line 248 loop steps down one bit pattern at a time (bounded). |
| line 239 col 22 | `>` to `>=` | No limit. At `high == low + 1`, `mid == low` fails, `low` does not move, and `high - low >= 1` stays true. |
| line 240 col 23 | `+` to `*` | No limit. `mid = 0 * ...` is 0 while `low` is 0; 0 fails, so `low` and `high` do not move. |
| line 240 col 31 | `-` to `+` | No limit in general. `mid` can be above `high`, so the interval need not get smaller. |
| line 240 col 38 | `/` to `%` | No limit. When `high - low` is even, `mid == low` fails and nothing moves. |
| line 241 col 42 | `<` to `<=` | The bisection still halves (at most 64 steps), but `high` can then be above the plateau, and the line 248 loop steps down it one bit pattern at a time (bounded). |
| line 248 col 34 | `*` to `+`, `*` to `/` | No counter. `pred(r) + scale >= d` (or `/`) can stay true until `r` reaches 0 (bounded). |
| line 248 col 23 | `&&` to `\|\|` | No counter. `r > 0` alone keeps the loop going, so `r` steps down one bit pattern at a time to 0, where `pred` overflows (bounded). |
| line 248 col 42 | `>=` to `<` | No counter. `pred(r) * scale < d` stays true down to 0 (bounded). |
| line 255 col 42 (next) | `+` to `*` | No limit. `bits * 1` gives `next(r) == r`, so the line 232 loop never ends. |
| line 255 col 42 (next) | `+` to `-` | No counter. `r` moves down, the line 232 loop goes on to 0 and then the bit subtraction overflows (bounded). |
| line 259 col 42 (pred) | `-` to `+` | No counter. `pred` moves `r` up until the product is NaN (bounded). |
| line 259 col 42 (pred) | `-` to `/` | No limit. `bits / 1` gives `pred(r) == r`; the loop runs only if `pred` is called with a passing `r`, and then it never ends. |

This row changes no line of `src/`.
