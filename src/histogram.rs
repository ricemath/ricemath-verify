//! A fixed-bin histogram of the error (in ULP) against the input value: the data of a heat
//! map.
//!
//! Status: planned. Row `ERROR-HISTOGRAM` writes this module and its test file
//! `tests/histogram.rs`, and sets `status: implemented` in `spec/histogram.yaml`. Nothing else
//! is in this file yet.
//!
//! Items to write (keep the signatures exactly; design point G8 of `PLAN.md`):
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
