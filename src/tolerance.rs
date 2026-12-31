//! Minimum passing bounds [`min_abs`] and [`min_rel`] use the rounded verdict of [`check`].
//! Both require finite inputs; relative bounds require a nonzero expected value.
//!
//! The tolerance model: `abs + rel * |expected|`, or a bound in ULP, and ordered tiers.
//!
//! The tests are in `tests/tolerance.rs`, and the specification is in `spec/tolerance.yaml`. The rules below define the implementation.
//!
//! Items to write (keep the signatures exactly; the spec file holds the rules, the citations
//! and the routes; design point G6 of `PLAN.md`):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub enum Tolerance<T> {
//!     /// Pass when |got - expected| <= abs + rel * |expected|.
//!     AbsRel { abs: T, rel: T },
//!     /// Pass when ulp_distance(expected, got) <= n.
//!     Ulps(u64),
//! }
//! impl<T: Float> Tolerance<T> {
//!     pub fn abs_rel(abs: T, rel: T) -> Result<Self, Error>   // the rules 1 and 2 below
//!     pub const fn ulps(n: u64) -> Self
//! }
//! pub fn check<T: Float>(tolerance: &Tolerance<T>, expected: T, got: T)
//!     -> Result<bool, Error>
//! pub fn first_passing<T: Float>(tiers: &[Tolerance<T>], expected: T, got: T)
//!     -> Result<Option<usize>, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/tolerance.yaml` | `check`, `first_passing` | `exact.tsv check`, `exact.tsv first_passing` |
//!
//! `check`, in this order:
//!
//! ```text
//! 1. AbsRel: abs must be finite and not below 0 (-0 is allowed), else
//!    InvalidInput { name: "abs" }.
//! 2. AbsRel: rel must be finite and not below 0, else InvalidInput { name: "rel" }.
//! 3. When expected or got is NaN or infinite: Ok(crate::metric::class_match(expected, got)).
//! 4. Ulps(n): Ok(crate::ulp::ulp_distance(expected, got) is Some(d) with d <= n).
//! 5. AbsRel: when expected is 0 (either sign), abs is 0 and rel > 0:
//!    InvalidInput { name: "expected", reason: "is 0 and the tolerance is relative only" }
//!    (typed rule: a relative-only tolerance has no scale at an expected 0).
//! 6. AbsRel: Ok((got - expected).abs() <= abs + rel * expected.abs()), evaluated in T
//!    exactly in this form (product, sum, difference: one IEEE rounding each, no fused
//!    operation). An overflow gives an infinity: an infinite bound passes every finite case,
//!    an infinite difference fails a finite bound.
//! ```
//!
//! `first_passing`: `tiers` must not be empty (`InvalidInput { name: "tiers" }`). Check the
//! tiers in order; return the first error at once; else `Ok(Some(i))` for the first tier that
//! passes, `Ok(None)` when no tier passes.
//!
//! The fixture rows give the verdict of the stated float formula (rule 6); the header of
//! `exact.tsv` counts the rows where exact real arithmetic would give another verdict.

use crate::error::{Error, finite_input, finite_value, invalid};
use crate::float::Float;

/// An absolute and relative bound, or a maximum ULP distance.
///
/// Absolute and relative bounds must be finite and nonnegative; negative zero is allowed.
/// Directly constructed variants are validated by [`check`].
///
/// # Errors
///
/// Invalid bounds give [`Error::InvalidInput`] from [`Self::abs_rel`] or [`check`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tolerance<T> {
    /// Pass when `|got - expected| <= abs + rel * |expected|` in the float type.
    AbsRel {
        /// The finite, nonnegative absolute bound.
        abs: T,
        /// The finite, nonnegative relative bound.
        rel: T,
    },
    /// Pass when the ULP distance is at most this bound.
    Ulps(u64),
}

