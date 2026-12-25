# Methods of src/fractional.rs

The three functions share one helper that finds the spacing `u` at the oracle value.

Spacing rule (the helper): `oracle` must be finite (`InvalidInput`, name `oracle`) and
`|oracle| <= MAX` of the type, else `InvalidInput`; `got` must be finite (`InvalidInput`, name `got`).
With `e = frexp(|oracle|).exponent - 1` (the binade `[2^e, 2^(e+1))`), `emin` the smallest normal
exponent (-1022 or -126) and `p` the precision (53 or 24): `u = 2^(max(e, emin) - p + 1)`, and
`u = 2^(emin - p + 1)` for an oracle of 0. `got` is widened to `f64` (exact).

## ulp_error

What it calculates: the error of `got` against an exact reference, in units of one ULP at the
reference. Equation: `|got - oracle| / u`. The units are ULP (a real number, not a whole number).
Steps: the spacing rule, then one subtraction and one division in `f64`; a result that is not finite
gives `NoValue`. The definition is the one in the spec ("written from the definition"); no source text
was read.

## signed_ulp_error

The same as `ulp_error` without the absolute value: `(got - oracle) / u`. A negative result means
`got` is below the oracle. The same range and errors.

## max_ulp_error

What it calculates: the largest `ulp_error` over two lists and the index of that value.
Steps: `oracle` empty gives `InvalidInput` (name `oracle`); lengths differ give `InvalidInput`
(name `got`); then for each index it computes `ulp_error` (an error stops the loop) and keeps the
first index with the strictly largest value. The result is `(error, index)`.
