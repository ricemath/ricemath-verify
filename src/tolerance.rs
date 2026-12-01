//! The tolerance model: `abs + rel * |expected|`, or a bound in ULP, and ordered tiers.
//!
//! Status: implemented. Row `TOLERANCE-MODEL` writes this module and its test file
//! `tests/tolerance.rs`, and sets `status: implemented` in `spec/tolerance.yaml`. The rules below define the implementation.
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

use crate::error::{Error, invalid};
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
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with name `abs`, then `rel`, for a bound that is
    /// nonfinite or below zero.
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
    #[must_use]
    pub const fn ulps(n: u64) -> Self {
        Self::Ulps(n)
    }
}

/// Check one case against a tolerance, validating its bounds first.
///
/// NaN or infinite inputs use [`crate::metric::class_match`]. Finite inputs use
/// [`crate::ulp::ulp_distance`] for ULP bounds, or
/// `|got - expected| <= abs + rel * |expected|`, with each operation rounded in `T`.
/// Overflow retains IEEE infinity semantics; no fused operation is used.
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
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `tiers` for an empty list. Otherwise the
/// first error from [`check`] is returned immediately.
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