impl<T: Float> Tolerance<T> {
    /// Construct an absolute and relative tolerance with finite, nonnegative bounds.
    /// Negative zero is accepted for either bound.
    /// Use it to build a tier from an absolute and a relative bound.
    ///
    /// # How it fits
    ///
    /// Test cases with [`check`]. See also [relative error](https://en.wikipedia.org/wiki/Approximation_error).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with name `abs`, then `rel`, for a bound that is
    /// nonfinite or below zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_verify::Tolerance;
    /// assert_eq!(Tolerance::abs_rel(1e-9_f64, 0.0)?, Tolerance::AbsRel { abs: 1e-9, rel: 0.0 });
    /// assert!(Tolerance::abs_rel(-1.0_f64, 0.0).is_err());
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/tolerance.md#toleranceabs_rel`.
    /// - Source: none; the method section states the definition.
    pub fn abs_rel(abs: T, rel: T) -> Result<Self, Error> {
        if !abs.is_finite() || abs < T::ZERO {
            return Err(invalid("abs", "must be finite and not below 0"));
        }
        if !rel.is_finite() || rel < T::ZERO {
            return Err(invalid("rel", "must be finite and not below 0"));
        }
        Ok(Self::AbsRel { abs, rel })
    }

    /// Construct a ULP bound; every `u64` bound is accepted.
    ///
    /// # Errors
    ///
    /// This constructor cannot fail.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_verify::Tolerance;
    /// assert_eq!(Tolerance::<f64>::ulps(2), Tolerance::Ulps(2));
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/tolerance.md#toleranceulps`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn ulps(n: u64) -> Self {
        Self::Ulps(n)
    }
}

/// Check one case against a tolerance, validating its bounds first.
/// Use it to decide whether one result is close enough to the expected value.
///
/// NaN or infinite inputs use [`crate::metric::class_match`]. Finite inputs use
/// [`crate::ulp::ulp_distance`] for ULP bounds, or
/// `|got - expected| <= abs + rel * |expected|`, with each operation rounded in `T`.
/// Overflow retains IEEE infinity semantics; no fused operation is used.
///
/// # How it fits
///
/// [`first_passing`] repeats it over tiers; [`min_abs`] and [`min_rel`] find the smallest passing bound. See also [relative error](https://en.wikipedia.org/wiki/Approximation_error).
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid bounds (`abs`, then `rel`), or with name
/// `expected` when it is either zero and `abs == 0` with `rel > 0`.
///
/// # Examples
///
/// ```
/// use ricemath_verify::tolerance::{Tolerance, check};
/// let tolerance = Tolerance::abs_rel(0.25_f64, 0.0)?;
/// assert_eq!(check(&tolerance, 1.0, 1.25), Ok(true));
/// assert_eq!(check(&tolerance, 1.0, 1.5), Ok(false));
/// # Ok::<(), ricemath_verify::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/tolerance.md#check`.
/// - Source: none; the method section states the definition.
pub fn check<T: Float>(tolerance: &Tolerance<T>, expected: T, got: T) -> Result<bool, Error> {
    if let Tolerance::AbsRel { abs, rel } = *tolerance {
        Tolerance::abs_rel(abs, rel)?;
    }
    if !expected.is_finite() || !got.is_finite() {
        return Ok(crate::metric::class_match(expected, got));
    }
    match *tolerance {
        Tolerance::Ulps(n) => Ok(crate::ulp::ulp_distance(expected, got).is_some_and(|d| d <= n)),
        Tolerance::AbsRel { abs, rel } => {
            if expected == T::ZERO && abs == T::ZERO && rel > T::ZERO {
                return Err(invalid(
                    "expected",
                    "is 0 and the tolerance is relative only",
                ));
            }
            Ok((got - expected).abs() <= abs + rel * expected.abs())
        }
    }
}

