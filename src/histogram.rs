//! A fixed-bin histogram of the error (in ULP) against the input value: the data of a heat
//! map. Merge histograms on equal axes, total all counts with saturation, or find
//! a quantile of the error bins (excluding inputs outside the axis).
//!
//! Design point G8 of `PLAN.md`.
//!
//! Items (design point G8 of `PLAN.md`):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub enum Axis { Linear { lo: f64, hi: f64 }, Log10 { lo: f64, hi: f64 } }
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! pub enum XBin { Bin(usize), Under, Over, Nan }
//! pub fn x_bin(axis: &Axis, bins: usize, x: f64) -> Result<XBin, Error>
//! pub fn error_bin(bins: usize, ulps: Option<u64>) -> Result<usize, Error>
//! #[derive(Clone, Debug, PartialEq)]
//! pub struct Histogram<const X: usize, const Y: usize> { /* private: axis,
//!     cells: [[u64; Y]; X], under, over, nan */ }
//! impl<const X: usize, const Y: usize> Histogram<X, Y> {
//!     pub fn new(axis: Axis) -> Result<Self, Error>  // the axis rules, then X and Y as
//!                                                    // `bins` of x_bin and error_bin
//!     pub fn add(&mut self, x: f64, ulps: Option<u64>) // cell (x_bin, error_bin) + 1, or
//!                                                    // under, over or nan + 1
//!     pub const fn axis(&self) -> Axis
//!     pub fn cell(&self, i: usize, j: usize) -> u64  // 0 outside the grid
//!     pub const fn under(&self) -> u64
//!     pub const fn over(&self) -> u64
//!     pub const fn nan(&self) -> u64
//! }
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/histogram.yaml` | `x_bin`, `error_bin` | `exact.tsv x_bin`, `exact.tsv error_bin` |
//!
//! `x_bin`, input rules in this order: `Linear`: `lo` finite (name `lo`); `hi` finite and
//! greater than `lo`, and `hi - lo` finite (name `hi`). `Log10`: `lo` finite and greater than
//! 0 (name `lo`); `hi` finite and greater than `lo` (name `hi`). Then `1 <= bins <= 65536`
//! (name `bins`). Then:
//!
//! ```text
//! x NaN -> Nan;  x < lo -> Under (also -inf, and x <= 0 on a Log10 axis);  x > hi -> Over.
//! Linear: t = (x - lo) / (hi - lo)
//! Log10:  t = (libm::log10(x) - libm::log10(lo)) / (libm::log10(hi) - libm::log10(lo))
//! i = libm::floor(t * b), b = bins as f64 (exact: f64::from(u32)), clamped to 0..=bins-1
//! -> Bin(i). (x == hi gives bins - 1.)
//! ```
//!
//! `error_bin`: `3 <= bins <= 66` (name `bins`). `None` (no finite ULP distance) -> `bins - 1`;
//! `Some(0)` -> 0; `Some(d)` -> `min(64 - d.leading_zeros(), bins - 2)`: bin `j` holds
//! `2^(j-1) <= d < 2^j`, bin `bins - 2` also holds every larger `d`. Exact, no float.
//!
//! Fixture rows near a bin edge of a Log10 axis are left out (the exact edge and `libm` can
//! differ there; the header of `exact.tsv` gives the count). Linear rows follow the stated
//! float formula exactly.

use crate::error::{Error, finite_input, invalid};

/// The input axis of a histogram: the range `lo..=hi` and its scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Axis {
    /// Bins of equal width. `lo` is finite; `hi` is finite, greater than `lo`, and `hi - lo`
    /// is finite.
    Linear {
        /// The lower end.
        lo: f64,
        /// The upper end.
        hi: f64,
    },
    /// Bins of equal width in the base 10 logarithm. `lo` is finite and greater than 0; `hi`
    /// is finite and greater than `lo`.
    Log10 {
        /// The lower end.
        lo: f64,
        /// The upper end.
        hi: f64,
    },
}

