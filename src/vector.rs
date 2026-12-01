//! Norm errors of vectors (for example the output of a transform): the l2 norm, the relative
//! l2 and max errors, and the largest absolute error with its index.
//!
//! Status: planned. Row `VECTOR-NORM-ERRORS` writes this module and its test file
//! `tests/vector.rs`, and sets `status: implemented` in `spec/vector.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep the signatures exactly; design point G12 of `PLAN.md`):
//!
//! ```text
//! pub fn l2_norm<T: Float>(x: &[T]) -> Result<T, Error>
//! pub fn rel_l2_error<T: Float>(expected: &[T], got: &[T]) -> Result<T, Error>
//! pub fn rel_max_error<T: Float>(expected: &[T], got: &[T]) -> Result<T, Error>
//! pub fn max_abs_error<T: Float>(expected: &[T], got: &[T]) -> Result<(T, usize), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/vector.yaml` | the four functions | `values.tsv l2_norm`, `rel_l2_error`, `rel_max_error`; `exact.tsv max_abs_error` |
//!
//! Input rules, in this order: `x` / `expected` not empty and every entry finite (name `x` or
//! `expected`); `got.len() == expected.len()` and every entry finite (name `got`). A complex
//! vector is given as its interleaved real and imaginary parts.
//!
//! Method (the fixture bounds come from a float mirror of exactly this method):
//!
//! ```text
//! d_i = got_i - expected_i (one rounding); a d_i that is not finite: Error::NoValue.
//! norm(v): m = max |v_i|; m == 0 -> 0; s = sum over i in index order of (|v_i| / m)^2
//!   (one rounding per division, square and addition); norm = m * sqrt(s) (Float::sqrt);
//!   not finite: Error::NoValue. No overflow or underflow of the squares.
//! l2_norm(x) = norm(x).
//! rel_l2_error = norm(d) / norm(expected); norm(expected) == 0 (every entry 0):
//!   InvalidInput { name: "expected", reason: "must not be all 0 for a relative error" };
//!   a quotient that is not finite: Error::NoValue.
//! rel_max_error = max |d_i| / max |expected_i|, the same rules.
//! max_abs_error = (max |d_i|, the first index of the max); exact (the rounding of d_i only).
//! ```
//!
//! `max_abs_error` rows: the value text is `<bit pattern of the max>@<index>`. The argument
//! text of a row with two vectors is `<expected list>|<got list>`.
