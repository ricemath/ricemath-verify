Mutants not caught before this row: 7; killed by this row: 0; listed as equivalent: 7.

The 7 places are those of `docs/mutants/4-tolerance-histogram.md`, and
`tests/mutants_4_tolerance_histogram.rs` already holds boundary tests there, so this row adds no test.
Each reason below was checked in the code.

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| src/histogram.rs line 194 col 45 (error_bin) | `-` to `+` | This `bins - 2` is the fallback for a failed `usize::try_from(length)`, and `length` is a `u32` of at most 64, which converts on the 32-bit and 64-bit targets. |
| src/histogram.rs line 194 col 45 (error_bin) | `-` to `/` | The same fallback is never used. |
| src/tolerance.rs line 248 col 13 (min_rel) | `>` to `<` | The bisection keeps `low` failing and `high` passing and ends with `high == low + 1`, so `pred(r) * scale >= d` is false and the loop body never runs. |
| src/tolerance.rs line 248 col 13 (min_rel) | `>` to `==` | The condition after `&&` is false on entry (line above), so the loop body never runs. |
| src/tolerance.rs line 248 col 13 (min_rel) | `>` to `>=` | The condition after `&&` is false on entry (two lines above), so the loop body never runs. |
| src/ulp.rs line 46 col 19 (ulp_distance) | `\|\|` to `&&` | With exactly one NaN, the next check (`!a.is_finite() \|\| !b.is_finite()`) is true and compares bit patterns, which differ, so the result is still `None`. |
| src/vector.rs line 92 col 36 (max_abs) | `>` to `>=` | `a` and `m` come from `T::abs` or `T::ZERO`, so when `a == m` both have the same bits. |

## Loops of the TIMEOUT list (src/tolerance.rs)

None of the three loops of `min_rel` has an iteration counter: line 232 (`while r * scale < d`), line 239
(bisection) and line 248 (`while r > T::ZERO && pred(r) * scale >= d`).
In the table, "no" means that the changed code can repeat one state for ever. "Bit range only" means that
each step moves one bit pattern, so the loop ends but can take about 2^62 steps: no useful limit.

| Location | Mutation | Limit that stops the loop |
|---|---|---|
| line 226 col 22 (min_rel) | `/` to `*` | Bit range only: line 232 can start far below the answer. |
| line 232 col 13 (min_rel) | `*` to `+` | Bit range only: `r` steps up while `r + scale < d`. |
| line 232 col 13 (min_rel) | `*` to `/` | Bit range only: `r` steps up while `r / scale < d`. |
| line 232 col 21 (min_rel) | `<` to `<=` | Bit range only: `r` also steps across products equal to `d`. |
| line 232 col 21 (min_rel) | `<` to `==` | Bit range only: `r` steps across products equal to `d`. |
| line 239 col 16 (min_rel) | `-` to `+` | No: at `high == low + 1`, `mid == low` and nothing moves. |
| line 239 col 22 (min_rel) | `>` to `<` | Bit range only: the bisection is skipped and line 248 steps down. |
| line 239 col 22 (min_rel) | `>` to `==` | No when `high` starts at 1; else bit range only, as for `<`. |
| line 239 col 22 (min_rel) | `>` to `>=` | No: at `high == low + 1`, `mid == low` and nothing moves. |
| line 240 col 23 (min_rel) | `+` to `*` | No: `mid` stays 0 while `low` is 0. |
| line 240 col 31 (min_rel) | `-` to `+` | No: once `low > 0`, `mid` can pass `high` and the interval need not shrink. |
| line 240 col 38 (min_rel) | `/` to `%` | No: when `high - low` is even, `mid == low` and nothing moves. |
| line 241 col 42 (min_rel) | `<` to `<=` | Bisection halves; then line 248 steps down equal products, bit range only. |
| line 248 col 23 (min_rel) | `&&` to `\|\|` | Bit range only: `r` steps down to 0, where `pred` overflows. |
| line 248 col 34 (min_rel) | `*` to `+` | Bit range only: `r` can step down to 0. |
| line 248 col 34 (min_rel) | `*` to `/` | Bit range only: `r` can step down to 0. |
| line 248 col 42 (min_rel) | `>=` to `<` | Bit range only: `r` steps down to 0. |
| line 255 col 42 (next) | `+` to `*` | No: `next(r) == r`, so line 232 does not move. |
| line 255 col 42 (next) | `+` to `-` | Bit range only: line 232 steps down to 0, where the subtraction overflows. |
| line 259 col 42 (pred) | `-` to `+` | Bit range only: line 248 steps up until the value is NaN. |
| line 259 col 42 (pred) | `-` to `/` | No: `pred(r) == r`, so line 248 does not move. |
