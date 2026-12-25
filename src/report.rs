//! A markdown report of a score, written to any `core::fmt::Write`.
//!
//! The tests are in `tests/report.rs`, and the specification is in `spec/report.yaml`. It uses the modules `score` and `field`.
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

use crate::field::write_repr_f64;
use crate::float::Float;
use crate::score::Score;
use crate::tolerance::Tolerance;

/// Writes a score in the fixed markdown layout of the module documentation.
/// Floating values use Python repr form; absent maxima use `-`. No allocation.
/// Every title and score is accepted; the title is written verbatim.
/// Use it to print a finished score as a markdown report.
///
/// # How it fits
///
/// It reads a score built with [`crate::score::Score::add`]; the one-line form is [`crate::score::write_summary`]. See also [Markdown](https://en.wikipedia.org/wiki/Markdown).
///
/// # Errors
///
/// Returns [`core::fmt::Error`] as soon as the caller's writer returns an error.
///
/// # Examples
///
/// ```
/// use ricemath_verify::histogram::{Axis, Histogram};
/// use ricemath_verify::score::Score;
/// use ricemath_verify::tolerance::Tolerance;
/// let histogram = Histogram::<1, 3>::new(Axis::Linear { lo: 0.0, hi: 1.0 })?;
/// let mut score = Score::new([Tolerance::<f64>::ulps(0)], histogram)?;
/// score.add(7, 0.5, 1.0, 1.5);
/// let mut text = String::new();
/// ricemath_verify::report::write_markdown(&mut text, "sample", &score).unwrap();
/// assert!(text.starts_with("## sample\n\n| measure | value |\n"));
/// assert!(text.contains("| largest absolute error | 0.5 (case 7) |\n"));
/// # Ok::<(), ricemath_verify::Error>(())
/// ```
///
/// # References
///
/// - Method: `docs/methods/report.md#write_markdown`.
/// - Source: none; the method section states the definition.
pub fn write_markdown<
    W: core::fmt::Write,
    T: Float,
    const N: usize,
    const X: usize,
    const Y: usize,
>(
    w: &mut W,
    title: &str,
    score: &Score<T, N, X, Y>,
) -> core::fmt::Result {
    writeln!(w, "## {title}\n\n| measure | value |\n|---|---|")?;
    writeln!(w, "| cases | {} |", score.cases())?;
    for (t, tier) in score.tiers().iter().enumerate() {
        write!(w, "| tier {}: ", t + 1)?;
        match *tier {
            Tolerance::AbsRel { abs, rel } => {
                w.write_str("abs ")?;
                write_repr_f64(w, abs.to_f64())?;
                w.write_str(" + rel ")?;
                write_repr_f64(w, rel.to_f64())?;
            }
            Tolerance::Ulps(n) => write!(w, "{n} ULP")?,
        }
        writeln!(w, " | {} |", score.passed(t))?;
    }
    writeln!(w, "| failed | {} |", score.failed())?;
    writeln!(w, "| class mismatch | {} |", score.class_mismatches())?;
    writeln!(w, "| no verdict | {} |", score.unscored())?;
    match score.max_ulps() {
        Some((d, i)) => writeln!(w, "| largest ULP distance | {d} (case {i}) |")?,
        None => w.write_str("| largest ULP distance | - |\n")?,
    }
    w.write_str("| largest absolute error | ")?;
    match score.max_abs() {
        Some((a, i)) => {
            write_repr_f64(w, a.to_f64())?;
            writeln!(w, " (case {i}) |")?;
        }
        None => w.write_str("- |\n")?,
    }
    w.write_str("\n| input bin |")?;
    for j in 0..Y {
        write!(w, " e{j} |")?;
    }
    w.write_str("\n|---|")?;
    for _ in 0..Y {
        w.write_str("---|")?;
    }
    w.write_char('\n')?;
    let histogram = score.histogram();
    for i in 0..X {
        write!(w, "| {i} |")?;
        for j in 0..Y {
            write!(w, " {} |", histogram.cell(i, j))?;
        }
        w.write_char('\n')?;
    }
    writeln!(
        w,
        "\noutside the input range: under {}, over {}, NaN {}",
        histogram.under(),
        histogram.over(),
        histogram.nan()
    )
}
