# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm `sqrt`, `frexp`, `ldexp`), `Error` with the input
  checks.
- `ulp`: `ulp_distance`, `ulp_size`; `metric`: `Class`, `class`, `class_match`, `abs_error`, `rel_error`;
  unit tests and the replay of every fixture row.
- Stub modules and specs for the other 18 functions; fixtures for all 24 functions from exact Python models
  with a second route and numpy; fixture and spec checks in the gate.
- Report harness `tools/verify/` (V0: adapter interface, runner, scoring, report template) and the draft
  report `docs/reports/v1-fft.md` (V1, not published), with its results file and MANIFEST.
