//! A streaming score of a test set: the cases that pass each tolerance tier, the failed
//! cases, the class mismatches, the largest errors with their case index, and the
//! error-versus-input histogram. No allocation.
//! [`growth_fit`] summarizes error growth over sizes with a least-squares log2 fit
//! The specification is in `spec/score_growth.yaml` and the tests are in `tests/growth.rs`.
//!
//! The tests are in `tests/score.rs`. It uses the
//! modules `tolerance` and `histogram`.
//!
//! Items (design point G9 of `PLAN.md`):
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

use crate::error::{Error, invalid};
use crate::float::Float;
use crate::histogram::Histogram;
use crate::tolerance::{Tolerance, first_passing};

/// Fits `log2(error) = p * log2(N) + c`, returning `(p, c)`.
/// Use it to find how fast the error grows with the problem size.
///
/// Checks, in order: at least two sizes, every size finite and positive, errors
/// of the same length, every error finite and positive, then sizes not all equal.
/// Computes in f64 using `libm::log2`: means are index-order sums divided by the
/// count; `p = sum((u - ubar) * (w - wbar)) / sum((u - ubar)^2)` and
/// `c = wbar - p * ubar`. Both centered sums use index order. Results round to `T`.
/// # How it fits
///
/// Feed it the errors from [`crate::metric::rel_error`] or [`crate::vector::rel_l2_error`]. See also [log-log plot](https://en.wikipedia.org/wiki/Log%E2%80%93log_plot).
///
/// # Errors
/// [`Error::InvalidInput`] names `sizes` or `errors` when its check fails.
/// [`Error::NoValue`] when either rounded result is not finite, including when
/// distinct sizes have logarithms that round to the same value.
/// # Examples
/// ```
/// use ricemath_verify::score::growth_fit;
/// assert_eq!(growth_fit(&[1.0_f64, 2.0, 4.0], &[2.0, 4.0, 8.0])?, (1.0, 1.0));
/// # Ok::<(), ricemath_verify::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/score.md#growth_fit`.
/// - Source: none; the method section states the derivation.
pub fn growth_fit<T: Float>(sizes: &[T], errors: &[T]) -> Result<(T, T), Error> {
    if sizes.len() < 2 || sizes.iter().any(|&n| !n.is_finite() || n <= T::ZERO) {
        return Err(invalid("sizes", "need at least two finite positive sizes"));
    }
    if errors.len() != sizes.len() || errors.iter().any(|&e| !e.is_finite() || e <= T::ZERO) {
        return Err(invalid("errors", "need one finite positive error per size"));
    }
    if sizes.iter().all(|n| Some(n) == sizes.first()) {
        return Err(invalid("sizes", "must not all be equal"));
    }
    let (mut us, mut ws, mut count) = (0.0, 0.0, 0.0);
    for (&n, &e) in sizes.iter().zip(errors) {
        us += libm::log2(n.to_f64());
        ws += libm::log2(e.to_f64());
        count += 1.0;
    }
    let (ubar, wbar) = (us / count, ws / count);
    let (mut numerator, mut denominator) = (0.0, 0.0);
    for (&n, &e) in sizes.iter().zip(errors) {
        let u = libm::log2(n.to_f64()) - ubar;
        let w = libm::log2(e.to_f64()) - wbar;
        numerator += u * w;
        denominator += u * u;
    }
    let p = numerator / denominator;
    Ok((
        crate::error::finite_value(T::from_f64(p))?,
        crate::error::finite_value(T::from_f64(wbar - p * ubar))?,
    ))
}

/// The streaming score of a test set: `N` tolerance tiers and an `X` by `Y` histogram of the
/// error against the input. The size is fixed by the type; nothing is allocated. A count of
/// the score stays at `u64::MAX` when it gets there.
#[derive(Clone, Debug, PartialEq)]
pub struct Score<T, const N: usize, const X: usize, const Y: usize> {
    tiers: [Tolerance<T>; N],
    histogram: Histogram<X, Y>,
    cases: u64,
    passed: [u64; N],
    failed: u64,
    class_mismatches: u64,
    unscored: u64,
    max_ulps: Option<(u64, usize)>,
    max_abs: Option<(T, usize)>,
}

/// Adds 1 to a count, which stays at `u64::MAX`.
const fn count_one(count: &mut u64) {
    *count = count.saturating_add(1);
}

