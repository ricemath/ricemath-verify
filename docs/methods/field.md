# Methods of src/field.rs

## parse_f64

What it does: reads a float from text with the grammar of the Rust standard library `str::parse`
for `f64`. The code calls `text.parse()`; a failure becomes `InvalidInput` (name `text`, reason
`invalid f64 text`). The grammar is not written in this crate and the library source was not read.
The valid range is every text that `str::parse::<f64>` accepts; the result is the nearest `f64`
under the rounding of that function.

## parse_expect

What it does: reads the expectation token of a fixture row into `Expect`.

Steps the code does:

1. `-` gives `Value`; `NoValue` gives `NoValue`; `Io` gives `Io`.
2. `InvalidInput:<name>` gives `InvalidInput(name)` when `name` is not empty and has only ASCII
   letters, digits and `_`.
3. `Format:<n>` gives `Format(n)` when `n` has only ASCII digits, does not start with `0` and fits
   in `usize`.
4. Everything else gives `InvalidInput` (name `text`, reason `invalid expectation token`).

The token set is a definition of the fixture format of this repository.

## list

What it does: splits a list field of a fixture row.

Steps: the separator must be `,` or `;`, else `InvalidInput` (name `separator`). The text `-` is the
empty list. Otherwise the text is split at the separator; any empty item gives `InvalidInput`
(name `text`). The result is an iterator over the items; it makes no copy.

## write_repr_f64

What it writes: a float as text in the form of the Python `repr` (the oracle named in the spec).

Equation of the choice: let `x = m * 10^k` be the shortest-digit form that the Rust formatter
`{:e}` gives. If `-4 <= k < 16`, the text is the positional form of `{}`; when `k` is not smaller than
the number of fraction digits, `.0` is added. Otherwise the text is `<mantissa>e<sign><two or more digits>`
(`{mantissa}e{k:+03}`).

Steps the code does:

1. NaN writes `nan`. An infinity writes `inf` or `-inf`.
2. The value is written with `{:e}` into a buffer of 32 bytes; if the text does not fit, the
   writer returns `fmt::Error`.
3. The text is split at `e` into mantissa and exponent `k`; the branch above writes the result.

The shortest digits are the digits of the Rust standard library. No source for that rule was read, so
the function is in the gap list (see `docs/missing-citations.txt`). `write_repr_f32` is the same code
for `f32`.

## write_repr_f32

Same as `write_repr_f64` with an `f32` input; see the entry above. It has no section of its own.
