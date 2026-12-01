//! A streaming score of a test set: the cases that pass each tolerance tier, the failed
//! cases, the class mismatches, the largest errors with their case index, and the
//! error-versus-input histogram. No allocation.
//!
//! Status: planned. Row `SCORE-ACCUMULATOR` writes this module and its test file
//! `tests/score.rs`, and sets `status: implemented` in `spec/score.yaml`. Nothing else is in
//! this file yet. It needs the modules `tolerance` and `histogram`.
//!
//! Items to write (keep the signatures exactly; design point G9 of `PLAN.md`):
//!
//! ```text
//! #[derive(Clone, Debug, PartialEq)]
//! pub struct Score<T, const N: usize, const X: usize, const Y: usize> { /* private */ }
//! impl<T: Float, const N: usize, const X: usize, const Y: usize> Score<T, N, X, Y> {
//!     pub fn new(tiers: [Tolerance<T>; N], histogram: Histogram<X, Y>)
//!         -> Result<Self, Error>    // N >= 1 and each AbsRel tier valid, else
//!                                   // InvalidInput { name: "tiers" }
//!     pub fn add(&mut self, index: usize, input: f64, expected: T, got: T)
//!     pub const fn cases(&self) -> u64
//!     pub fn passed(&self, tier: usize) -> u64          // 0 outside 0..N
//!     pub const fn failed(&self) -> u64
//!     pub const fn class_mismatches(&self) -> u64
//!     pub const fn unscored(&self) -> u64
//!     pub const fn max_ulps(&self) -> Option<(u64, usize)>
//!     pub const fn max_abs(&self) -> Option<(T, usize)>
//!     pub const fn tiers(&self) -> &[Tolerance<T>; N]
//!     pub const fn histogram(&self) -> &Histogram<X, Y>
//! }
//! pub fn write_summary<W: core::fmt::Write, T: Float, const N: usize, const X: usize,
//!     const Y: usize>(w: &mut W, score: &Score<T, N, X, Y>) -> core::fmt::Result
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/score.yaml` | `write_summary` | `exact.tsv write_summary` |
//!
//! `add`, in this order:
//!
//! ```text
//! 1. cases += 1.
//! 2. class_mismatches += 1 when !crate::metric::class_match(expected, got).
//! 3. crate::tolerance::first_passing(&tiers, expected, got): Ok(Some(t)) -> passed[t] += 1;
//!    Ok(None) -> failed += 1; Err(_) -> unscored += 1 (no verdict, for example an expected
//!    0 with a relative-only tier). So the sum of passed, failed and unscored is cases.
//! 4. d = crate::ulp::ulp_distance(expected, got); Some(d) with max_ulps None or d larger
//!    than the stored value: max_ulps = Some((d, index)) (the first index keeps a tie).
//! 5. crate::metric::abs_error(expected, got): Ok(a) with max_abs None or a larger than the
//!    stored value: max_abs = Some((a, index)).
//! 6. histogram.add(input, d).
//! ```
//!
//! `write_summary` writes one line (no line end):
//!
//! ```text
//! cases=<c>;passed=<p0>,<p1>,...;failed=<f>;class=<m>;unscored=<u>;max_ulps=<d>@<i>;
//! max_abs=<bits>@<i>;cells=<i>:<j>:<n>,...;under=<u>;over=<o>;nan=<n>
//! ```
//!
//! (one line, no break after `max_ulps=...;`). `max_ulps=-` and `max_abs=-` when not set;
//! `<bits>` is `0x` and the bit pattern of `T` in 16 (f64) or 8 (f32) lower-case hex
//! digits; `cells` lists the cells with a count above 0, input bin `i` first, then error
//! bin `j`, both ascending; `cells=-` when there is none.
//!
//! The fixture rows use `N = 3`, `X = 4`, `Y = 8`. Argument text:
//! `<tier>,<tier>,<tier>|<axis kind>,<lo>,<hi>|<case>,<case>,...` with the tier tokens of
//! `tests/common/mod.rs` and cases `index:input:expected:got` (`-`: no case).