/// The place of an input value on an [`Axis`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XBin {
    /// The bin with this index (the first bin is 0).
    Bin(usize),
    /// Less than the lower end of the axis.
    Under,
    /// Greater than the upper end of the axis.
    Over,
    /// Not a number.
    Nan,
}

/// The ends of a valid axis, or the error of the first rule that fails.
fn ends(axis: Axis) -> Result<(f64, f64), Error> {
    let (lo, hi) = match axis {
        Axis::Linear { lo, hi } => (finite_input("lo", lo)?, finite_input("hi", hi)?),
        Axis::Log10 { lo, hi } => {
            if finite_input("lo", lo)? <= 0.0 {
                return Err(invalid("lo", "must be greater than 0"));
            }
            (lo, finite_input("hi", hi)?)
        }
    };
    if hi <= lo {
        return Err(invalid("hi", "must be greater than lo"));
    }
    if matches!(axis, Axis::Linear { .. }) && !(hi - lo).is_finite() {
        return Err(invalid("hi", "hi - lo must be finite"));
    }
    Ok((lo, hi))
}

/// The number of input bins, when `1 <= bins <= 65536`.
fn x_count(bins: usize) -> Result<u32, Error> {
    u32::try_from(bins)
        .ok()
        .filter(|b| (1..=65_536).contains(b))
        .ok_or_else(|| invalid("bins", "must be from 1 to 65536"))
}

/// The integer value of `v`, which is a whole number from 0 to 65535, read from the bit
/// pattern of `2^52 + v` (exact, no float to integer cast).
fn whole(v: f64) -> usize {
    const TWO_POW_52: f64 = 4_503_599_627_370_496.0;
    let fraction = (v + TWO_POW_52).to_bits() - TWO_POW_52.to_bits();
    usize::try_from(fraction).unwrap_or(usize::MAX)
}

/// The place of `x` on the axis, which is split into `bins` bins of equal width on its scale.
/// Use it to find which input bin a value falls into.
///
/// The rule: NaN gives [`XBin::Nan`], `x < lo` [`XBin::Under`], `x > hi` [`XBin::Over`]. Else
/// the bin is `floor(t * bins)`, clamped to `0..=bins - 1`, with `t = (x - lo) / (hi - lo)`
/// (with `libm::log10` of the three values on a logarithmic axis). `x == hi` gives the last bin.
///
/// Input rules, in this order: the axis (see [`Axis`]), then `1 <= bins <= 65536`.
///
/// # How it fits
///
/// Together with [`error_bin`] it picks the cell that [`Histogram::add`] counts. See also [histogram](https://en.wikipedia.org/wiki/Histogram).
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `lo`, `hi` or `bins` for the first rule that fails.
///
/// # Examples
///
/// ```
/// use ricemath_verify::histogram::{Axis, XBin, x_bin};
/// let axis = Axis::Linear { lo: 0.0, hi: 8.0 };
/// assert_eq!(x_bin(&axis, 4, 5.0), Ok(XBin::Bin(2)));
/// assert_eq!(x_bin(&axis, 4, 8.0), Ok(XBin::Bin(3)));
/// assert_eq!(x_bin(&axis, 4, -1.0), Ok(XBin::Under));
/// ```
///
/// # References
///
/// - Method: `docs/methods/histogram.md#x_bin`.
/// - Source: none; the method section states the definition.
pub fn x_bin(axis: &Axis, bins: usize, x: f64) -> Result<XBin, Error> {
    let (lo, hi) = ends(*axis)?;
    let count = x_count(bins)?;
    if x.is_nan() {
        return Ok(XBin::Nan);
    }
    if x < lo {
        return Ok(XBin::Under);
    }
    if x > hi {
        return Ok(XBin::Over);
    }
    let t = match axis {
        // The upper end by rule: `t` is 0 / 0 when the logarithms are equal.
        _ if x >= hi => 1.0,
        Axis::Linear { .. } => (x - lo) / (hi - lo),
        Axis::Log10 { .. } => {
            let start = libm::log10(lo);
            (libm::log10(x) - start) / (libm::log10(hi) - start)
        }
    };
    // `max` before `min` also takes a NaN `t` to the first bin.
    let i = libm::floor(t * f64::from(count))
        .max(0.0)
        .min(f64::from(count - 1));
    Ok(XBin::Bin(whole(i)))
}

