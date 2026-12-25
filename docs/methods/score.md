# Methods of src/score.rs

## growth_fit

What it calculates: the exponent `p` and the offset `c` of the model `error = 2^c * size^p`, fitted by
least squares to the points `(log2 size, log2 error)`.

Derivation. Let `u_i = log2 n_i` and `w_i = log2 e_i` for `i = 1..m`, and
`S(p, c) = sum (w_i - p u_i - c)^2`. The minimum has `dS/dc = 0`, which gives `c = wbar - p ubar`
(`ubar`, `wbar` the means). With `dS/dp = 0` we get `sum u_i (w_i - p u_i - c) = 0`; replacing `c`
gives `sum u_i (w_i - wbar) = p sum u_i (u_i - ubar)`, and since `sum ubar (w_i - wbar) = 0` and
`sum ubar (u_i - ubar) = 0`, this is `p = sum (u_i - ubar)(w_i - wbar) / sum (u_i - ubar)^2`.
`S` is a convex quadratic in `(p, c)` and the denominator is positive when the sizes are not all
equal, so this is the one minimum.

Steps the code does: it checks `m >= 2`, every size finite and positive, every error finite and
positive, equal lengths and sizes not all equal (`InvalidInput`, names `sizes` and `errors`). It
sums the `log2` values in `f64` (libm), forms the means, then the two sums over the centred values,
`p = numerator / denominator` and `c = wbar - p * ubar`. The pair is converted to the type `T`; a
value that is not finite gives `NoValue`.

## Score::new

What it does: builds an empty score. `N` must not be 0 and each `AbsRel` tier must pass
`Tolerance::abs_rel` (bounds finite, not below 0); else `InvalidInput` (name `tiers`). All counters
start at 0 and the two maxima start at `None`.

## Score::add

What it does: adds one case. Steps, in this order:

1. `cases += 1` (saturating).
2. If `class_match(expected, got)` is false, `class_mismatches += 1`.
3. `first_passing(tiers, expected, got)`: `Some(t)` adds to `passed[t]`; `None` adds to `failed`; an
   error adds to `unscored`.
4. `d = ulp_distance(expected, got)`; a `Some(d)` strictly above the stored maximum replaces
   `max_ulps` with `(d, index)`.
5. `abs_error(expected, got)`; an `Ok(a)` strictly above the stored maximum replaces `max_abs`.
6. `histogram.add(input, d)`.

All counts saturate at `u64::MAX`. There is no error.

## Score accessors

`cases`, `failed`, `class_mismatches`, `unscored`, `max_ulps`, `max_abs`, `tiers` and `histogram`
return the stored values. `passed(t)` returns the count of tier `t`, and 0 when `t >= N`. They
calculate nothing.

## write_summary

What it writes: one line of `key=value` fields separated by `;`: `cases`, `passed` (counts of
the tiers separated by `,`), `failed`, `class`, `unscored`, `max_ulps` as `d@index` or `-`, `max_abs`
as `0x` plus the bit pattern in hex (16 digits for `f64`, 8 for `f32`) and `@index` or `-`, `cells` as
`i:j:count` of the non-zero cells in row order (or `-`), then `under`, `over` and `nan`. The format
is a definition of this crate. The only error is the one of the writer.