impl<T: Float, const N: usize, const X: usize, const Y: usize> Score<T, N, X, Y> {
    /// An empty score with the ordered `tiers`, which counts into `histogram` (counts that it
    /// already holds are kept).
    /// Use it to start a score that sorts cases into tolerance tiers.
    ///
    /// Input rules: `N >= 1`, and each [`Tolerance::AbsRel`] tier has finite bounds that are
    /// not below 0.
    ///
    /// # How it fits
    ///
    /// Add cases with [`Score::add`] and read counts with [`Score::passed`]. The tiers are [`crate::tolerance::Tolerance`] values. See also [relative error](https://en.wikipedia.org/wiki/Approximation_error).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with name `tiers` when a rule fails.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/score.md#scorenew`.
    /// - Source: none; the method section states the definition.
    pub fn new(tiers: [Tolerance<T>; N], histogram: Histogram<X, Y>) -> Result<Self, Error> {
        if N == 0 {
            return Err(invalid("tiers", "must not be empty"));
        }
        let valid = tiers.iter().all(|tier| match *tier {
            Tolerance::AbsRel { abs, rel } => Tolerance::abs_rel(abs, rel).is_ok(),
            Tolerance::Ulps(_) => true,
        });
        if !valid {
            return Err(invalid("tiers", "bounds must be finite and not below 0"));
        }
        Ok(Self {
            tiers,
            histogram,
            cases: 0,
            passed: [0; N],
            failed: 0,
            class_mismatches: 0,
            unscored: 0,
            max_ulps: None,
            max_abs: None,
        })
    }

    /// Counts one case: its `index`, the `input` value, the `expected` and the `got` value.
    /// Use it once per test case.
    ///
    /// The case counts as passed in the first tier that passes, as failed when no tier passes,
    /// or as unscored when [`first_passing`] gives an error. A class mismatch, the largest ULP
    /// distance and the largest absolute error (each keeps the first index of a tie) and the
    /// histogram are updated as well. Every input is accepted.
    /// # How it fits
    ///
    /// It checks the case with [`crate::tolerance::first_passing`] and counts it in the histogram. See also [relative error](https://en.wikipedia.org/wiki/Approximation_error).
    ///
    /// # Errors
    /// None: it cannot fail.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/score.md#scoreadd`.
    /// - Source: none; the method section states the definition.
    pub fn add(&mut self, index: usize, input: f64, expected: T, got: T) {
        count_one(&mut self.cases);
        if !crate::metric::class_match(expected, got) {
            count_one(&mut self.class_mismatches);
        }
        match first_passing(&self.tiers, expected, got) {
            Ok(Some(tier)) => {
                if let Some(count) = self.passed.get_mut(tier) {
                    count_one(count);
                }
            }
            Ok(None) => count_one(&mut self.failed),
            Err(_) => count_one(&mut self.unscored),
        }
        let distance = crate::ulp::ulp_distance(expected, got);
        if let Some(d) = distance.filter(|&d| self.max_ulps.is_none_or(|(max, _)| d > max)) {
            self.max_ulps = Some((d, index));
        }
        let error = crate::metric::abs_error(expected, got).ok();
        if let Some(a) = error.filter(|&a| self.max_abs.is_none_or(|(max, _)| a > max)) {
            self.max_abs = Some((a, index));
        }
        self.histogram.add(input, distance);
    }

    /// The number of cases added.
    /// # Errors
    /// None: it cannot fail.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/score.md#score-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn cases(&self) -> u64 {
        self.cases
    }

    /// The number of cases whose first passing tier is `tier`; 0 outside `0..N` (every
    /// `tier` is accepted).
    /// # How it fits
    /// Use it to read how many cases first passed at a tier.
    ///
    /// Counts come from [`Score::add`]. See also [relative error](https://en.wikipedia.org/wiki/Approximation_error).
    ///
    /// # Errors
    /// None: it cannot fail.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/score.md#score-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub fn passed(&self, tier: usize) -> u64 {
        self.passed.get(tier).copied().unwrap_or(0)
    }

    /// The number of cases that pass no tier.
    /// # Errors
    /// None: it cannot fail.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/score.md#score-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn failed(&self) -> u64 {
        self.failed
    }

    /// The number of cases where [`crate::metric::class_match`] is false.
    /// # Errors
    /// None: it cannot fail.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/score.md#score-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn class_mismatches(&self) -> u64 {
        self.class_mismatches
    }

    /// The number of cases with no verdict (for example an expected 0 with a relative-only tier).
    /// # Errors
    /// None: it cannot fail.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/score.md#score-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn unscored(&self) -> u64 {
        self.unscored
    }

    /// The largest ULP distance and the first index that has it; `None` when no case has a finite
    /// distance.
    /// # Errors
    /// None: it cannot fail.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/score.md#score-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn max_ulps(&self) -> Option<(u64, usize)> {
        self.max_ulps
    }

    /// The largest absolute error and the first index that has it; `None` when no case has one.
    /// # Errors
    /// None: it cannot fail.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/score.md#score-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn max_abs(&self) -> Option<(T, usize)> {
        self.max_abs
    }

    /// The tiers, in the order of the checks.
    /// # Errors
    /// None: it cannot fail.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/score.md#score-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn tiers(&self) -> &[Tolerance<T>; N] {
        &self.tiers
    }

    /// The histogram of the ULP distance against the input.
    /// # Errors
    /// None: it cannot fail.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/score.md#score-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn histogram(&self) -> &Histogram<X, Y> {
        &self.histogram
    }
}

