//! A markdown report of a score, written to any `core::fmt::Write`.
//!
//! Status: planned. Row `MARKDOWN-REPORT` writes this module and its test file
//! `tests/report.rs`, and sets `status: implemented` in `spec/report.yaml`. Nothing else is in
//! this file yet. It needs the modules `score` and `field`.
//!
//! Function to write (keep the signature exactly; design point G10 of `PLAN.md`):
//!
//! ```text
//! pub fn write_markdown<W: core::fmt::Write, T: Float, const N: usize, const X: usize,
//!     const Y: usize>(w: &mut W, title: &str, score: &Score<T, N, X, Y>)
//!     -> core::fmt::Result
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/report.yaml` | `write_markdown` | `exact.tsv write_markdown` |
//!
//! Output, line by line (each line ends with '\n'; `<r(v)>` is
//! `crate::field::write_repr_f64` of `v.to_f64()`; the title is written as given):
//!
//! ```text
//! ## <title>
//! (empty line)
//! | measure | value |
//! |---|---|
//! | cases | <cases> |
//! | tier <t+1>: <tol> | <passed(t)> |       one line per tier t = 0..N
//!     <tol> = "abs <r(abs)> + rel <r(rel)>" for AbsRel, "<n> ULP" for Ulps(n)
//! | failed | <failed> |
//! | class mismatch | <class_mismatches> |
//! | no verdict | <unscored> |
//! | largest ULP distance | <d> (case <i>) |   or "| largest ULP distance | - |"
//! | largest absolute error | <r(a)> (case <i>) |   or "| largest absolute error | - |"
//! (empty line)
//! | input bin | e0 | e1 | ... | e<Y-1> |
//! |---|---|...|---|                        Y + 1 cells of "---"
//! | <i> | <cell(i, 0)> | ... | <cell(i, Y-1)> |    one line per input bin i = 0..X
//! (empty line)
//! outside the input range: under <under>, over <over>, NaN <nan>
//! ```
//!
//! The fixture rows use `N = 3`, `X = 4`, `Y = 8`; the argument text is
//! `<title>|<the argument text of a write_summary row>`. The value is the whole text.
