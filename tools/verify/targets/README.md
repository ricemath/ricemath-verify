# Rust target runners (test runs only)

One Cargo package per target, outside the workspace of this repository (its own `[workspace]`, its
own lock file). The runner reads one float per line on stdin (a complex value is two lines, re then
im), takes the transform (`dft` or `rfft`) and the precision (`f64` or `f32`) as arguments, and
writes the output type, then one float per line. Exit code 2 means that it refused the input.

Status (2026-12-22):

| target | version | licence (Cargo.toml of the archive) | state |
|---|---|---|---|
| rustfft | 6.4.1 | MIT OR Apache-2.0 | runner written (`rustfft/`); not built: dependency archives not vendored |
| oxifft | 0.4.2 | Apache-2.0 | no runner yet; dependency archives not vendored |
| scirs2-fft | 0.6.6 | Apache-2.0 | not run; dependency archives not vendored |
| apollo-fft | 0.34.0 | MIT | not run; dependency archives not vendored |

The archives are in `docs/sources/crates/` (see `PROVENANCE.md`). The licence file inside each
archive was not yet checked. The dependency archives are still to be fetched through the input
service into `docs/sources/crates/`, with a `.cargo/config.toml` of the runner that points to the
vendored sources. The gate does not build a target. The harness adapter `runner_target` in
`tools/verify/harness.py` uses a runner binary at `target/verify-targets/<name>/release/` when it
exists. `tools/check_fft_targets.py` (run by the gate) fails when a manifest of a published package
names one of the four crates.