/// Return the index of the first passing tier, checking a nonempty list in order.
/// Return `None` if every tier fails. Tiers after the first pass are not checked.
/// Use it to find the strictest tier that a result meets.
///
/// # How it fits
///
/// It calls [`check`] in order. See also [relative error](https://en.wikipedia.org/wiki/Approximation_error).
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `tiers` for an empty list. Otherwise the
/// first error from [`check`] is returned immediately.
///
/// # Examples
///
/// ```
/// use ricemath_verify::{Tolerance, first_passing};
/// let tiers = [Tolerance::<f64>::ulps(0), Tolerance::ulps(4)];
/// assert_eq!(first_passing(&tiers, 1.0, 1.0 + f64::EPSILON), Ok(Some(1)));
/// ```
///
/// # References
///
/// - Method: `docs/methods/tolerance.md#first_passing`.
/// - Source: none; the method section states the definition.
pub fn first_passing<T: Float>(
    tiers: &[Tolerance<T>],
    expected: T,
    got: T,
) -> Result<Option<usize>, Error> {
    if tiers.is_empty() {
        return Err(invalid("tiers", "must not be empty"));
    }
    for (i, tier) in tiers.iter().enumerate() {
        if check(tier, expected, got)? {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// Return the smallest absolute bound that passes [`check`] with relative bound zero.
/// The difference is rounded in `T`; equal inputs return positive zero.
/// Use it to find the least absolute bound that accepts a result.
///
/// # How it fits
///
/// The relative form is [`min_rel`]; the bound is tested by [`check`]. See also [relative error](https://en.wikipedia.org/wiki/Approximation_error).
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `expected`, then `got`.
/// [`Error::NoValue`] if the difference overflows.
///
/// # Examples
///
/// ```
/// use ricemath_verify::tolerance::min_abs;
/// assert_eq!(min_abs(1.0_f64, 1.25), Ok(0.25));
/// ```
///
/// # References
///
/// - Method: `docs/methods/tolerance.md#min_abs`.
/// - Source: none; the method section states the definition.
pub fn min_abs<T: Float>(expected: T, got: T) -> Result<T, Error> {
    finite_input("expected", expected)?;
    finite_input("got", got)?;
    finite_value((got - expected).abs())
}

/// Return the smallest relative bound that passes [`check`] with absolute bound zero.
/// Each operation is rounded in `T`, including the product in the verdict.
/// Equal inputs return positive zero. Subnormal product plateaus are searched by bits.
/// Use it to find the least relative bound that accepts a result.
///
/// # How it fits
///
/// The absolute form is [`min_abs`]; the bound is tested by [`check`]. See also [relative error](https://en.wikipedia.org/wiki/Approximation_error).
///
/// # Errors
///
/// [`Error::InvalidInput`] for nonfinite `expected`, then `got`, or zero `expected`
/// with the reason of the relative-only rule in [`check`]. [`Error::NoValue`] if
/// the difference overflows or no finite relative bound passes.
///
/// # Examples
///
/// ```
/// use ricemath_verify::tolerance::min_rel;
/// assert_eq!(min_rel(2.0_f64, 3.0), Ok(0.5));
/// ```
///
/// # References
///
/// - Method: `docs/methods/tolerance.md#min_rel`.
/// - Source: none; the method section states the definition.
pub fn min_rel<T: Float>(expected: T, got: T) -> Result<T, Error> {
    finite_input("expected", expected)?;
    finite_input("got", got)?;
    if expected == T::ZERO {
        return Err(invalid(
            "expected",
            "is 0 and the tolerance is relative only",
        ));
    }
    let d = finite_value((got - expected).abs())?;
    if d == T::ZERO {
        return Ok(T::ZERO);
    }
    let scale = expected.abs();
    let quotient = d / scale;
    let mut r = if quotient.is_finite() {
        quotient
    } else {
        T::MAX
    };
    while r * scale < d {
        r = finite_value(next(r))?;
    }
    // Rounded subnormal products can have enormous plateaus. Locate their lower
    // edge in at most BITS bisections, retaining a failing low and passing high.
    let mut low = 0;
    let mut high = r.to_bits_u64();
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if T::from_bits_u64(mid) * scale < d {
            low = mid;
        } else {
            high = mid;
        }
    }
    r = T::from_bits_u64(high);
    while r > T::ZERO && pred(r) * scale >= d {
        r = pred(r);
    }
    Ok(r)
}

fn next<T: Float>(value: T) -> T {
    T::from_bits_u64(value.to_bits_u64() + 1)
}

fn pred<T: Float>(value: T) -> T {
    T::from_bits_u64(value.to_bits_u64() - 1)
}

#[rustfmt::skip]
#[path = "generated/tolerance.rs"]
mod forms;
pub use forms::*;
