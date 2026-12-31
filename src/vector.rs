//! Norm errors of vectors (for example the output of a transform): the l2 norm, the relative
//! l2 and max errors, L1 measures, and largest absolute and ULP errors with their indices.
//!
//! The tests are in `tests/vector.rs`, specs
//! `spec/vector.yaml` and `spec/vector_max.yaml`).
//!
//! Functions (keep the signatures exactly; design point G12 of `PLAN.md`):
//!
//! ```text
//! pub fn l1_norm<T: Float>(x: &[T]) -> Result<T, Error>
//! pub fn rel_l1_error<T: Float>(expected: &[T], got: &[T]) -> Result<T, Error>
//! pub fn max_ulp_distance<T: Float>(expected: &[T], got: &[T]) -> Result<(u64, usize), Error>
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
//! | `spec/vector_l1.yaml` | `l1_norm`, `rel_l1_error`, `max_ulp_distance` | `tests/data/vector_l1.tsv` |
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

use crate::error::{Error, finite_value, invalid};
use crate::float::Float;

/// The input rule of the entries of one vector: every entry finite.
fn check_finite<T: Float>(name: &'static str, v: &[T]) -> Result<(), Error> {
    if v.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

/// The input rules of one vector: not empty and every entry finite.
fn check_vector<T: Float>(name: &'static str, v: &[T]) -> Result<(), Error> {
    if v.is_empty() {
        return Err(invalid(name, "must not be empty"));
    }
    check_finite(name, v)
}

/// The input rules of two vectors: `expected`, then the length and the entries of `got`.
fn check_pair<T: Float>(expected: &[T], got: &[T]) -> Result<(), Error> {
    check_vector("expected", expected)?;
    if got.len() != expected.len() {
        return Err(invalid("got", "must have the length of expected"));
    }
    check_finite("got", got)
}

/// The differences `got_i - expected_i`, each rounded once; [`Error::NoValue`] when one of
/// them is not finite.
fn differences<'a, T: Float>(
    expected: &'a [T],
    got: &'a [T],
) -> Result<impl Iterator<Item = T> + Clone + 'a, Error> {
    let d = expected.iter().zip(got).map(|(&e, &g)| g - e);
    for x in d.clone() {
        finite_value(x)?;
    }
    Ok(d)
}

/// The largest `|v_i|` (0 for no entry); the entries are finite.
fn max_abs<T: Float>(v: impl Iterator<Item = T>) -> T {
    v.map(T::abs)
        .fold(T::ZERO, |m, a| if a > m { a } else { m })
}

/// The scaled l2 norm `m sqrt(sum (|v_i| / m)^2)` of finite entries.
fn scaled_norm<T: Float>(v: impl Iterator<Item = T> + Clone) -> Result<T, Error> {
    let m = max_abs(v.clone());
    if m > T::ZERO {
        let s = v.fold(T::ZERO, |s, x| {
            let q = x.abs() / m;
            s + q * q
        });
        finite_value(m * s.sqrt())
    } else {
        Ok(T::ZERO)
    }
}

/// The input rules of a relative error: those of two vectors, then `expected` not all 0.
fn check_relative<T: Float>(expected: &[T], got: &[T]) -> Result<(), Error> {
    check_pair(expected, got)?;
    if max_abs(expected.iter().copied()) > T::ZERO {
        Ok(())
    } else {
        Err(invalid(
            "expected",
            "must not be all 0 for a relative error",
        ))
    }
}

/// The l2 norm of `x`: `m sqrt(sum (|x_i| / m)^2)` with `m` the largest `|x_i|`, and 0 when
/// every entry is 0. The squares do not overflow or underflow. A complex vector is given as
/// its interleaved real and imaginary parts.
/// Use it to get the length of a vector without overflow.
///
/// Input rules: `x` is not empty and every entry is finite.
///
/// # How it fits
///
/// It is the base of [`rel_l2_error`]; the sum form is [`l1_norm`]. See also [Euclidean norm](https://en.wikipedia.org/wiki/Norm_(mathematics)#Euclidean_norm).
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `x`) when `x` is empty or an entry is NaN or infinite;
/// [`Error::NoValue`] when the norm is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_verify::vector::l2_norm;
/// assert_eq!(l2_norm(&[3.0_f64, -4.0]), Ok(5.0));
/// assert!(l2_norm(&[f32::MAX, f32::MAX]).is_err());
/// ```
///
/// # References
///
/// - Method: `docs/methods/vector.md#l2_norm`.
/// - Source: none; the method section states the definition.
pub fn l2_norm<T: Float>(x: &[T]) -> Result<T, Error> {
    check_vector("x", x)?;
    scaled_norm(x.iter().copied())
}