/// Writes the summary of a score as one line with no line end, in the layout of the module
/// doc. A maximum that is not set, and an empty list of cells, is written `-`. It allocates
/// nothing. Every score is accepted.
/// Use it to print one short line about a score.
///
/// # How it fits
///
/// The long form is [`crate::report::write_markdown`]. See also [summary statistics](https://en.wikipedia.org/wiki/Summary_statistics).
///
/// # Errors
///
/// [`core::fmt::Error`] when the writer `w` gives it.
///
/// # Examples
///
/// ```
/// use ricemath_verify::histogram::{Axis, Histogram};
/// use ricemath_verify::score::{Score, write_summary};
/// use ricemath_verify::tolerance::Tolerance;
/// let histogram = Histogram::<2, 3>::new(Axis::Linear { lo: 0.0, hi: 1.0 })?;
/// let mut score = Score::new([Tolerance::<f32>::ulps(0)], histogram)?;
/// score.add(5, 0.75, 1.0, 1.5);
/// let mut line = String::new();
/// write_summary(&mut line, &score).unwrap();
/// assert_eq!(
///     line,
///     "cases=1;passed=0;failed=1;class=0;unscored=0;max_ulps=4194304@5;\
///      max_abs=0x3f000000@5;cells=1:1:1;under=0;over=0;nan=0"
/// );
/// # Ok::<(), ricemath_verify::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/score.md#write_summary`.
/// - Source: none; the method section states the definition.
pub fn write_summary<
    W: core::fmt::Write,
    T: Float,
    const N: usize,
    const X: usize,
    const Y: usize,
>(
    w: &mut W,
    score: &Score<T, N, X, Y>,
) -> core::fmt::Result {
    write!(w, "cases={};passed=", score.cases)?;
    let mut separator = "";
    for count in score.passed {
        write!(w, "{separator}{count}")?;
        separator = ",";
    }
    write!(
        w,
        ";failed={};class={};unscored={};max_ulps=",
        score.failed, score.class_mismatches, score.unscored
    )?;
    match score.max_ulps {
        Some((d, index)) => write!(w, "{d}@{index}")?,
        None => w.write_str("-")?,
    }
    w.write_str(";max_abs=")?;
    match score.max_abs {
        Some((a, index)) => {
            let width = if T::BITS == 32 { 8 } else { 16 };
            write!(w, "0x{:0width$x}@{index}", a.to_bits_u64())?;
        }
        None => w.write_str("-")?,
    }
    w.write_str(";cells=")?;
    write_cells(w, &score.histogram)?;
    let h = &score.histogram;
    write!(w, ";under={};over={};nan={}", h.under(), h.over(), h.nan())
}

/// Writes the cells with a count above 0 as `i:j:n`, `i` first, then `j`; `-` for none.
fn write_cells<W: core::fmt::Write, const X: usize, const Y: usize>(
    w: &mut W,
    histogram: &Histogram<X, Y>,
) -> core::fmt::Result {
    let mut separator = "";
    for i in 0..X {
        for j in 0..Y {
            let count = histogram.cell(i, j);
            if count > 0 {
                write!(w, "{separator}{i}:{j}:{count}")?;
                separator = ",";
            }
        }
    }
    if separator.is_empty() {
        w.write_str("-")?;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/score.rs"]
mod forms;
pub use forms::*;