/// The error bin of a ULP distance, of `bins` bins.
/// Use it to find which error bin a ULP distance falls into.
///
/// The rule: `None` (no finite distance) gives `bins - 1`; else the bin is the bit length of
/// the distance, at most `bins - 2`. The result is exact (no float).
///
/// Input rules: `3 <= bins <= 66`.
///
/// # How it fits
///
/// The distance comes from [`crate::ulp::ulp_distance`]; [`x_bin`] gives the other axis. See also [histogram](https://en.wikipedia.org/wiki/Histogram).
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `bins` when `bins` is outside its range.
///
/// # Examples
///
/// ```
/// use ricemath_verify::histogram::error_bin;
/// assert_eq!(error_bin(8, Some(0)), Ok(0));
/// assert_eq!(error_bin(8, Some(3)), Ok(2));
/// assert_eq!(error_bin(8, None), Ok(7));
/// ```
///
/// # References
///
/// - Method: `docs/methods/histogram.md#error_bin`.
/// - Source: none; the method section states the definition.
pub fn error_bin(bins: usize, ulps: Option<u64>) -> Result<usize, Error> {
    if !(3..=66).contains(&bins) {
        return Err(invalid("bins", "must be from 3 to 66"));
    }
    Ok(ulps.map_or(bins - 1, |d| {
        let length = u64::BITS - d.leading_zeros();
        usize::try_from(length).map_or(bins - 2, |n| n.min(bins - 2))
    }))
}

/// The counts of a heat map: `X` input bins on an [`Axis`] by `Y` error bins, and the inputs
/// that are in no input bin. The size is fixed by the type; nothing is allocated. A count
/// stays at `u64::MAX` when it gets there.
#[derive(Clone, Debug, PartialEq)]
pub struct Histogram<const X: usize, const Y: usize> {
    axis: Axis,
    cells: [[u64; Y]; X],
    under: u64,
    over: u64,
    nan: u64,
}

impl<const X: usize, const Y: usize> Histogram<X, Y> {
    /// An empty histogram on `axis`.
    /// Use it to start a new empty grid of counts.
    ///
    /// Input rules, in this order: the axis (see [`Axis`]), then `1 <= X <= 65536`, then
    /// `3 <= Y <= 66`.
    ///
    /// # How it fits
    ///
    /// Fill it with [`Histogram::add`], read it with [`Histogram::cell`], and combine copies with [`merge_histograms`]. See also [histogram](https://en.wikipedia.org/wiki/Histogram).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] with name `lo` or `hi` for the axis, and name `bins` for `X`
    /// or `Y`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_verify::histogram::{Axis, Histogram};
    /// let mut h = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 })?;
    /// assert_eq!(h.cell(0, 0), 0);
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/histogram.md#histogramnew`.
    /// - Source: none; the method section states the definition.
    pub fn new(axis: Axis) -> Result<Self, Error> {
        ends(axis)?;
        x_count(X)?;
        error_bin(Y, None)?;
        Ok(Self {
            axis,
            cells: [[0; Y]; X],
            under: 0,
            over: 0,
            nan: 0,
        })
    }

