# Methods of src/ulp.rs

Both functions name IEEE Std 754-2019 in the spec as their only source. Nobody read that standard,
and it is a paid standard. They stay in the gap list: only a paid standard; closed by the owner's
decision of 2026-12-25. Their result does not change in this row.

## ulp_distance

What it calculates: the number of steps between two floats of one type on the ordered line of the
values; `+0` and `-0` are one point.

Equation: `d(a, b) = |o(a) - o(b)|`, with `o(x) = +bits(|x|)` for `x` with the sign bit clear and
`o(x) = -bits(|x|)` for `x` with the sign bit set. `bits(|x|)` is the bit pattern of `|x|` read as
an unsigned whole number. Units: steps (whole numbers).

Steps the code does:

1. If `a` or `b` is NaN, the result is `None`.
2. If `a` or `b` is infinite, the result is `Some(0)` when the two bit patterns are equal and `None`
   otherwise (one infinity, or infinities of opposite sign).
3. Otherwise it computes `o(a) - o(b)` in `i128`, takes the absolute value and converts it to
   `u64`. The conversion cannot fail for finite input; the largest result is the distance from `-MAX`
   to `MAX`.

Range and errors: every bit pattern of `f32` and `f64`. It never fails; `None` is the "no distance"
value.

Source: none that was read. The rule follows from the bit layout, which the code reads from the
type.

## ulp_size

What it calculates: the size of one unit in the last place at `x`, as if the exponent range had
no upper end.

Equation: for `|x|` in `[2^e, 2^(e+1))`, `u = 2^(max(e, emin) - p + 1)`. `p` is the precision
(53 or 24) and `emin` the smallest normal exponent (-1022 or -126).

Steps the code does:

1. `x` must be finite, else `InvalidInput` (name `x`).
2. `field` is the exponent field of `|x|` (the bits above the fraction).
3. If `field <= 1` (zero, subnormal, first normal binade), the result has bit pattern 1, the smallest
   subnormal.
4. If `field > fraction_bits`, the result is the normal number with exponent field
   `field - fraction_bits` and fraction 0.
5. Otherwise the result is the subnormal number with the single bit `field - 1` set.

Range and errors: finite `x` of `f32` or `f64`; the result is exact. The sign of `x` is ignored.

Source: none that was read.
