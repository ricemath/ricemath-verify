//! The error of a computed value in fractions of an ULP of its type, against a high-precision
//! oracle given as `f64`.
//!
//! The tests are in `tests/fractional.rs`, and the specification is in `spec/fractional.yaml`.
//!
//! Function to write (keep the signature exactly; design point G13 of `PLAN.md`):
//!
//! ```text
//! pub fn ulp_error<T: Float>(oracle: f64, got: T) -> Result<f64, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/fractional.yaml` | `ulp_error` | `values.tsv ulp_error` |
//! | `spec/fractional_signed.yaml` | `signed_ulp_error`, `max_ulp_error` | `fractional_signed.tsv signed_ulp_error` |
//!
//! Input rules, in this order: `oracle` finite and `|oracle| <= T::MAX` (name `oracle`);
//! `got` finite (name `got`).
//!
//! Method:
//!
//! ```text
//! u = the ULP of T at |oracle|: 2^(max(e, emin) - p + 1) for 2^e <= |oracle| < 2^(e+1),
//!     p = T::MANTISSA_DIGITS, emin = -1022 (f64) or -126 (f32); the smallest positive
//!     subnormal value of T for oracle = 0. u is a power of two, exact in f64 (use
//!     Float::frexp and Float::ldexp on f64, not a logarithm).
//! result = |got.to_f64() - oracle| / u, in f64: one rounding (the subtraction); the
//!     division by a power of two is exact. Not finite: Error::NoValue.
//! ```
//!
//! For `T = f32` the subtraction is exact (an f32 value minus an f64 value near it), so the
//! result is the exact error in f32 ULP.

use crate::error::{Error, finite_input, finite_value, invalid};
use crate::float::Float;

/// The error `|got.to_f64() - oracle| / u`, where `u` is the ULP of `T` at `|oracle|`.
/// Use it to say how far a result is from the oracle in steps of the type.
///
/// The oracle must be finite with magnitude at most `T::MAX`, and `got` must be finite.
/// The spacing is `2^(max(e, emin) - p + 1)` for the oracle's binade exponent `e`,
/// precision `p` and minimum normal exponent `emin` of `T`. At zero it is the smallest
/// positive subnormal of `T`. Spacing is computed exactly in `f64`; the subtraction
/// rounds once before division by this power of two.
///
/// # How it fits
///
/// The signed form is [`signed_ulp_error`]; the worst of a vector is [`max_ulp_error`]; the whole-number distance is [`crate::ulp::ulp_distance`]. See also [unit in the last place](https://en.wikipedia.org/wiki/Unit_in_the_last_place).
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `oracle`) when the oracle is not finite or its magnitude
/// exceeds `T::MAX`; then (name `got`) when `got` is not finite. [`Error::NoValue`] when
/// the subtraction or the final result is not finite in `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_verify::fractional::ulp_error;
/// assert_eq!(ulp_error(1.0, 1.0_f64 + f64::EPSILON), Ok(1.0));
/// assert_eq!(ulp_error(1.0 + f64::from(f32::EPSILON) / 4.0, 1.0_f32), Ok(0.25));
/// ```
///
/// # References
///
/// - Method: `docs/methods/fractional.md#ulp_error`.
/// - Source: none; the method section states the definition.
pub fn ulp_error<T: Float>(oracle: f64, got: T) -> Result<f64, Error> {
    let (oracle, got, u) = checked_spacing(oracle, got)?;
    finite_value(Float::abs(got - oracle) / u)
}

