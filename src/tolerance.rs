//! The tolerance model: `abs + rel * |expected|`, or a bound in ULP, and ordered tiers.
//!
//! Status: planned. Row `TOLERANCE-MODEL` writes this module and its test file
//! `tests/tolerance.rs`, and sets `status: implemented` in `spec/tolerance.yaml`. Nothing else
//! is in this file yet.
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
