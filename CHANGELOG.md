# Changelog

## Unreleased

- `python/`: ctypes package, fixture and thread tests, and `docs/python.md` with an example checked by the gate.
- `wasm/`: WebAssembly module, private JavaScript wrapper, types, fixture replay and `docs/wasm.md` with an example run by the gate.
- `capi/`: C99 library with 55 functions, generated header, tests and `docs/c-api.md` with an example run by the gate.

## 0.1.0 (not yet published)

- Modules written by the rows of release 0.1: `tolerance` (`Tolerance`, `check`, `first_passing`),
  `histogram` (`Axis`, `XBin`, `x_bin`, `error_bin`, `Histogram`), `table` (`Table`, `Records`, `Record`,
  `parse_table`, `read_file`), `field` (`parse_f64`, `parse_f32`, `Expect`, `parse_expect`, `List`, `list`,
  `write_repr_f64`), `vector` (`l2_norm`, `rel_l2_error`, `rel_max_error`, `max_abs_error`), `fractional`
  (`ulp_error`), `score` (`Score`, `write_summary`) and `report` (`write_markdown`).
- Items re-exported at the crate root.
- Validation report: `examples/validation_report.rs` and its committed output
  `docs/validation-report.json` (rows and largest error of each of the 24 functions and type), compared by
  the gate. README function table and PLAN accuracy table are made from it.
- Version 0.1.0; `publish = false` stays until the owner publishes.

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm `sqrt`, `frexp`, `ldexp`), `Error` with the input
  checks.
- `ulp`: `ulp_distance`, `ulp_size`; `metric`: `Class`, `class`, `class_match`, `abs_error`, `rel_error`;
  unit tests and the replay of every fixture row.
- Stub modules and specs for the other 18 functions; fixtures for all 24 functions from exact Python models
  with a second route and numpy; fixture and spec checks in the gate.
- Report harness `tools/verify/` (V0: adapter interface, runner, scoring, report template) and the draft
  report `docs/reports/v1-fft.md` (V1, not published), with its results file and MANIFEST.