/// The signed error `(got.to_f64() - oracle) / u`, where `u` is the ULP of `T` at `|oracle|`.
/// Use it when the direction of the error matters.
///
/// Same input rules and spacing as [`ulp_error`]; the sign tells whether `got` is above
/// (positive) or below (negative) the oracle.
///
/// # How it fits
///
/// The absolute form is [`ulp_error`]. It uses [`crate::ulp::ulp_size`] for the step. See also [unit in the last place](https://en.wikipedia.org/wiki/Unit_in_the_last_place).
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `oracle`) when the oracle is not finite or its magnitude
/// exceeds `T::MAX`; then (name `got`) when `got` is not finite. [`Error::NoValue`] when
/// the subtraction or the final result is not finite in `f64`.
///
/// # Examples
///
/// ```
/// use ricemath_verify::fractional::signed_ulp_error;
/// assert_eq!(signed_ulp_error(1.0, 1.0_f64 - f64::EPSILON / 2.0), Ok(-0.5));
/// assert_eq!(signed_ulp_error(1.0, 1.0_f64 + f64::EPSILON), Ok(1.0));
/// ```
///
/// # References
///
/// - Method: `docs/methods/fractional.md#signed_ulp_error`.
/// - Source: none; the method section states the definition.
pub fn signed_ulp_error<T: Float>(oracle: f64, got: T) -> Result<f64, Error> {
    let (oracle, got, u) = checked_spacing(oracle, got)?;
    finite_value((got - oracle) / u)
}

/// The largest [`ulp_error`] of a vector, with the first index where it occurs.
/// Use it to get one worst-case number for a whole vector of results.
///
/// `oracle` must not be empty (name `oracle`), and `got` must have the same length (name
/// `got`). Each pair is measured by [`ulp_error`] in index order; its errors pass through.
///
/// # How it fits
///
/// It repeats [`ulp_error`] for each entry; the integer version is [`crate::vector::max_ulp_distance`]. See also [unit in the last place](https://en.wikipedia.org/wiki/Unit_in_the_last_place).
///
/// # Errors
///
/// [`Error::InvalidInput`] as above; the first error of an entry, as [`ulp_error`] gives it.
///
/// # Examples
///
/// ```
/// use ricemath_verify::fractional::max_ulp_error;
/// assert_eq!(max_ulp_error(&[1.0, 1.0], &[1.0_f64, 1.0 + f64::EPSILON]), Ok((1.0, 1)));
/// ```
///
/// # References
///
/// - Method: `docs/methods/fractional.md#max_ulp_error`.
/// - Source: none; the method section states the definition.
pub fn max_ulp_error<T: Float>(oracle: &[f64], got: &[T]) -> Result<(f64, usize), Error> {
    if oracle.is_empty() {
        return Err(invalid("oracle", "must not be empty"));
    }
    if got.len() != oracle.len() {
        return Err(invalid("got", "length must equal the length of oracle"));
    }
    let mut best: Option<(f64, usize)> = None;
    for (index, (&o, &g)) in oracle.iter().zip(got).enumerate() {
        let error = ulp_error(o, g)?;
        if best.is_none_or(|(largest, _)| error > largest) {
            best = Some((error, index));
        }
    }
    best.ok_or_else(|| invalid("oracle", "must not be empty"))
}

/// Checks the inputs (rules of [`ulp_error`]) and returns `(oracle, got as f64, u)`.
fn checked_spacing<T: Float>(oracle: f64, got: T) -> Result<(f64, f64, f64), Error> {
    let oracle = finite_input("oracle", oracle)?;
    let magnitude = Float::abs(oracle);
    if magnitude > T::MAX.to_f64() {
        return Err(invalid(
            "oracle",
            "magnitude must not exceed the maximum of the type",
        ));
    }
    let got = finite_input("got", got)?;
    let (emin, precision) = if T::BITS == 64 {
        (-1022, 53)
    } else {
        (-126, 24)
    };
    let exponent = if magnitude == 0.0 {
        emin
    } else {
        (Float::frexp(magnitude).1 - 1).max(emin)
    };
    let u = Float::ldexp(1.0_f64, exponent - precision + 1);
    Ok((oracle, got.to_f64(), u))
}

#[rustfmt::skip]
#[path = "generated/fractional.rs"]
mod forms;
pub use forms::*;
