//! Error metrics of one case: the absolute and the relative error, the class of a value, and
//! the class match of an expected and a computed value.
//!
//! Design points G4 and G5 (`PLAN.md`).

use crate::error::{Error, finite_input, finite_value};
use crate::float::Float;

/// The class of a value, from its bit pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Class {
    /// Not a number (any payload, any sign).
    Nan,
    /// The negative infinity.
    NegInfinite,
    /// A negative normal value.
    NegNormal,
    /// A negative subnormal value.
    NegSubnormal,
    /// The negative zero.
    NegZero,
    /// The positive zero.
    PosZero,
    /// A positive subnormal value.
    PosSubnormal,
    /// A positive normal value.
    PosNormal,
    /// The positive infinity.
    PosInfinite,
}

impl Class {
    /// The name of the class as in the fixture files (`nan`, `-inf`, `-normal`,
    /// `-subnormal`, `-zero`, `+zero`, `+subnormal`, `+normal`, `+inf`).
    ///
    /// # References
    ///
    /// - Method: `docs/methods/metric.md#classname`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Nan => "nan",
            Self::NegInfinite => "-inf",
            Self::NegNormal => "-normal",
            Self::NegSubnormal => "-subnormal",
            Self::NegZero => "-zero",
            Self::PosZero => "+zero",
            Self::PosSubnormal => "+subnormal",
            Self::PosNormal => "+normal",
            Self::PosInfinite => "+inf",
        }
    }
}

/// The class of `x`.
/// Use it to sort a value into zero, finite, infinite or NaN.
///
/// # How it fits
///
/// [`class_match`] compares two classes; [`abs_error`] and [`rel_error`] need finite values. See also [IEEE 754](https://en.wikipedia.org/wiki/IEEE_754).
///
/// # Examples
///
/// ```
/// use ricemath_verify::metric::{Class, class};
/// assert_eq!(class(-0.0_f64), Class::NegZero);
/// assert_eq!(class(f32::from_bits(1)), Class::PosSubnormal);
/// assert_eq!(class(-f64::NAN), Class::Nan);
/// ```
///
/// # References
///
/// - Method: `docs/methods/metric.md#class`.
/// - Source: `ieee754-2019`, locator missing, read none.
/// - Gap: only a paid standard; closed by the owner's decision of 2026-12-25.
#[must_use]
pub fn class<T: Float>(x: T) -> Class {
    let negative = x.is_sign_negative();
    let a = x.abs();
    let (neg, pos) = if x.is_nan() {
        (Class::Nan, Class::Nan)
    } else if !x.is_finite() {
        (Class::NegInfinite, Class::PosInfinite)
    } else if a.to_bits_u64() == 0 {
        (Class::NegZero, Class::PosZero)
    } else if a < T::MIN_POSITIVE {
        (Class::NegSubnormal, Class::PosSubnormal)
    } else {
        (Class::NegNormal, Class::PosNormal)
    };
    if negative { neg } else { pos }
}

/// True when `got` is in the class that `expected` asks for (design point G5).
/// Use it when only the kind of value matters, not its size.
///
/// Rules: an expected NaN needs a NaN (the payload and the sign of a NaN are not compared); an
/// expected infinity needs the same infinity; an expected zero needs a zero of the same sign;
/// an expected finite value that is not zero needs a finite value (its size is a question of
/// the tolerance, not of the class).
///
/// # How it fits
///
/// It uses [`class`]; for the size of an error use [`abs_error`] or [`crate::ulp::ulp_distance`]. See also [IEEE 754](https://en.wikipedia.org/wiki/IEEE_754).
///
/// # Examples
///
/// ```
/// use ricemath_verify::metric::class_match;
/// assert!(class_match(f64::NAN, -f64::NAN));
/// assert!(!class_match(0.0_f32, -0.0));
/// assert!(class_match(1.0_f64, 0.0));
/// assert!(!class_match(1.0_f64, f64::INFINITY));
/// ```
///
/// # References
///
/// - Method: `docs/methods/metric.md#class_match`.
/// - Source: `ieee754-2019`, locator missing, read none.
/// - Gap: only a paid standard; closed by the owner's decision of 2026-12-25.
#[must_use]
pub fn class_match<T: Float>(expected: T, got: T) -> bool {
    if expected.is_nan() {
        got.is_nan()
    } else if !expected.is_finite() || expected.abs().to_bits_u64() == 0 {
        expected.to_bits_u64() == got.to_bits_u64()
    } else {
        got.is_finite()
    }
}

