Plan: add perl/lib/.../Verify/FFI.pm, Error.pm, edit Verify.pm (table-driven subs), MANIFEST, new t/02-part2.t.
The header exports 11 of the 20 named functions; per the owner answer I bind those and list nine (parse_expect, list, write_repr_f64/f32, x_bin, error_bin, merge_histograms, histogram_total, error_quantile) as not yet bound in POD.
Wrote Error.pm, FFI.pm, Verify.pm, t/02-part2.t, MANIFEST.
This machine has no cargo and perl commands need approval, so nothing was run: no build, no prove, no lint. The test expectations are IEEE facts and docs/c-api.md example outputs, not a Rust run.
Last line: stopping after commit.
