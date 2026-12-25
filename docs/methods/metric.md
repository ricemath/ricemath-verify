# Methods of src/metric.rs

The functions `class`, `class_match`, `abs_error` and `rel_error` name IEEE Std 754-2019 in the spec
as their only source. Nobody read that standard, and it is a paid standard. They stay in the gap
list: only a paid standard; closed by the owner's decision of 2026-12-25. Their result does not
change in this row.

## class

What it calculates: the class of a float as one of nine values: NaN, and for each sign infinite,
normal, subnormal and zero.

Steps the code does:

1. Take the sign bit and `a = |x|`.
2. NaN gives `Nan` (the sign is ignored). A non-finite value gives `NegInfinite` or `PosInfinite`.
3. Bit pattern of `a` equal to 0 gives a zero. `a < MIN_POSITIVE` gives a subnormal. All other
   values are normal.
4. The sign bit chooses the negative or the positive class.

Range and errors: every bit pattern; it never fails.

Source: none that was read.

## class_match

What it calculates: whether `got` has the class that `expected` demands.

Steps the code does:

1. `expected` NaN: true when `got` is NaN.
2. `expected` infinite or a zero (either sign): true when the two bit patterns are equal. So `+0`
   and `-0` differ, and so do the two infinities.
3. Otherwise (a finite non-zero value): true when `got` is finite.

Range and errors: every bit pattern; it never fails.

Source: none that was read.

## abs_error

What it calculates: `|got - expected|` in the type of the input.

Equation: `err = |g - e|`, in the unit of the values. The subtraction rounds once in the type.

Steps the code does: `expected` and `got` must be finite (`InvalidInput`, names `expected`, `got`);
it computes `(g - e).abs()`; a result that is not finite (overflow) gives `NoValue`.

Range and errors: finite inputs; `InvalidInput` and `NoValue` as above.

Source: none that was read.

## rel_error

What it calculates: the error as a share of the expected value.

Equation: `err = |g - e| / |e|` (a number without unit).

Steps the code does:

1. Both inputs must be finite (`InvalidInput`).
2. `expected` with bit pattern 0 (`+0` or `-0`) gives `InvalidInput` (name `expected`).
3. `d = |g - e|`. If `d` is finite, the result is `d / |e|`.
4. If `d` overflowed, the code halves both inputs and computes `|g/2 - e/2| / |e| * 2`, the same
   value with no overflow.
5. A result that is not finite gives `NoValue`.

Range and errors: finite inputs, `expected` not zero.

Source: none that was read.

## Class::name

What it returns: the fixed text of a class: `nan`, `-inf`, `-normal`, `-subnormal`, `-zero`, `+zero`,
`+subnormal`, `+normal`, `+inf`. The code is a `match` with one text for each variant. The texts are
a definition of this crate. No error is possible.