/// The absolute error `|got - expected|`, rounded once to the type.
/// Use it to measure how far a result is from the expected value in the units of the value.
///
/// The subtraction of two values of the type is rounded once (IEEE 754, to nearest), so the
/// result is the correctly rounded absolute error; a difference of two subnormal values is
/// exact.
///
/// # How it fits
///
/// The scaled form is [`rel_error`]; tiers use it through [`crate::tolerance::check`]. See also [approximation error](https://en.wikipedia.org/wiki/Approximation_error).
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `expected`, then `got`) when an argument is NaN or infinite;
/// [`Error::NoValue`] when the error is larger than the largest finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_verify::metric::abs_error;
/// assert_eq!(abs_error(1.0_f64, 1.5), Ok(0.5));
/// assert!(abs_error(f32::MAX, -f32::MAX).is_err());
/// ```
///
/// # References
///
/// - Method: `docs/methods/metric.md#abs_error`.
/// - Source: `ieee754-2019`, locator missing, read none.
/// - Gap: only a paid standard; closed by the owner's decision of 2026-12-25.
pub fn abs_error<T: Float>(expected: T, got: T) -> Result<T, Error> {
    let e = finite_input("expected", expected)?;
    let g = finite_input("got", got)?;
    finite_value((g - e).abs())
}

/// The relative error `|got - expected| / |expected|`.
/// Use it to measure the error as a share of the expected value.
///
/// Method (design point G5): `d = |got - expected|` (one rounding); when `d` overflows,
/// `d = |got / 2 - expected / 2|` (the halves are exact, because the overflow needs a value
/// of size at least `2^970` for `f64`) and the quotient is doubled. Two roundings at most:
/// the result is within `2 eps` of the exact value, relative (`PLAN.md`, the bound of the
/// fixture rows is `4 eps`).
///
/// # How it fits
///
/// The unscaled form is [`abs_error`]; [`crate::tolerance::min_rel`] finds the smallest bound that passes. See also [relative error](https://en.wikipedia.org/wiki/Approximation_error).
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `expected`, then `got`) when an argument is NaN or infinite,
/// and (name `expected`) when `expected` is 0: the relative error of an expected 0 has no
/// value; use [`abs_error`]. [`Error::NoValue`] when the result is larger than the largest
/// finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_verify::metric::rel_error;
/// assert_eq!(rel_error(4.0_f64, 5.0), Ok(0.25));
/// assert!(rel_error(0.0_f32, 1e-30).is_err());
/// ```
///
/// # References
///
/// - Method: `docs/methods/metric.md#rel_error`.
/// - Source: `ieee754-2019`, locator missing, read none.
/// - Gap: only a paid standard; closed by the owner's decision of 2026-12-25.
pub fn rel_error<T: Float>(expected: T, got: T) -> Result<T, Error> {
    let e = finite_input("expected", expected)?;
    let g = finite_input("got", got)?;
    if e.abs().to_bits_u64() == 0 {
        return Err(crate::error::invalid(
            "expected",
            "must not be 0 for a relative error; use abs_error",
        ));
    }
    let d = (g - e).abs();
    if d.is_finite() {
        finite_value(d / e.abs())
    } else {
        let half = T::ONE / T::TWO;
        finite_value((g * half - e * half).abs() / e.abs() * T::TWO)
    }
}

#[rustfmt::skip]
#[path = "generated/metric.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{Class, abs_error, class, class_match, rel_error};
    use crate::error::Error;

    #[test]
    fn classes_of_the_edges() {
        assert_eq!(class(f64::MIN_POSITIVE), Class::PosNormal);
        assert_eq!(class(-f32::from_bits(0x007F_FFFF)), Class::NegSubnormal);
        assert_eq!(class(f32::NEG_INFINITY), Class::NegInfinite);
        assert_eq!(class(f64::from_bits(0x7FF0_0000_0000_0001)), Class::Nan);
        assert_eq!(Class::PosZero.name(), "+zero");
        assert_eq!(Class::NegInfinite.name(), "-inf");
    }

    #[test]
    fn class_rules() {
        assert!(class_match(f64::INFINITY, f64::INFINITY));
        assert!(!class_match(f64::INFINITY, f64::MAX));
        assert!(!class_match(-0.0_f64, 0.0));
        assert!(class_match(-0.0_f64, -0.0));
        assert!(!class_match(2.0_f32, f32::NAN));
    }

    #[test]
    fn overflow_paths() {
        assert_eq!(rel_error(f64::MAX, -f64::MAX), Ok(2.0));
        assert!(matches!(
            rel_error(1e-300_f64, 1e300),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            abs_error(f64::MAX, -f64::MAX),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            rel_error(f64::NAN, 1.0),
            Err(Error::InvalidInput {
                name: "expected",
                ..
            })
        ));
        assert!(matches!(
            abs_error(1.0_f32, f32::INFINITY),
            Err(Error::InvalidInput { name: "got", .. })
        ));
    }
}
