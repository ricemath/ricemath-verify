# Methods of src/vector.rs

The seven functions compare or measure vectors of finite floats. Each one is a definition: the
formula below is the whole method, and no source text was read for it. Shared input rules: a vector
is not empty and every entry is finite (`InvalidInput`, name `x`, `expected` or `got`); `got` has
the length of `expected`; a relative error needs `expected` not all 0. A result, difference, norm or
quotient that is not finite gives `NoValue`. All work is done in the type `T`; nothing is widened.

## l2_norm

What it calculates: the Euclidean length of a vector. Equation: `norm2(x) = sqrt(sum x_i^2)`, in the
units of `x`. The code uses the scaled form `m sqrt(sum (|x_i| / m)^2)` with `m = max |x_i|`, so the
squares neither overflow nor underflow.

Steps the code does:

1. Check that `x` is not empty and finite.
2. Find `m`, the largest `|x_i|`. When `m` is 0 the result is 0.
3. Add `(|x_i| / m)^2` in index order, one rounding for each division, square and addition.
4. Take the square root, multiply by `m`, and reject a result that is not finite (`NoValue`).

Source: the definition of the Euclidean norm. A complex vector is given as interleaved real and
imaginary parts.

## rel_l2_error

What it calculates: `norm2(got - expected) / norm2(expected)`; no unit (a ratio).

Steps the code does:

1. Check `expected` (not empty, finite), then `got` (same length, finite), then that `expected` is
   not all 0.
2. Form each difference `got_i - expected_i` with one rounding; a non-finite one gives `NoValue`.
3. Take the scaled l2 norm of the differences and of `expected` (see `l2_norm`).
4. Divide, and reject a result that is not finite.

Source: the definition of a relative error in the l2 norm.

## rel_max_error

What it calculates: `max |got_i - expected_i| / max |expected_i|`; no unit (a ratio).

Steps the code does:

1. The same input checks as `rel_l2_error`.
2. Form the rounded differences (non-finite gives `NoValue`).
3. Take the largest absolute difference and the largest `|expected_i|`.
4. Divide, and reject a result that is not finite.

Source: the definition of a relative error in the max (uniform) norm.

## max_abs_error

What it calculates: the largest absolute error and the first index where it occurs, in the units of
the entries. Equation: `max_i |got_i - expected_i|`.

Steps the code does:

1. Check `expected` (not empty, finite), then `got` (same length, finite). An `expected` of only 0
   is allowed.
2. Form each rounded difference (non-finite gives `NoValue`).
3. Scan in index order from `(0, index 0)`; replace the best only when `|d_i|` is strictly larger,
   so the first index of a tie wins.

Source: the definition of the uniform norm of the difference.

## l1_norm

What it calculates: the sum of absolute entries, `sum |x_i|`, in the units of `x`.

Steps the code does:

1. Check that `x` is not empty and finite.
2. Add `|x_i|` in index order, starting from 0, one rounding for each addition.
3. Reject a sum that is not finite (`NoValue`).

Source: the definition of the l1 (taxicab) norm. The result depends on the order of addition.

## rel_l1_error

What it calculates: `sum |got_i - expected_i| / sum |expected_i|`; no unit (a ratio).

Steps the code does:

1. The same input checks as `rel_l2_error`.
2. Form the rounded differences (non-finite gives `NoValue`).
3. Sum the absolute differences and the absolute `expected` entries as in `l1_norm`.
4. Divide, and reject a result that is not finite.

Source: the definition of a relative error in the l1 norm.

## max_ulp_distance

What it calculates: the largest ULP distance between `expected_i` and `got_i`, and the first index
where it occurs. The unit is one ULP (a whole number, `u64`).

Steps the code does:

1. Check `expected` (not empty, finite), then `got` (same length, finite). Zeros are allowed.
2. For each index call `ulp_distance(expected_i, got_i)`; `None` gives `NoValue`.
3. Scan in index order from `(0, index 0)`; replace the best only when the distance is strictly
   larger. Signed zeros have distance 0.

Source: the maximum and the first-index rule are a definition. The distance of one pair is the
method of `ulp_distance`, which is in the gap list (see `docs/methods/ulp.md`).
