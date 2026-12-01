# Write a markdown accuracy report

Write a markdown report (counts per tolerance tier, failures, largest ULP distance, largest absolute error and a heat map of error by input bin) of a `Score` for `f32` or `f64` results.

## Compute the report text

Run this body in a Rust test returning `Result<(), ricemath_verify::Error>`.
```rust
use ricemath_verify::histogram::{Axis, Histogram};
use ricemath_verify::report::write_markdown;
use ricemath_verify::score::{Score, write_summary};
use ricemath_verify::tolerance::Tolerance;

let histogram = Histogram::<1, 3>::new(Axis::Linear { lo: 0.0, hi: 1.0 })?;
let mut score = Score::new([Tolerance::<f64>::ulps(0)], histogram)?;
score.add(7, 0.5, 1.0, 1.5); // case 7, input 0.5, expected 1.0, got 1.5 (dimensionless)
let mut text = String::new();
write_markdown(&mut text, "sample", &score).unwrap();
let mut line = String::new();
write_summary(&mut line, &score).unwrap();
println!("{text}{line}");
assert!(text.starts_with("## sample\n\n| measure | value |\n"));
assert!(text.contains("| largest absolute error | 0.5 (case 7) |\n"));
assert!(Histogram::<1, 3>::new(Axis::Linear { lo: 1.0, hi: 0.0 }).is_err());
Ok(())
```

## Inputs and rules

| Name | Unit | Valid range; outside it |
|---|---|---|
| `title` | Text | Any text; written as given after `## `. |
| `score` | Score | Built with `Score::new(tiers, histogram)`; `add(case, x, expected, got)` adds one case. |
| writer `w` | `core::fmt::Write` | A `String` or any writer; a writer error is returned as `core::fmt::Error`. |

## Handle errors

`write_markdown` and `write_summary` fail only when the writer fails. `Histogram::new` and `Score::new` return `InvalidInput` for a bad axis or bad tiers.

## Accuracy on the fixture set

The [validation report](../validation-report.json) has 8 fixture rows per type for each function; `worst` is 0 (exact text comparison).

| Function | Rows per type | f64 worst | f32 worst |
|---|---|---|---|
| `write_summary` | 8 | 0 | 0 |
| `write_markdown` | 8 | 0 | 0 |

## Pitfalls to avoid

Floating values are written in Python `repr` form, and an absent maximum is written `-`. The fixture rows use 3 tiers, 4 input bins and 8 error bins; other sizes are not in the fixtures. See [report rules](../../spec/report.yaml) and [score rules](../../spec/score.yaml).

## Related tasks and functions

[Check a result against tolerance tiers](check-result-against-tolerance-tiers.md), or [read fixture files](read-fixture-tsv-files.md).