/// The relative l2 error `norm(got - expected) / norm(expected)`, with the norm of
/// [`l2_norm`] and each difference rounded once.
/// Use it to measure the whole-vector error in the l2 sense.
///
/// Input rules, in this order: `expected` is not empty and finite; `got` has the same length
/// and is finite; `expected` is not all 0.
///
/// # How it fits
///
/// It uses [`l2_norm`]; the other forms are [`rel_l1_error`] and [`rel_max_error`]. See also [relative change and difference](https://en.wikipedia.org/wiki/Relative_change_and_difference).
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `expected` or `got`) when an input rule fails;
/// [`Error::NoValue`] when a difference, a norm or the quotient is not a finite value of the
/// type.
///
/// # Examples
///
/// ```
/// use ricemath_verify::vector::rel_l2_error;
/// assert_eq!(rel_l2_error(&[3.0_f64, 4.0], &[3.0, 4.0]), Ok(0.0));
/// assert!(rel_l2_error(&[0.0_f64], &[1.0]).is_err());
/// ```
///
/// # References
///
/// - Method: `docs/methods/vector.md#rel_l2_error`.
/// - Source: none; the method section states the definition.
pub fn rel_l2_error<T: Float>(expected: &[T], got: &[T]) -> Result<T, Error> {
    check_relative(expected, got)?;
    let numerator = scaled_norm(differences(expected, got)?)?;
    let denominator = scaled_norm(expected.iter().copied())?;
    finite_value(numerator / denominator)
}

/// The relative max error `max |got_i - expected_i| / max |expected_i|`, each difference
/// rounded once.
/// Use it to measure the worst entry of a vector, scaled by the largest expected entry.
///
/// Input rules, in this order: `expected` is not empty and finite; `got` has the same length
/// and is finite; `expected` is not all 0.
///
/// # How it fits
///
/// The absolute form is [`max_abs_error`]; the l2 form is [`rel_l2_error`]. See also [uniform norm](https://en.wikipedia.org/wiki/Uniform_norm).
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `expected` or `got`) when an input rule fails;
/// [`Error::NoValue`] when a difference or the quotient is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_verify::vector::rel_max_error;
/// assert_eq!(rel_max_error(&[3.0_f64, 4.0], &[3.0, 4.0]), Ok(0.0));
/// assert!(rel_max_error(&[0.0_f64], &[1.0]).is_err());
/// ```
///
/// # References
///
/// - Method: `docs/methods/vector.md#rel_max_error`.
/// - Source: none; the method section states the definition.
pub fn rel_max_error<T: Float>(expected: &[T], got: &[T]) -> Result<T, Error> {
    check_relative(expected, got)?;
    let numerator = max_abs(differences(expected, got)?);
    finite_value(numerator / max_abs(expected.iter().copied()))
}

/// The largest absolute error `max |got_i - expected_i|` and the first index where it
/// occurs. The only rounding is that of each difference.
/// Use it to find the worst entry and where it is.
///
/// Input rules, in this order: `expected` is not empty and finite; `got` has the same length
/// and is finite. An `expected` of only 0 is allowed.
///
/// # How it fits
///
/// The scaled form is [`rel_max_error`]; the ULP form is [`max_ulp_distance`]. See also [uniform norm](https://en.wikipedia.org/wiki/Uniform_norm).
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `expected` or `got`) when an input rule fails;
/// [`Error::NoValue`] when a difference is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_verify::vector::max_abs_error;
/// assert_eq!(max_abs_error(&[1.0_f64, 2.0, 3.0], &[1.5, 2.0, 2.5]), Ok((0.5, 0)));
/// ```
///
/// # References
///
/// - Method: `docs/methods/vector.md#max_abs_error`.
/// - Source: none; the method section states the definition.
pub fn max_abs_error<T: Float>(expected: &[T], got: &[T]) -> Result<(T, usize), Error> {
    check_pair(expected, got)?;
    let d = differences(expected, got)?;
    Ok(d.map(T::abs).enumerate().fold(
        (T::ZERO, 0),
        |best, (i, a)| {
            if a > best.0 { (a, i) } else { best }
        },
    ))
}

