//! The error of a computed value in fractions of an ULP of its type, against a high-precision
//! oracle given as `f64`.
//!
//! Status: implemented. Row `FRACTIONAL-ULP-ERROR` provides this module and its test file
//! `tests/fractional.rs`, with `status: implemented` in `spec/fractional.yaml`.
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
///
/// The oracle must be finite with magnitude at most `T::MAX`, and `got` must be finite.
/// The spacing is `2^(max(e, emin) - p + 1)` for the oracle's binade exponent `e`,
/// precision `p` and minimum normal exponent `emin` of `T`. At zero it is the smallest
/// positive subnormal of `T`. Spacing is computed exactly in `f64`; the subtraction
/// rounds once before division by this power of two.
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
pub fn ulp_error<T: Float>(oracle: f64, got: T) -> Result<f64, Error> {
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
    finite_value(Float::abs(got.to_f64() - oracle) / u)
}