    /// Counts one case: the input `x` and its ULP distance. An `x` on the axis adds 1 to the
    /// cell of [`x_bin`] and [`error_bin`]; else it adds 1 to [`Self::under`],
    /// [`Self::over`] or [`Self::nan`], and the distance is not used.
    /// Use it once per test case to count where the case landed.
    ///
    /// # How it fits
    ///
    /// It uses [`x_bin`] and [`error_bin`]; read the result with [`Histogram::cell`]. See also [histogram](https://en.wikipedia.org/wiki/Histogram).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_verify::histogram::{Axis, Histogram};
    /// let mut h = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 })?;
    /// h.add(1.5, Some(0));
    /// assert_eq!(h.cell(1, 0), 1);
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/histogram.md#histogramadd`.
    /// - Source: none; the method section states the definition.
    pub fn add(&mut self, x: f64, ulps: Option<u64>) {
        // `new` checked the axis, `X` and `Y`, so neither function gives an error here.
        let count = match x_bin(&self.axis, X, x) {
            Ok(XBin::Bin(i)) => error_bin(Y, ulps)
                .ok()
                .and_then(|j| self.cells.get_mut(i)?.get_mut(j)),
            Ok(XBin::Under) => Some(&mut self.under),
            Ok(XBin::Over) => Some(&mut self.over),
            Ok(XBin::Nan) => Some(&mut self.nan),
            Err(_) => None,
        };
        if let Some(count) = count {
            *count = count.saturating_add(1);
        }
    }

    /// The input axis.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_verify::histogram::{Axis, Histogram};
    /// let mut h = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 })?;
    /// assert_eq!(h.axis(), Axis::Linear { lo: 0.0, hi: 4.0 });
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/histogram.md#histogram-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn axis(&self) -> Axis {
        self.axis
    }

    /// The count of the input bin `i` and the error bin `j`; 0 outside the grid.
    /// Use it to read one count from the grid.
    ///
    /// # How it fits
    ///
    /// Counts come from [`Histogram::add`]; the sum of all is [`histogram_total`]. See also [histogram](https://en.wikipedia.org/wiki/Histogram).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_verify::histogram::{Axis, Histogram};
    /// let mut h = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 })?;
    /// h.add(1.5, Some(3));
    /// assert_eq!(h.cell(1, 2), 1);
    /// assert_eq!(h.cell(9, 9), 0);
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/histogram.md#histogram-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub fn cell(&self, i: usize, j: usize) -> u64 {
        self.cells
            .get(i)
            .and_then(|row| row.get(j))
            .copied()
            .unwrap_or(0)
    }

    /// The count of the inputs below the axis.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_verify::histogram::{Axis, Histogram};
    /// let mut h = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 })?;
    /// h.add(-1.0, None);
    /// assert_eq!(h.under(), 1);
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/histogram.md#histogram-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn under(&self) -> u64 {
        self.under
    }

    /// The count of the inputs above the axis.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_verify::histogram::{Axis, Histogram};
    /// let mut h = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 })?;
    /// h.add(5.0, None);
    /// assert_eq!(h.over(), 1);
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/histogram.md#histogram-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn over(&self) -> u64 {
        self.over
    }

    /// The count of the NaN inputs.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_verify::histogram::{Axis, Histogram};
    /// let mut h = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 })?;
    /// h.add(f64::NAN, None);
    /// assert_eq!(h.nan(), 1);
    /// # Ok::<(), ricemath_verify::Error>(())
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/histogram.md#histogram-accessors`.
    /// - Source: none; the method section states the definition.
    #[must_use]
    pub const fn nan(&self) -> u64 {
        self.nan
    }
}