/// The sum of absolute entries, added in index order with one rounding per addition.
/// # How it fits
/// Use it to add up the sizes of all entries.
///
/// It is the base of [`rel_l1_error`]; the l2 form is [`l2_norm`]. See also [taxicab geometry](https://en.wikipedia.org/wiki/Taxicab_geometry).
///
/// # Errors
/// [`Error::InvalidInput`] for empty/nonfinite `x`; [`Error::NoValue`] for a nonfinite sum.
/// # Examples
/// ```
/// assert_eq!(ricemath_verify::vector::l1_norm(&[3.0_f64, -4.0]), Ok(7.0));
/// ```
///
/// # References
///
/// - Method: `docs/methods/vector.md#l1_norm`.
/// - Source: none; the method section states the definition.
pub fn l1_norm<T: Float>(x: &[T]) -> Result<T, Error> {
    check_vector("x", x)?;
    sum_abs(x.iter().copied())
}
/// Sum absolute values of finite entries in index order.
fn sum_abs<T: Float>(v: impl Iterator<Item = T>) -> Result<T, Error> {
    finite_value(v.fold(T::ZERO, |s, x| s + x.abs()))
}
/// L1 of rounded differences divided by L1 of `expected`, both summed in type and index order.
/// # How it fits
/// Use it to measure the whole-vector error in the l1 sense.
///
/// It uses [`l1_norm`]; the other forms are [`rel_l2_error`] and [`rel_max_error`]. See also [norm](https://en.wikipedia.org/wiki/Norm_(mathematics)).
///
/// # Errors
/// [`Error::InvalidInput`] for empty or nonfinite `expected`, a different length or
/// nonfinite `got`, then all-zero `expected`, checked in that order;
/// [`Error::NoValue`] for a nonfinite difference, sum or quotient.
/// # Examples
/// ```
/// assert_eq!(ricemath_verify::vector::rel_l1_error(&[2.0_f32], &[3.0]), Ok(0.5));
/// ```
///
/// # References
///
/// - Method: `docs/methods/vector.md#rel_l1_error`.
/// - Source: none; the method section states the definition.
pub fn rel_l1_error<T: Float>(expected: &[T], got: &[T]) -> Result<T, Error> {
    check_relative(expected, got)?;
    let numerator = sum_abs(differences(expected, got)?)?;
    let denominator = sum_abs(expected.iter().copied())?;
    finite_value(numerator / denominator)
}
/// The largest ULP distance and its first index; signed zeros have distance zero.
/// # How it fits
/// Use it to find the worst entry in steps of the type, and where it is.
///
/// The single-pair form is [`crate::ulp::ulp_distance`]; the real-number form is [`crate::fractional::max_ulp_error`]. See also [unit in the last place](https://en.wikipedia.org/wiki/Unit_in_the_last_place).
///
/// # Errors
/// [`Error::InvalidInput`] for empty or nonfinite `expected`, then a different length
/// or nonfinite `got`; [`Error::NoValue`] if a finite pair has no ULP distance.
/// # Examples
/// ```
/// assert_eq!(ricemath_verify::vector::max_ulp_distance(&[0.0_f64], &[-0.0]), Ok((0, 0)));
/// ```
///
/// # References
///
/// - Method: `docs/methods/vector.md#max_ulp_distance`.
/// - Source: none; the method section states the definition.
pub fn max_ulp_distance<T: Float>(expected: &[T], got: &[T]) -> Result<(u64, usize), Error> {
    check_pair(expected, got)?;
    let mut best = (0, 0);
    for (i, (&e, &g)) in expected.iter().zip(got).enumerate() {
        let d = crate::ulp::ulp_distance(e, g).ok_or(Error::NoValue {
            reason: "finite pair has no ULP distance",
        })?;
        if d > best.0 {
            best = (d, i);
        }
    }
    Ok(best)
}

#[rustfmt::skip]
#[path = "generated/vector.rs"]
mod forms;
pub use forms::*;
