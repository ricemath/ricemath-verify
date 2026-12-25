# Methods of src/tolerance.rs

A tolerance is `AbsRel { abs, rel }` or `Ulps(n)`.

## Tolerance::abs_rel

What it does: builds `AbsRel`. `abs` and `rel` must be finite and not below 0; else `InvalidInput`
(name `abs` or `rel`). The check is in this order, `abs` first.

## Tolerance::ulps

What it does: builds `Ulps(n)` with no check; every `n` is valid.

## check

What it calculates: whether `got` is within the tolerance of `expected`.

Equations: `AbsRel`: `|got - expected| <= abs + rel * |expected|`. `Ulps(n)`:
`ulp_distance(expected, got) <= n`.

Steps the code does:

1. For `AbsRel` the bounds are checked again as in `abs_rel`.
2. If `expected` or `got` is not finite, the answer is `class_match(expected, got)` (no tolerance
   applies).
3. `Ulps(n)`: true when `ulp_distance` is `Some(d)` with `d <= n`.
4. `AbsRel`: if `expected == 0`, `abs == 0` and `rel > 0`, the result is `InvalidInput` (name
   `expected`): a relative-only tolerance has no meaning at 0. Otherwise the inequality above is
   evaluated in the type, with rounding in each operation.

## first_passing

What it does: the index of the first tier that passes. `tiers` must not be empty (`InvalidInput`,
name `tiers`). It calls `check` for each tier in order; an error of `check` is returned at once; the
first `true` gives `Some(index)`; no `true` gives `None`.

## min_abs

What it calculates: the smallest `abs` for which `|got - expected| <= abs`, which is
`|got - expected|` itself. Both inputs must be finite (`InvalidInput`); a result that is not finite
gives `NoValue`.

## min_rel

What it calculates: the smallest `rel` of the type such that `rel * |expected| >= d`, with
`d = |got - expected|` and the product rounded in the type. This is the definition of the result.

Steps the code does:

1. Both inputs finite (`InvalidInput`); `expected == 0` gives `InvalidInput` (name `expected`);
   `d` not finite gives `NoValue`; `d == 0` gives 0.
2. Start at `r = d / |expected|` (or `MAX` when that quotient overflows). While `r * |expected| < d`,
   move `r` to the next float (bit pattern + 1); a result that is not finite gives `NoValue`.
3. Bisect on bit patterns in `[0, bits(r)]` with the invariant "low fails, high passes", until
   `high - low = 1`. This finds the lower edge of a plateau of rounded products in at most `BITS` steps.
   It relies on `fl(r * s)` not decreasing when `r` grows (rounding to nearest is monotone).
4. `r = float(high)`; while `r > 0` and the float below `r` still passes, step down. The stop rule is
   the first failing predecessor.