/// Add every count from `from` into `into`, saturating each at `u64::MAX`.
/// Use it to join the counts of two runs of the same shape.
///
/// # How it fits
///
/// Check the result with [`histogram_total`]. See also [histogram](https://en.wikipedia.org/wiki/Histogram).
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `from` for unequal axes, before changing `into`.
///
/// # Examples
/// ```
/// use ricemath_verify::histogram::{Axis, Histogram, merge_histograms};
/// let mut h = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 })?;
/// let mut other = h.clone();
/// other.add(0.5, Some(0));
/// merge_histograms(&mut h, &other)?;
/// assert_eq!(h.cell(0, 0), 1);
/// # Ok::<(), ricemath_verify::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/histogram.md#merge_histograms`.
/// - Source: none; the method section states the definition.
pub fn merge_histograms<const X: usize, const Y: usize>(
    into: &mut Histogram<X, Y>,
    from: &Histogram<X, Y>,
) -> Result<(), Error> {
    if into.axis != from.axis {
        return Err(invalid("from", "must have the same axis"));
    }
    for (a, b) in into
        .cells
        .iter_mut()
        .flatten()
        .zip(from.cells.iter().flatten())
    {
        *a = a.saturating_add(*b);
    }
    into.under = into.under.saturating_add(from.under);
    into.over = into.over.saturating_add(from.over);
    into.nan = into.nan.saturating_add(from.nan);
    Ok(())
}

/// The saturating sum of cells and under, over and NaN counts.
/// Use it to learn how many cases a histogram holds in all.
///
/// # How it fits
///
/// It adds the cells that [`Histogram::add`] filled; [`error_quantile`] reads the same grid by rank. See also [histogram](https://en.wikipedia.org/wiki/Histogram).
///
/// # Errors
/// None; the sum saturates at `u64::MAX`.
///
/// # Examples
/// ```
/// use ricemath_verify::histogram::{Axis, Histogram, histogram_total};
/// let h = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 })?;
/// assert_eq!(histogram_total(&h), 0);
/// # Ok::<(), ricemath_verify::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/histogram.md#histogram_total`.
/// - Source: none; the method section states the definition.
#[must_use]
pub fn histogram_total<const X: usize, const Y: usize>(h: &Histogram<X, Y>) -> u64 {
    h.cells
        .iter()
        .flatten()
        .copied()
        .chain([h.under, h.over, h.nan])
        .fold(0, u64::saturating_add)
}

/// The first error bin reaching rank `max(1, ceil(num * n / den))` among the `n`
/// cases inside the axis. Empty cells give `None`; outside counts are excluded.
/// Use it to find the error bin below which a given share of cases lies.
///
/// # How it fits
///
/// It reads the counts that [`Histogram::add`] made and uses the total of [`histogram_total`]. See also [quantile](https://en.wikipedia.org/wiki/Quantile).
///
/// # Errors
/// Returns [`Error::InvalidInput`] named `den` if zero, then `num` if greater than `den`.
///
/// # Examples
/// ```
/// use ricemath_verify::histogram::{Axis, Histogram, error_quantile};
/// let mut h = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 })?;
/// h.add(0.5, Some(2));
/// assert_eq!(error_quantile(&h, 1, 2)?, Some(2));
/// # Ok::<(), ricemath_verify::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/histogram.md#error_quantile`.
/// - Source: none; the method section states the definition.
pub fn error_quantile<const X: usize, const Y: usize>(
    h: &Histogram<X, Y>,
    num: u64,
    den: u64,
) -> Result<Option<usize>, Error> {
    if den == 0 {
        return Err(invalid("den", "must be nonzero"));
    }
    if num > den {
        return Err(invalid("num", "must not exceed den"));
    }
    let n: u128 = h.cells.iter().flatten().map(|&v| u128::from(v)).sum();
    let (num, den) = (u128::from(num), u128::from(den));
    // Split before multiplication: n can exceed u64, but n % den and num cannot.
    let rank = ((n / den) * num + ((n % den) * num).div_ceil(den)).max(1);
    let mut cumulative = 0_u128;
    for j in 0..Y {
        cumulative += h
            .cells
            .iter()
            .filter_map(|row| row.get(j))
            .map(|&v| u128::from(v))
            .sum::<u128>();
        if cumulative >= rank {
            return Ok(Some(j));
        }
    }
    Ok(None)
}

#[rustfmt::skip]
#[path = "generated/histogram.rs"]
mod forms;
pub use forms::*;
