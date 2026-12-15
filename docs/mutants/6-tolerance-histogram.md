7 mutants not caught before this row, 1 killed by this row, 6 listed as equivalent.

| Location | Mutation | Reason |
|---|---|---|
| src/histogram.rs `error_bin` fallback of `try_from(length)` | `-` to `+`; `-` to `/` | `length` is at most 64, so `usize::try_from` of it never fails and the fallback `bins - 2` is never used. |
| src/tolerance.rs `min_rel` final `while r > T::ZERO` | `>` to `>=` | `r` is a passing high with `d > 0`, so `r` is never zero here. |
| src/tolerance.rs `min_rel` final `while r > T::ZERO` | `>` to `<`; `>` to `==` | After the bisection `high` is the lowest passing value of the search, so `pred(r) * scale >= d` is false and the loop body does not run. |
| src/vector.rs `max_abs` | `>` to `>=` | Equal absolute values are the same value, so keeping either one gives the same result. |

Killed: src/ulp.rs `ulp_distance` `||` to `&&`, by `one_infinite_input_gives_none_in_both_orders`.

Loop limits of the TIMEOUT mutants: the loops in `min_rel` (`while r * scale < d`) have no counter; the bisection loop stops after at most 64 steps. A mutant on the `while r * scale < d` line can run without limit; this is not changed in this row.
