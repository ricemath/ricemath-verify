# ricemath-verify how-to guides

Guides for computing ULP distance, absolute error, relative error, tolerance-tier checks, vector norm errors, fixture reading and markdown accuracy reports of `f32` and `f64` results. Back to the [README](../../README.md).

## What you can compute

- [Compute absolute and relative error of a computed value](absolute-and-relative-error-of-a-computed-value.md): `abs_error` and `rel_error` of one result.
- [Compute ULP distance of two floating-point numbers](ulp-distance-of-two-floats.md): `ulp_distance`, `ulp_size` and `class_match`.
- [Check a result against tolerance tiers](check-result-against-tolerance-tiers.md): `check` and `first_passing` with absolute, relative or ULP bounds.
- [Compute norm errors of vectors](norm-errors-of-vectors.md): `l2_norm`, `rel_l2_error`, `rel_max_error` and `max_abs_error`.
- [Compute error in fractions of an ULP of an oracle](error-in-ulps-of-an-oracle.md): `ulp_error` against a high-precision value.
- [Read ricemath fixture TSV files](read-fixture-tsv-files.md): `parse_table`, `read_file`, `parse_f64` and `parse_f32`.
- [Write a markdown accuracy report](write-markdown-accuracy-report.md): `write_markdown` and `write_summary` of a `Score`.

## Which function do I need?

| Question or synonym | Page |
|---|---|
| How far apart are two floats? ULP difference, units in the last place, float distance | [ULP distance](ulp-distance-of-two-floats.md) |
| How big is one ULP at this value? Machine spacing, `nextafter` gap | [ULP distance](ulp-distance-of-two-floats.md) |
| Absolute error, relative error, percent error | [Absolute and relative error](absolute-and-relative-error-of-a-computed-value.md) |
| Does my result pass a tolerance? `assert_close`, `approx_eq`, atol and rtol | [Tolerance tiers](check-result-against-tolerance-tiers.md) |
| Which accuracy tier does a result meet? | [Tolerance tiers](check-result-against-tolerance-tiers.md) |
| Error of a vector or array, L2 norm, max norm, relative norm error | [Norm errors](norm-errors-of-vectors.md) |
| Error in ULP against an `f64` oracle or reference | [Error in ULPs of an oracle](error-in-ulps-of-an-oracle.md) |
| Read a `.tsv` fixture, tab-separated table, test vectors file | [Fixture TSV files](read-fixture-tsv-files.md) |
| Accuracy report, markdown table, error heat map, summary line | [Markdown accuracy report](write-markdown-accuracy-report.md) |

## Pages still to write

None. Every task group of the README has a page.
