//! Writes the validation report (one JSON line for each function and type of the fixture plan) to the path of the first argument.
//!
//! Every row of `tests/fixtures/` is replayed with the closures of the test files in `tests/`;
//! the replay helper panics on a failed row, so a written report means that every row passed.

#[path = "../tests/common/mod.rs"]
#[expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "the fixture helpers of the tests panic on a bad fixture; tests/common/ is not changed"
)]
mod common;

use core::fmt::Write as _;

/// The closures of the test files, in the order of the table `PLAN` of `tests/fixtures.rs`.
#[expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "these closures are the ones of the test files, which may unwrap and index"
)]
mod replays;

/// Adds the line of one `(function, type)` pair.
fn line(out: &mut String, function: &str, ty: &str, r: &common::Report) -> core::fmt::Result {
    let (rows, error_rows, x_rows) = r.counts();
    writeln!(
        out,
        "  {{\"function\":\"{function}\",\"type\":\"{ty}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{:.3e}}},",
        r.worst
    )
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: validation_report <output path>")?;
    let mut body = String::new();
    for (function, ty, report) in replays::all() {
        line(&mut body, function, ty, &report)?;
    }
    // The last entry has no comma.
    let body = body.trim_end().trim_end_matches(',');
    std::fs::write(path, format!("[\n{body}\n]\n"))?;
    Ok(())
}
