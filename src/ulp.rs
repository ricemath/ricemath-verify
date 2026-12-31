//! ULP measures from the bit patterns: the distance in units in the last place between two
//! values, and the size of one unit in the last place of a value.
//!
//! Design point G4 (`PLAN.md`). Both functions work on the bit
//! pattern only, so they are exact and the same on every platform. The sign and payload bits of
//! a NaN can differ between platforms; that is not part of this claim.
//!
//! The ordered line: the values of a type, from the largest negative finite value to the
//! largest finite value, in their numeric order. `+0` and `-0` are ONE point of the line (they
//! are equal numbers); the sign of a zero is a class question ([`crate::metric::class_match`]).
//! The ULP distance of two finite values is the number of steps between them on this line.
//! An infinity is not a point of the line, and a NaN is not a number: their distance is
//! `None`, except that equal infinities have distance 0.

use crate::error::{Error, finite_input};
use crate::float::Float;

/// The position of the finite value `x` on the ordered line (0 for both zeros).
fn ordinal<T: Float>(x: T) -> i128 {
    let magnitude = i128::from(x.abs().to_bits_u64());
    if x.is_sign_negative() {
        -magnitude
    } else {
        magnitude
    }
}

/// The number of steps between `a` and `b` on the ordered line of the type.
/// Use it to count how many representable values lie between two results.
///
/// Rules (design point G4): `+0` and `-0` are one point, so their distance is 0, and the
/// distance from the smallest positive subnormal value to the smallest negative one is 2.
/// `None` when `a` or `b` is NaN (any payload), when exactly one of them is infinite, or when
/// they are infinities of opposite sign; `Some(0)` for equal infinities. The largest result is
/// the distance from `-MAX` to `MAX` (`0xFFDF_FFFF_FFFF_FFFE` for `f64`), so every distance
/// fits in `u64`. The function is symmetric: `ulp_distance(a, b) == ulp_distance(b, a)`.
///
/// # How it fits
///
/// The size of one step is [`ulp_size`]; the error as a real number is [`crate::fractional::ulp_error`]. See also [unit in the last place](https://en.wikipedia.org/wiki/Unit_in_the_last_place).
///
/// # Examples
///
/// ```
/// use ricemath_verify::ulp::ulp_distance;
/// assert_eq!(ulp_distance(1.0_f64, 1.0 + f64::EPSILON), Some(1));
/// assert_eq!(ulp_distance(0.0_f32, -0.0), Some(0));
/// assert_eq!(ulp_distance(f64::MAX, f64::INFINITY), None);
/// ```
///
/// # References
///
/// - Method: `docs/methods/ulp.md#ulp_distance`.
/// - Source: `ieee754-2019`, locator missing, read none.
/// - Gap: only a paid standard; closed by the owner's decision of 2026-12-25.
#[must_use]
pub fn ulp_distance<T: Float>(a: T, b: T) -> Option<u64> {
    if a.is_nan() || b.is_nan() {
        return None;
    }
    if !a.is_finite() || !b.is_finite() {
        return (a.to_bits_u64() == b.to_bits_u64()).then_some(0);
    }
    u64::try_from((ordinal(a) - ordinal(b)).abs()).ok()
}

/// The size of one unit in the last place of `x`: the distance from `|x|` to the next value
/// of larger magnitude, as if the exponent range had no upper end.
/// Use it to learn how big one step of the type is at a value.
///
/// For `x` in the binade `[2^e, 2^(e+1))` the result is `2^(e - p + 1)` (`p` the
/// [`Float::MANTISSA_DIGITS`]); for a subnormal value or a zero it is the smallest positive
/// subnormal value. The result is exact. `ulp_size(MAX)` is `2^971` for `f64` and `2^104` for
/// `f32` (finite). The sign of `x` does not change the result.
///
/// # How it fits
///
/// The count of steps is [`ulp_distance`]. See also [unit in the last place](https://en.wikipedia.org/wiki/Unit_in_the_last_place).
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `x`) when `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_verify::ulp::ulp_size;
/// assert_eq!(ulp_size(1.0_f64), Ok(f64::EPSILON));
/// assert_eq!(ulp_size(-3.0_f32), Ok(2.0 * f32::EPSILON));
/// assert_eq!(ulp_size(0.0_f64), Ok(f64::from_bits(1)));
/// ```
///
/// # References
///
/// - Method: `docs/methods/ulp.md#ulp_size`.
/// - Source: `ieee754-2019`, locator missing, read none.
/// - Gap: only a paid standard; closed by the owner's decision of 2026-12-25.
pub fn ulp_size<T: Float>(x: T) -> Result<T, Error> {
    let x = finite_input("x", x)?;
    let fraction_bits = u64::from(T::MANTISSA_DIGITS - 1);
    let field = x.abs().to_bits_u64() >> fraction_bits;
    let bits = if field <= 1 {
        // A zero, a subnormal value or the first normal binade: the smallest subnormal step.
        1
    } else if field > fraction_bits {
        // The step is a normal number: biased exponent field - fraction bits, fraction 0.
        (field - fraction_bits) << fraction_bits
    } else {
        // The step is a subnormal number: one bit of the fraction field.
        1 << (field - 1)
    };
    Ok(T::from_bits_u64(bits))
}

#[rustfmt::skip]
#[path = "generated/ulp.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{ordinal, ulp_distance, ulp_size};
    use crate::float::Float;

    #[test]
    fn ordinal_joins_the_zeros() {
        assert_eq!(ordinal(0.0_f64), 0);
        assert_eq!(ordinal(-0.0_f64), 0);
        assert_eq!(ordinal(f32::from_bits(1)), 1);
        assert_eq!(ordinal(-f32::from_bits(1)), -1);
    }

    #[test]
    fn steps_at_the_edges() {
        let tiny = f64::from_bits(1);
        assert_eq!(ulp_distance(tiny, -tiny), Some(2));
        assert_eq!(
            ulp_distance(-f64::MAX, f64::MAX),
            Some(0xFFDF_FFFF_FFFF_FFFE)
        );
        assert_eq!(ulp_distance(f32::INFINITY, f32::INFINITY), Some(0));
        assert_eq!(ulp_distance(f32::INFINITY, f32::NEG_INFINITY), None);
        assert_eq!(ulp_distance(f64::NAN, f64::NAN), None);
    }

    #[test]
    fn sizes_at_the_binade_edges() {
        assert_eq!(ulp_size(f64::MIN_POSITIVE), Ok(f64::from_bits(1)));
        assert_eq!(ulp_size(2.0 * f64::MIN_POSITIVE), Ok(f64::from_bits(2)));
        assert_eq!(ulp_size(f32::MAX), Ok(<f32 as Float>::ldexp(1.0, 104)));
        assert_eq!(ulp_size(f64::MAX), Ok(<f64 as Float>::ldexp(1.0, 971)));
        assert!(ulp_size(f32::NAN).is_err());
    }
}
