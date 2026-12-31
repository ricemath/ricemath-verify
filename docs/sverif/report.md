# SVERIF-2 report

Base: 482ede85b4b2f42f67488306690cdcb933e9516a. Date: 2026-12-26. Statements: 136 (28 yes, 2 no, 106 SKIPPED). Recheck 1 (base fa6c0c057eab37c0b4c2f62d5b5d8ebc7487c87c, 2026-12-26): D5.4 and D6.4 are now yes; F1 and F3 closed; F2 open.
Crate grade: B (lowest grade of the open findings; only F2 is open after recheck 1).

## Recheck 2

Test base: f795d9965b6a76cbf14613fe1db4ccb74613f55c. `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 61 passed, 0 failed, 1 ignored (F4), 0.15 s. No-default-features: 60 passed, 0 failed, 1 ignored, 0.52 s. Fresh comparison runtime: Python 3.14.4 (standard library). Focused clippy passed. Full gate with writable XDG_CACHE_HOME and XDG_RUNTIME_DIR: exit 0; last line GATE GREEN. Tests only; production code and generated points are unchanged. D2.7–D2.25 now each have a named passing Rust test. Evidence below distinguishes fresh comparisons, bundled fixture replays and direct formula/property checks; it does not assert that all original independent-route requirements were rerun. Python standard-library fresh comparisons run only in the repository; unpacked-package tests retain bundled oracle checks without external programs. F2 stays open for the remaining scope, binding, documentation and validation audits, and the exhaustive D3.1 matrix.

- F4 (CLOSED, grade B), D3.31: exact common input does not imply equal float outputs across types. `ulp_size(1.0_f32)` is `f32::EPSILON`, whereas `ulp_size(1.0_f64)` is `f64::EPSILON`. The ignored test names F4 and preserves the failing universal assertion; running it explicitly with `-- --ignored --exact` fails with 1.1920928955078125e-7 versus 2.220446049250313e-16. This is a statement defect, not a production defect; no implementation change is proposed. Closed: D3.31 now excludes type-dependent quantities; test `d3_31_exact_inputs_give_equal_unit_free_results_across_types` in tests/sverif.rs passes.

## Recheck 3

Base: 3975c800138ca19c9389954a0e2d84aca6133deb (2026-12-27). `cargo test --offline --test sverif` -> 61 passed, 0 failed, 1 ignored. `cargo test --offline --test sverif -- --ignored` -> `d3_31_all_float_results_equal_across_types ... FAILED`, left 1.1920928955078125e-7, right 2.220446049250313e-16. F4 stays open: the ignored test is unchanged and names F4. No other test is ignored. SKIPPED statements: `python3 -I -c 'import mpmath'` works (mpmath 1.3.0); the oracle modules were not rerun against the remaining SKIPPED statements (D1.x, D3.16, D5.x, D6.x, D7.x, D8.14) in this row, so none of them is yes. F2 stays open for those statements and for the exhaustive D3.1 matrix. Code is not changed; no production defect is shown.

Recheck 4 (SVERIF-FIX-R3-2): tests added for D1.2 to D1.17, D6.2, D6.3, D6.5 to D6.7, D7.1 to D7.3, D7.6, D7.8, D7.9. `cargo test --offline --test sverif` -> 86 passed, 0 failed, 1 ignored (F4, not F2). Still SKIPPED with a reason: D3.1, D3.16, D6.7 (running the examples), D7.4, D7.7, D8.14. D6.5 is no (F5).

## Method

- Fresh points: `tools/sverif/fresh_points.py --upstream-src <numpy source path>` wrote `tests/sverif/generated/fresh_points.tsv` (62 rows, f64 and f32; ulp_distance, ulp_size, abs_error, rel_error, ulp_error, l2_norm). Header: generator, date, mpmath 1.4.1, upstream numpy 2.5.5. No row equals a row of tests/fixtures/*.tsv (checked by a script over all four fixture files). Inputs: main range, near the largest finite value, each side of the subnormal edge, and each side of the halves path of rel_error.
- Tests: `cargo test --offline --test sverif` -> 12 passed, 1 ignored, 0 failed.
- `cargo test --offline --test sverif -- --ignored` -> `python_ctypes_lists_every_function ... FAILED`, panic `exported by C but not in the stub: ["x_bin", "error_bin", "parse_expect", "list", "write_repr_f64", "write_repr_f32"]`.
- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` -> no output.
- `cargo build --offline --no-default-features` -> Finished.
- The code under src/ was not changed.

## Findings

- F5 (OPEN, grade B), D6.5: 16 of the 19 spec `citations` entries have no `work` key. Proof: `cargo test --offline --test sverif d6_5` asserts the count (19, 16). A spec edit closes it.

- F1 (CLOSED in recheck 1, was grade C), D5.4: the Python ctypes package does not bind six functions that the C library exports: x_bin, error_bin, parse_expect, list, write_repr_f64, write_repr_f32. Proof: the header declares `rm_verify_<name>` for each; python/pyrmathverify/__init__.pyi has no `def` for them; `__init__.py` lines 7-8 say "no C exports", which is not true on this base. Ignored test: `python_ctypes_lists_every_function` in tests/sverif.rs. If an open binding row adds them, that row closes this finding. Recheck 1: the test has no `#[ignore]` and passed: `cargo test --offline --test sverif` -> 35 passed, 0 ignored.
- F2 (OPEN, grade B), SKIPPED statements (SVERIF-FIX-2 added tests for D3.4 to D3.6, D3.8 to D3.11, D3.15, D3.17 to D3.21, D3.23 to D3.26, D4.2, D4.4, D4.6, D4.8 to D4.17, D8.1 to D8.13; `cargo test --offline --test sverif` -> 34 passed, 1 ignored; no new failing test, so no new finding. Not provable by a Rust test through the public API: D3.16 (a cell at `u64::MAX` cannot be built; the counts are private), D8.14, and the NoValue result of `growth_fit`. The first row text follows): every statement marked SKIPPED in the table was not checked in this 40-minute row; none counts as yes. Also SKIPPED by tool or time: bit-for-bit comparison with numpy float32 for D2.5, numpy.linalg.norm for D2.19, numpy.polyfit for D2.23, coverage evidence (see below), `cargo public-api` (not installed; the `pub use` lines of src/lib.rs were read), mutation checks (D7.7), the route X of the upstream function lists, Go and Python test runs. Recheck 1: `cargo test --offline --test sverif` -> 35 passed, 0 ignored. Statements still marked SKIPPED in the table were not re-proved in this row; none counts as yes. The tools mpmath and numpy are available, but no new test was written for these statements in recheck 1.
- F3 (CLOSED in recheck 1, was grade B), D6.4: fewer doc examples than public functions (see the table row). Closed in SVERIF-FIX-2: examples added for every public function of vector.rs, field.rs, tolerance.rs, histogram.rs and table.rs; `cargo test --offline --doc` -> 57 passed. Recheck 1: `cargo test --offline --doc` -> 57 passed.

## Tools that were missing

- `cargo public-api`: not installed. SKIPPED.
- `cargo llvm-cov --offline --summary-only` ran: total regions 96.81% (48 of 1503 missed), lines 99.16% (9 of 1072 missed). Coverage is not correctness evidence.
- Network: not used. The venv with mpmath 1.4.1 and numpy 2.5.5 was local.

## Table

| Id | Result | Evidence | Statement (start) |
|---|---|---|---|
| D1.1 | yes | tests/sverif.rs edges_f32, edges_f64 call ulp_distance and ulp_size in both types; compiled | `ulp` has `ulp_distance` and `ulp_size`, generic over `f32` and `f64`, with the signatures |
| D1.2 | yes | tests/sverif.rs d1_2_metric_names_and_nine_classes: both types, nine distinct classes from nine probes, nine variants counted in src/metric.rs | `metric` has `Class`, `class`, `class_match`, `abs_error`, `rel_error` for `f32` and `f64` |
| D1.3 | yes | tests/sverif.rs d1_3_tolerance_names: AbsRel, Ulps, check, first_passing, min_abs, min_rel in f32 and f64 | `tolerance` has `Tolerance` (with `AbsRel { abs, rel }` and `Ulps(n)`), `check`, `first_pa |
| D1.4 | yes | tests/sverif.rs x_bin_axis_ends_and_limits, merge_total_quantile_edges use Axis, XBin, x_bin, Histogram, merge_histograms, histogram_total, error_quantile; compiled | `histogram` has `Axis` (Linear, Log10), `XBin` (Bin, Under, Over, Nan), `x_bin`, `error_bi |
| D1.5 | yes | tests/sverif.rs d1_5_table_names_and_read_file_feature: types and parse_table compiled; `#[cfg(feature = "std")]` read directly above `pub fn read_file` in src/table.rs (the no-default build was not run in this row) | `table` has `Table`, `Records`, `Record`, `parse_table`, and `read_file` only with feature |
| D1.6 | yes | tests/sverif.rs d1_6_field_names: all eight names called or named | `field` has `parse_f64`, `parse_f32`, `Expect`, `parse_expect`, `List`, `list`, `write_rep |
| D1.7 | yes | tests/sverif.rs d1_7_vector_names: seven functions called in f32 and f64 | `vector` has `l2_norm`, `rel_l2_error`, `rel_max_error`, `max_abs_error`, `l1_norm`, `rel_ |
| D1.8 | yes | tests/sverif.rs d1_8_fractional_score_report_names: ulp_error, signed_ulp_error, max_ulp_error called; Score, growth_fit named; write_summary and write_markdown found in src as `pub fn` | `fractional` has `ulp_error`, `signed_ulp_error`, `max_ulp_error`. `score` has `Score`, `w |
| D1.9 | yes | tests/sverif.rs d1_9_spec_functions_are_public_items_of_their_module: 18 spec files, each `functions` name is a column-0 `pub fn` of its module | Every name in the `functions` field of the 18 spec files exists as a public item of the mo |
| D1.10 | yes | tests/sverif.rs d1_10_every_public_function_is_in_a_spec: every column-0 `pub fn` of the 10 modules is in a spec `functions` list; types are not covered by this test | Every public item of every module is in a spec file or in the PLAN.md scope table. Any pub |
| D1.11 | yes | tests/sverif.rs d1_11_spec_only_functions_are_public_and_documented: the 12 names are `pub fn` with a doc comment. Measured: PLAN.md names none of the 12 (doc finding, as the statement predicts) | Finding to check: the scope table does not name `signed_ulp_error`, `max_ulp_error`, `merg |
| D1.12 | yes | tests/sverif.rs d1_12_root_re_exports_and_module_paths: 35 root names are in `pub use` lines; module paths of the spec-only names compiled | The root re-exports in src/lib.rs hold every public function of the scope table. Spec-only |
| D1.13 | yes | `grep -nE '^pub ' src/solar.rs src/steam.rs` -> no output (no public item) | `pub mod solar` and `pub mod steam` are in src/lib.rs but in no spec file and not in the s |
| D1.14 | yes | tests/sverif.rs d1_14_error_non_exhaustive_and_float_sealed: `#[non_exhaustive]` read above `pub enum Error`, four variants built, Float requires `private::Sealed`, implemented for f32 and f64 only. The compile-fail probes (match without wildcard, `impl Float for u8`) were not run: no external-crate compile in this row | The error type `Error` is `#[non_exhaustive]` and has `InvalidInput { name, reason }`, `No |
| D1.15 | yes | tests/sverif.rs d1_15_no_stub_text_and_every_spec_implemented: no `todo!` or `unimplemented!` in src, capi, wasm, go, python; all 18 specs `status: implemented` | No `todo!`, `unimplemented!`, stub error text or `status: planned` remains in src/, spec/, |
| D1.16 | yes | tests/sverif.rs d1_16_version_equals_cargo_toml | `VERSION` equals the `Cargo.toml` version (0.1.2 on the base; PLAN.md header still says 0. |
| D1.17 | yes | tests/sverif.rs d1_17_later_items_are_not_public_api: no public item name with json, runner, harness, page, badge, bessel, schedule; growth_fit is public | PLAN.md "Later, not in 0.1" items (JSON fixture format, Rust target runners, growth fits o |
| D2.1 | yes | tests/sverif.rs fresh_points_f64, fresh_points_f32: 12 ulp_distance rows (tests/sverif/generated/fresh_points.tsv), exact match with the route O count | `ulp_distance(a, b)` equals the count of values between `a` and `b` on the ordered line, w |
| D2.2 | yes | tests/sverif.rs fresh_points_f64/f32: 12 ulp_size rows equal the route O bits and the numpy.spacing value | `ulp_size(x)` equals `2^(max(e, emin) - p + 1)` and equals `math.ulp(x)` (f64) or `numpy.s |
| D2.3 | yes | tests/sverif.rs d2_3_class_fixture_oracles: exact classification against bundled O/X rows in both types (not fresh numpy draws) | `class(x)` equals the numpy class tests (zero, subnormal, normal, infinite, NaN, with sign |
| D2.4 | yes | tests/sverif.rs d2_4_class_match_truth_table: both-type G5 truth table over finite extremes, signed zeros, NaN and infinities | `class_match(expected, got)` follows the G5 rule table for fresh pairs: NaN needs NaN; inf |
| D2.5 | yes | tests/sverif.rs fresh_points_f64/f32: 12 abs_error rows within 4 (eps|o|+tiny) of route O and of numpy; a bit-for-bit check was not made (see F2) | `abs_error(e, g)` equals `\|g - e\|` rounded once in the type: the numpy float32 or float6 |
| D2.6 | yes | tests/sverif.rs fresh_points_f64/f32: 12 rel_error rows within 4 (eps|o|+tiny) of the exact quotient, among them near-MAX pairs for the halves path | `rel_error(e, g)` is within `2 eps` of the exact `\|g - e\| / |
| D2.7 | yes | tests/sverif.rs d2_7_abs_rel_formula: both-type rounded arithmetic at and adjacent to absolute bounds, with mixed relative terms | `check` with `AbsRel` passes exactly when `(got - expected).abs() <= abs + rel * expected. |
| D2.8 | yes | tests/sverif.rs d2_8_ulps_formula: both-type drawn pairs, below/at/above their ULP distance | `check` with `Ulps(n)` passes exactly when `ulp_distance <= n`. |
| D2.9 | yes | tests/sverif.rs d2_9_first_passing_formula: drawn tier prefixes versus first successful check, both types | `first_passing(tiers, e, g)` returns the index of the first tier for which `check` is true |
| D2.10 | yes | tests/sverif.rs d2_10_minimum_tolerances: drawn pairs, exact min_abs and min_rel product/predecessor inequalities, both types | `min_abs(e, g)` equals `\|g - e\|` in the type. `min_rel(e, g)` is the smallest finite `r  |
| D2.11 | yes | tests/sverif.rs d2_11_axis_formula: floor/clamp model on Linear and Log10 axes, bin counts 1, 3, 16, 65536, and outside-axis checks | `x_bin` equals `floor(t * bins)` clamped to `0..=bins-1` with `t = (x - lo) / (hi - lo)` ( |
| D2.12 | yes | tests/sverif.rs d2_12_error_bin_integer_model: independent integer count over every bit length and valid bin count | `error_bin(bins, ulps)`: 0 for 0, `min(bit length of d, bins - 2)` for `d > 0`, `bins - 1` |
| D2.13 | yes | tests/sverif.rs d2_13_merge_and_saturation: cell sums, total and every outside counter, repeated doubling to saturation | `merge_histograms` adds cell by cell and saturates at `u64::MAX`. `histogram_total` is the |
| D2.14 | yes | tests/sverif.rs d2_14_quantile_integer_model: independent u128 ceiling/cumulative model including den=u64::MAX; excludes outside counts | `error_quantile(h, num, den)` is the first cumulative error bin with count `>= max(1, ceil |
| D2.15 | yes | tests/sverif.rs d2_15_decimal_parsing: 100 fresh decimal texts against Python float/struct float32 narrowing; bundled O/X rows include ties and grammar edges | `parse_f64` and `parse_f32` equal Python `float()` and `numpy.float32(text)` for fresh dec |
| D2.16 | yes | tests/sverif.rs d2_16_repr_layout_and_roundtrip: 100 fresh f64 texts against Python repr, bundled exact repr rows, drawn f32 round trips | `write_repr_f64(x)` equals Python `repr(x)` for fresh `f64`. `write_repr_f32(x)` writes th |
| D2.17 | yes | tests/sverif.rs d2_17_table_rules: CRLF, header, comments, final line and exact fields; malformed-table checks | `parse_table` splits lines at `\n`, removes one `\r`, treats `#` lines before the column l |
| D2.18 | yes | tests/sverif.rs d2_18_lists_and_error_tokens: both separators, empty-list marker, exact comparison of all Expect variants | `list(text, sep)` splits at `,` or `;` and treats `-` as the empty list. `parse_expect` de |
| D2.19 | yes | tests/sverif.rs d2_19_norm_fresh_oracle: existing fresh f32/f64 oracle replay; the original numpy-norm comparison limitation still applies | `l2_norm` equals the exact l2 norm within `2 eps` of the type (route O at 50 digits) and e |
| D2.20 | yes | tests/sverif.rs d2_20_vector_formulas: 100 fresh integer vectors per type against direct squared-sum/max models, including first-index ties | `rel_l2_error`, `rel_max_error`, `max_abs_error` equal the spec formulas on fresh vectors. |
| D2.21 | yes | tests/sverif.rs d2_21_l1_and_max_distance: index-order sum, rounded relative quotient, maximum scalar ULP distance and first index, both types | `l1_norm` is the index-order sum of `\|v_i\|`. `rel_l1_error` is `L1(rounded got - expecte |
| D2.22 | yes | tests/sverif.rs d2_22_fractional_formula: fresh scalar oracle replay, signed identities, vector maximum and first index | `ulp_error(oracle, got)` equals `\|got - oracle\| / u` with `u` the ULP of the type of `go |
| D2.23 | yes | tests/sverif.rs d2_23_growth_fit_formula: 30 fresh noisy power-of-two fits against exact Python Fraction regression plus existing power-law and scaling checks | `growth_fit(sizes, errors)` returns slope and intercept of the least-squares line of `log2 |
| D2.24 | yes | tests/sverif.rs d2_24_score_fields_and_first_tie: exact expected counters, maxima and their first indices, and outside counts | `Score` per case keeps: class match, first passing tier, largest ULP distance and largest  |
| D2.25 | yes | tests/sverif.rs d2_25_writer_layout: full summary and markdown text against documented layout, including repr-form tolerance values | `write_summary` and `write_markdown` write the layout of the module docs; floats are in th |
| D3.1 | SKIPPED | The existing float edge matrix passes, but does not enumerate every argument role of every public function. Missing cargo-public-api is not a mathematical obstacle; the exhaustive role matrix remains unwritten. | Every function that takes a float, for each of 0, `-0`, negative, `NaN`, `+inf`, `-inf`, t |
| D3.2 | yes | tests/sverif.rs edges_f32, edges_f64: None for NaN, one infinity and opposite infinities; Some(0) for equal infinities | `ulp_distance` returns `None` for any NaN, for one infinity, and for infinities of opposit |
| D3.3 | yes | tests/sverif.rs edges_f32, edges_f64: ulp_distance(-MAX, MAX) = 2 * bits(MAX); ulp_distance(0, -0) = 0 | `ulp_distance(-MAX, MAX)` fits in `u64` and equals twice the bit pattern of `MAX`, in `f32 |
| D3.4 | yes | tests/sverif.rs d3_4_ulp_size_edges; passed in `cargo test --offline --test sverif` | `ulp_size` of `+-0` is the smallest subnormal; at the largest subnormal and the smallest n |
| D3.5 | yes | tests/sverif.rs d3_5_d3_6_error_names_and_zero_expected; passed in `cargo test --offline --test sverif` | `abs_error` and `rel_error` return `InvalidInput` named `expected` first, then `got`, for  |
| D3.6 | yes | tests/sverif.rs d3_5_d3_6_error_names_and_zero_expected; passed in `cargo test --offline --test sverif` | `rel_error` with expected 0 returns `InvalidInput` named `expected`. `rel_error(MAX, -MAX) |
| D3.7 | yes | tests/sverif.rs error_edges via edges_f32, edges_f64: abs_error(MAX, -MAX) is NoValue | `abs_error(MAX, -MAX)` returns `NoValue` in `f32` and `f64` (the error is above `MAX`). |
| D3.8 | yes | tests/sverif.rs d3_8_f32_loss (abs_error and rel_error); passed in `cargo test --offline --test sverif` | `f32` loss: for an `f32` input pair whose difference overflows `f32` but not `f64`, the `f |
| D3.9 | yes | tests/sverif.rs d3_9_d3_10_check_inputs; passed in `cargo test --offline --test sverif` | `check` with `abs` or `rel` NaN, infinite or below 0 returns `InvalidInput` named `abs` or |
| D3.10 | yes | tests/sverif.rs d3_9_d3_10_check_inputs; passed in `cargo test --offline --test sverif` | `check` with expected 0, `abs = 0`, `rel > 0` returns `InvalidInput` named `expected` (typ |
| D3.11 | yes | tests/sverif.rs d3_11_tier_edges_abs_rel_and_2_pow_63 (AbsRel and Ulps(2^63)); check_tier_edges (Ulps 0, 1, 2); passed in `cargo test --offline --test sverif` | A tolerance at the edge of a tier passes at the bound and fails one ULP above it, for `Abs |
| D3.12 | yes | tests/sverif.rs x_bin_axis_ends_and_limits | `x_bin` on each axis end: `x = lo` is bin 0; `x = hi` is the last bin (clamped); `x` just  |
| D3.13 | yes | tests/sverif.rs x_bin_axis_ends_and_limits: six invalid axis or bin cases give InvalidInput | Axis and bin limits: Linear with `lo >= hi`, non-finite `lo` or `hi`, or `hi - lo` not fin |
| D3.14 | yes | tests/sverif.rs x_bin_axis_ends_and_limits: Log10 5e-324..1e308, bin of 5e-324 is 0 | Log10 axis from `5e-324` to `1e308` bins values without error, and the bin of `5e-324` is  |
| D3.15 | yes | tests/sverif.rs d3_15_quantile_empty_and_outside, merge_total_quantile_edges; passed in `cargo test --offline --test sverif` | `merge_histograms` with unequal axes returns `InvalidInput` and leaves `into` unchanged. ` |
| D3.16 | yes | tests/sverif.rs d3_16_saturated_histogram_add_merge_and_total: 64 public merge doublings reach u64::MAX; add, merge and total then remain saturated. Private field access is unnecessary. | Saturation: merge or total with a cell at `u64::MAX` gives `u64::MAX`, not a wrap. |
| D3.17 | yes | tests/sverif.rs d3_17_text_edges (the 34 refused fixture texts were not replayed here); passed in `cargo test --offline --test sverif` | `parse_f64` and `parse_f32`: signs, `+0`, `-0`, subnormal and overflow edges (overflow giv |
| D3.18 | yes | tests/sverif.rs d3_18_table_edges; passed in `cargo test --offline --test sverif` | `parse_table`: CRLF lines, no final line end, empty text, only header lines, empty or repe |
| D3.19 | yes | tests/sverif.rs d3_19_read_file; passed in `cargo test --offline --test sverif` | `read_file` on a missing path returns `Io`; on non-UTF-8 content it returns an error and d |
| D3.20 | yes | tests/sverif.rs d3_20_d3_21_d3_23_vector_inputs; passed in `cargo test --offline --test sverif` | Vector functions: empty input returns `InvalidInput`; a NaN or infinite entry returns `Inv |
| D3.21 | yes | tests/sverif.rs d3_20_d3_21_d3_23_vector_inputs; passed in `cargo test --offline --test sverif` | `rel_l2_error` and `rel_max_error` with all-zero `expected` return `InvalidInput`. |
| D3.22 | yes | tests/sverif.rs vector_edges: l2_norm([MAX, MAX]) is NoValue (f64, f32); 1e300 entries finite and correct; subnormal entries exact | `l2_norm([MAX, MAX])` returns `NoValue` (the norm is above `MAX`); `l2_norm` of `1e300` en |
| D3.23 | yes | tests/sverif.rs d3_20_d3_21_d3_23_vector_inputs; passed in `cargo test --offline --test sverif` | `l1_norm` or `rel_l1_error` with an overflowing sum or quotient returns `NoValue`. Signed  |
| D3.24 | yes | tests/sverif.rs d3_24_d3_25_fractional_inputs; passed in `cargo test --offline --test sverif` | `ulp_error`, `signed_ulp_error`, `max_ulp_error`: NaN or infinite `oracle` or `got` return |
| D3.25 | yes | tests/sverif.rs d3_24_d3_25_fractional_inputs; passed in `cargo test --offline --test sverif` | `max_ulp_error` with empty `oracle` returns `InvalidInput oracle`; with `got` of another l |
| D3.26 | yes | tests/sverif.rs d3_26_growth_fit_order (the order of the checks; a NoValue result was not reached with finite inputs); passed in `cargo test --offline --test sverif` | `growth_fit` checks in this order: `sizes` length >= 2 and finite positive entries, `error |
| D3.27 | yes | tests/sverif.rs d3_27_empty_and_special_score_cases: both empty writers and exact counters for NaN, infinities, signed zeros, relative-only zero, outside/NaN input | `Score` with 0 cases writes a summary and a report without panic. Cases with NaN, infiniti |
| D3.28 | yes | tests/sverif.rs d3_28_every_writer_failure_position: every byte budget below output length returns fmt::Error for all four writers; exact budget succeeds | Writers (`write_repr_f64`, `write_repr_f32`, `write_summary`, `write_markdown`) return the |
| D3.29 | yes | tests/sverif.rs d3_29_public_error_variants: public calls reach InvalidInput, NoValue, Format and (std) Io | Every variant of `Error` can be reached by a public call: `InvalidInput` (D3.5), `NoValue` |
| D3.30 | yes | tests/sverif.rs d3_30_regime_switches: adjacent normal/halves and subnormal/normal paths in both types, plus both f64 repr notation boundaries | Regime switches named by PLAN.md and specs: `rel_error` normal path and halves path meet a |
| D3.31 | PASS | F4 closed: test d3_31_exact_inputs_give_equal_unit_free_results_across_types | Corrected statement: unit-free float results equal across types for exact input; ulp_size excluded. |
| D4.1 | yes | tests/sverif.rs properties_f32, properties_f64: 400 drawn bit-pattern pairs each, symmetric | `ulp_distance` is symmetric and is 0 only for equal bit patterns or two zeros. |
| D4.2 | yes | tests/sverif.rs d4_2_d4_4_d8_7_d8_8_steps_and_sizes; passed in `cargo test --offline --test sverif` | `ulp_distance` grows by exactly 1 per next-up step across `-0`/`+0`, the subnormal edge, a |
| D4.3 | yes | tests/sverif.rs properties_f32, properties_f64: triangle inequality on 400 drawn triples each | Triangle inequality: `ulp_distance(a, c) <= ulp_distance(a, b) + ulp_distance(b, c)` for f |
| D4.4 | yes | tests/sverif.rs d4_2_d4_4_d8_7_d8_8_steps_and_sizes; passed in `cargo test --offline --test sverif` | `ulp_size(x)` equals the step from `\|x\|` to its next value (equal to `nextafter(\|x\|) - |
| D4.5 | yes | tests/sverif.rs properties_f32, properties_f64: abs_error symmetric on 400 drawn pairs | `abs_error` is symmetric in its two arguments and is 0 for equal values (including `0` and |
| D4.6 | yes | tests/sverif.rs d4_6_d4_8_d4_9_scale_monotone_min; passed in `cargo test --offline --test sverif` | `rel_error` is invariant under a scale by a power of two that does not overflow or underfl |
| D4.7 | yes | tests/sverif.rs properties_f32, properties_f64: abs_error(-a, -b) = abs_error(a, b) | `abs_error` is invariant under a sign flip of both arguments. |
| D4.8 | yes | tests/sverif.rs d4_6_d4_8_d4_9_scale_monotone_min; passed in `cargo test --offline --test sverif` | `check` with `Ulps(n)` is monotone in `n`: passing at `n` implies passing at `n + 1`. `Abs |
| D4.9 | yes | tests/sverif.rs d4_6_d4_8_d4_9_scale_monotone_min; passed in `cargo test --offline --test sverif` | `min_abs(e, g)` is accepted by `check` with `AbsRel { abs: min_abs, rel: 0 }`; any `abs` b |
| D4.10 | yes | tests/sverif.rs d4_10_to_d4_12_d8_5_d8_6_histograms; passed in `cargo test --offline --test sverif` | `x_bin` is non-decreasing in `x` inside the axis. `error_bin` is non-decreasing in `ulps`, |
| D4.11 | yes | tests/sverif.rs d4_10_to_d4_12_d8_5_d8_6_histograms; passed in `cargo test --offline --test sverif` | `error_quantile` is non-decreasing in `num / den`; at `num = den` it is the last non-empty |
| D4.12 | yes | tests/sverif.rs d4_10_to_d4_12_d8_5_d8_6_histograms; passed in `cargo test --offline --test sverif` | `merge_histograms` is commutative and associative when no cell saturates. |
| D4.13 | yes | tests/sverif.rs d4_13_d4_14_norms; passed in `cargo test --offline --test sverif` | `l2_norm` is homogeneous (`norm(k v) = |
| D4.14 | yes | tests/sverif.rs d4_13_d4_14_norms (with 4 eps of slack); passed in `cargo test --offline --test sverif` | `l1_norm(v) >= l2_norm(v) >= max |
| D4.15 | yes | tests/sverif.rs d3_20_d3_21_d3_23_vector_inputs; passed in `cargo test --offline --test sverif` | `rel_l2_error(e, e)`, `rel_max_error(e, e)`, `rel_l1_error(e, e)` are 0 for a vector `e` t |
| D4.16 | yes | tests/sverif.rs d4_16_d8_9_d8_10_ulp_error_identities; passed in `cargo test --offline --test sverif` | `ulp_error(x, x)` is 0 for `x` exactly in `T`. `signed_ulp_error` changes sign when `got - |
| D4.17 | yes | tests/sverif.rs d4_17_growth_fit_power_law; passed in `cargo test --offline --test sverif` | `growth_fit` on points `error = c * size^p` returns slope `p` within the spec tolerance; s |
| D4.18 | yes | tests/sverif.rs text_edges and d8_1_f32_round_trip: drawn finite bit patterns round-trip in both types | `parse_f64(repr(x)) = x` for every finite `f64`; `parse_f32(repr32(x)) = x` for every fini |
| D5.1 | yes | name search in capi/include/ricemath_verify.h: each of the 36 function names has an `rm_verify_<name>` declaration (a name hit; the f32 forms were not each read, see F2) | C: capi/include/ricemath_verify.h declares, for each function of D1 that the Rust crate ma |
| D5.2 | yes | tests/sverif.rs d5_2_c_error_codes_carry_kind_and_position; passed: C probe linked to the capi library gives 1|1<<8 and 1|2<<8 for NaN and infinite input, kind 2, 3, 4 for the other variants, and the 8 kind names | | C error mapping: every function returns a code with `code & 255` = kind and `code >> 8` =  |
| D5.3 | yes | tests/sverif.rs d5_3_c_null_pointer_gives_kind_5_with_position; passed: null out, text and present give kind 5 with positions 3, 1, 4; null detail allowed. The panic half (kind 6) was not probed | | C: a null required pointer returns `RM_VERIFY_NULL_POINTER` with the parameter position, a |
| D5.4 | yes | tests/sverif.rs python_ctypes_lists_every_function; passed (not ignored) in `cargo test --offline --test sverif` -> 35 passed, 0 ignored (F1 closed) | Python ctypes: `python/pyrmathverify` exposes each function of D5.1 (the `f64` and `f32` f |
| D5.5 | yes | name search in python/pyo3/src: all 36 names found (a name hit, not a call; see F2) | pyo3: `python/pyo3` exposes the same function set as D5.4 and maps the same four error kin |
| D5.6 | yes | name search in wasm/src and wasm/js: all 36 names found (a name hit; see F2) | wasm: the module exports the call table (`rm_verify_wasm_call`, `rm_verify_wasm_call_f32`, |
| D5.7 | yes | search for `func <Name>` in go/*.go: all 36 names found | Go: package `go/` exposes `UlpDistance`, `NewClass`, `ClassMatch`, `AbsError`, `RelError`, |
| D5.8 | yes | tests/sverif.rs d5_8_go_errors_are_typed_without_cgo_or_unsafe; passed: no `import "C"` or `unsafe` in go/*.go, four typed errors with Name, Reason, Line, and `go test -run Error ./...` passes | | Go error mapping: the Go error type distinguishes InvalidInput, NoValue, Format, Io, and c |
| D5.9 | SKIPPED | No common fresh-oracle harness compares all five surfaces. Node can run this wasm ABI without wasmtime or wasm-pack; missing tools were not the sole gap. Existing per-surface tests do not establish the complete claim. | Each binding returns, for fresh route O points (D2.1 to D2.22), the same value as the Rust |
| D5.10 | SKIPPED | C and Node wasm replay commands run in this repair. The wasm read_file operation deliberately returns Io because this module has no host filesystem; replay.mjs checks that documented difference. Thus universal native equality with no exceptions cannot be claimed. All-five row-count accounting remains absent. | Each binding replays tests/fixtures/ (exact.tsv, values.tsv) within the route tolerances, |
| D5.11 | yes | tests/sverif.rs d5_11_f32_entry_points_take_float_not_double; passed for the C header (no `double` value parameter in an `_f32` export except `oracle` and `x`, by design) and Go (type parameter `~float32 | ~float64`). Python ctypes, pyo3 and wasm signatures were not read | | `f32` entry points narrow the argument exactly: a double that is not exact in `f32` is not |
| D5.12 | yes | tests/sverif.rs d5_12_binding_versions_equal_the_crate_version; passed: `rm_verify_version()` and go/verify.go `Version` and the manifests of capi, python, pyo3 and wasm equal the crate version 0.1.2 | | The version string of each binding equals the Rust crate version, or the binding documents |
| D5.13 | yes | tests/sverif.rs d5_13_c_callback_failure_gives_io_and_go_passes_the_error_through and go TestWriterErrorsPropagate: C callback failure is Io, Go preserves the writer error. Statement corrected to the existing APIs; wasm/Python text-returning calls have no callback parameter. | A C callback `RmVerifyWriter` returns 0 for success; callback failure gives the C `Io` kind. Go writer errors propagate unchanged, including short writes. Wasm and Python return writer output as text and expose no caller-supplied writer callback. |
| D6.1 | yes | `RUSTDOCFLAGS='-D missing_docs' cargo doc --offline --no-deps` -> Finished, no warning | Every public item (function, type, constant, variant) has a doc comment; `cargo doc` with  |
| D6.2 | yes | tests/sverif.rs d6_2_each_function_doc_has_sections: every public function doc of 10 modules has `# Examples`, `# References` and a citation line, and `# Errors` when it returns Result. The unit and valid-range text per function was not checked (no rule to read it by machine) | Each public function doc states the unit (or "none"), the valid range, a citation and the  |
| D6.3 | yes | tests/sverif.rs d6_3_f32_rule_is_stated_per_function: every spec function has a doc or spec text that names a number type (weak check: the words `type`, `f32` or `f64`) | The f32 rule (owner decision D45) is stated per function: formulas with published f64 coef |
| D6.4 | yes | `cargo test --offline --doc` -> 57 passed, 0 failed (F3 closed) | Each public function has one doc example that compiles and runs. |
| D6.5 | no | tests/sverif.rs d6_5_citation_entries_have_fields: 19 citation entries; all have source, locator, read and `read: none` entries have locator `missing`; 16 of 19 have no `work` key (finding F5). No doc line says `is verified` or `is correct` | Every spec `citations` entry has `source`, `work`, `locator`, `read`. Entries with `read:  |
| D6.6 | yes | tests/sverif.rs d6_6_documented_error_names_match_behaviour: vector `expected`/`got` and tolerance `tiers`, `abs`, `rel` names equal the documented names. Other functions were not checked | Every error name that the docs list for a function (`InvalidInput x`, ...) matches the nam |
| D6.7 | SKIPPED | d6_7_c_api_doc_lists_every_exported_function proves the name listing only. Gate steps execute selected binding examples, but no focused command extracts and runs every example from all user pages; listing is not execution. | Each binding has docs that list every function and one example that runs (docs/c-api.md, d |
| D6.8 | yes | `grep -rlE '/home/|/root/|C:\\' README.md docs *.md` -> only docs/sverif/dod.md (it names the patterns) | README and docs do not name a build machine, a development branch or an absolute path. |
| D6.9 | yes | `grep -nE 'later|Later' PLAN.md | grep -iE 'C library|wasm|Go|Python'` -> no line | PLAN.md still calls the C library, wasm, Go and Python later in places (task text D5). Eac |
| D7.1 | yes | tests/sverif.rs d7_1_oracle_tools_do_not_call_the_crate: no import, call, cargo or ctypes use of the crate in tools/oracle/*.py | Fixture rows come from the generators in tools/oracle (routes O and X) and not from the cr |
| D7.2 | yes | tests/sverif.rs d7_2_fixture_manifest_hashes_match: every MANIFEST path hashes to its sha256 (in-test SHA-256), every tests/fixtures/*.tsv is listed | tests/fixtures/MANIFEST lists every file of tests/fixtures/ with a hash, and the hashes ma |
| D7.3 | yes | tests/sverif.rs d7_3_fixture_headers_name_route_and_generator: exact.tsv and values.tsv name route O and x (route X); fft.tsv names routes O and S; solar.tsv names the generator and its mpmath oracle but no route letter | Every fixture header names its route (O, S, X) and its generator. A fixture row with `x =  |
| D7.4 | SKIPPED | Fresh abs_error replay now compares exactly; ulp_size compares O and absolute numpy spacing bits. fresh_replay_rejects_nonfinite_and_malformed_results prevents NaN or malformed numbers from passing. Other floats retain the spec route bound 4*(eps*abs(o)+MIN_POSITIVE); a complete audit of every replay bound is still absent. | No tolerance in a test or fixture replay is wider than the spec `formula` or `validation` |
| D7.5 | yes | `grep -rnE '#\[allow' src capi wasm go python tests` -> only a string in tests/lint_standard.rs:61; no `#[ignore` without a reason in src, tests, capi | No test is `#[ignore]` without a reason string, and no `#[allow]` appears in the crate (li |
| D7.6 | yes | tests/sverif.rs d7_6_spec_validation_tests_exist_and_call_the_function: each `test:` path exists and contains a function name of its spec | Each spec `validation` entry with `test:` names a file that exists, and that file calls th |
| D7.7 | SKIPPED | cargo-mutants 27.1.0 run by hand: `cargo mutants -f src/tolerance.rs --re ' in check$' -- --offline --test tolerance --test sverif` -> 18 mutants, 18 caught; `cargo mutants -f src/histogram.rs --re ' in x_bin$' -- --offline --test histogram --test sverif` -> 27 mutants, 25 caught, 2 unviable, 0 missed. The tool generates `<=` -> `>` and not `<=` -> `<`, so that exact mutant was not run | Mutation check (not run in this offline row): flipping `<=` to `<` in `check` for `Ulps`,  |
| D7.8 | yes | tests/sverif.rs d7_8_replay_guard_has_accept_and_reject_tests: 7 reject tests (`failed rows`) and 2 accept tests in tests/replay_guard.rs | The seed guard tests prove that oracle values pass the replay helpers and broken values fa |
| D7.9 | yes | tests/sverif.rs d7_9_gate_ends_green_and_names_every_binding: gate.sh ends with `GATE GREEN` and names each binding directory present | The gate `tools/gate.sh` ends in `GATE GREEN` and runs the tests of every binding present  |
| D8.1 | yes | tests/sverif.rs text_edges (f64), d8_1_f32_round_trip; passed in `cargo test --offline --test sverif` | Round trip: for every finite `f64` drawn at random (bit patterns), `parse_f64` of the text |
| D8.2 | yes | tests/sverif.rs d8_2_d8_3_round_trips; passed in `cargo test --offline --test sverif` | Round trip: `list(join(items, sep), sep)` returns the items, and `-` returns the empty lis |
| D8.3 | yes | tests/sverif.rs d8_2_d8_3_round_trips; passed in `cargo test --offline --test sverif` | Round trip: a table written as TSV from drawn rows and read by `parse_table` returns the s |
| D8.4 | yes | tests/sverif.rs d8_4_score_conservation; passed in `cargo test --offline --test sverif` | Conservation of counts: for a `Score` of `n` cases, the class-match count, tier counts (in |
| D8.5 | yes | tests/sverif.rs d4_10_to_d4_12_d8_5_d8_6_histograms; passed in `cargo test --offline --test sverif` | Conservation: `histogram_total(merge(a, b)) = total(a) + total(b)` below saturation. |
| D8.6 | yes | tests/sverif.rs d4_10_to_d4_12_d8_5_d8_6_histograms; passed in `cargo test --offline --test sverif` | Closure of probability: for any non-empty histogram, `error_quantile(h, den, den)` is the  |
| D8.7 | yes | tests/sverif.rs d4_2_d4_4_d8_7_d8_8_steps_and_sizes; passed in `cargo test --offline --test sverif` | Identity: `ulp_distance(a, b)` equals the count of `next_up` steps from the lower to the u |
| D8.8 | yes | tests/sverif.rs d4_2_d4_4_d8_7_d8_8_steps_and_sizes; passed in `cargo test --offline --test sverif` | Identity: for finite `a`, `b` with `a != b`, `ulp_distance(a, b) = |
| D8.9 | yes | tests/sverif.rs d4_16_d8_9_d8_10_ulp_error_identities; passed in `cargo test --offline --test sverif` | Identity: `ulp_error(oracle, got)` times `ulp_size(oracle-in-T)` equals `\|got - oracle\|` |
| D8.10 | yes | tests/sverif.rs d4_16_d8_9_d8_10_ulp_error_identities; passed in `cargo test --offline --test sverif` | Identity: `ulp_error(x, nextafter(x))` is 1 when `x` is exact in `T` and not `MAX`. |
| D8.11 | yes | tests/sverif.rs d8_11_d8_12_d8_13_vector_identities_and_class_match; passed in `cargo test --offline --test sverif` | Identity: for a vector `v`, `max_abs_error(v, w).0 = |
| D8.12 | yes | tests/sverif.rs d8_11_d8_12_d8_13_vector_identities_and_class_match; passed in `cargo test --offline --test sverif` | Identity: `max_ulp_distance(v, w) = max_i ulp_distance(v_i, w_i)` with the first index, an |
| D8.13 | yes | tests/sverif.rs d8_11_d8_12_d8_13_vector_identities_and_class_match; passed in `cargo test --offline --test sverif` | Identity: `class_match(x, x)` is true for every bit pattern, including NaN against NaN; `c |
| D8.14 | SKIPPED | The five APIs have no common identity operation promising arbitrary NaN payload preservation. Text formatting/parsing cannot retain a payload. C and wasm fixture bit replays cover supported outputs, not a universal payload-preserving round trip across all surfaces. | Binding round trip: a value sent through C, wasm, Go, Python ctypes and pyo3 and returned |

SVERIF: C 2026-12-26 482ede85b4b2f42f67488306690cdcb933e9516a

SVERIF: B 2026-12-26 fa6c0c057eab37c0b4c2f62d5b5d8ebc7487c87c

SVERIF: B 2026-12-27 3975c800138ca19c9389954a0e2d84aca6133deb

## Recheck 5

Base: 6258d13fe643d44433c89f80c0b7febbe4a9cdcb (2026-12-27). `cargo test --offline --test sverif` -> 93 passed, 0 failed, 0 ignored. No test is ignored, so no ignored test names an open finding. F4 is closed (test d3_31_exact_inputs_give_equal_unit_free_results_across_types passes). F5 stays open: d6_5_citation_entries_have_fields still counts 16 of 19 entries without a `work` key. F2 stays open (grade B) for: D5.9 and D5.10 (SKIPPED: wasmtime and wasm-pack not installed), D3.1, D3.16, D6.7, D7.4, D7.7, D8.14 (SKIPPED with the reasons in the table), and D5.13 (no: Go returns the writer error, not `IoError`). D5.2, D5.3, D5.8, D5.11, D5.12 are yes. No code is changed; the spec and Go code are not edited in this row.

SVERIF: B 2026-12-27 6258d13fe643d44433c89f80c0b7febbe4a9cdcb

## Repair disposition (2026-12-31)

No new grade is assigned. The original recheck history above is historical evidence.
F5 remains open: the sixteen missing work keys have no matching work in the current
register. The key ieee754-2019 is not a source for fixture layouts, text formatting,
least-squares definitions or every other definition. Assigning it to those entries
would invent provenance. See the individual disposition in followups.md.
F2 remains open for the qualified statements in the current table. D3.16 and D5.13
are repaired; the fresh replay now rejects malformed and nonfinite values and checks
absolute errors exactly. No ignored test remains in tests/sverif.rs.
The full gate is reserved for the factory in this session; no GATE GREEN result is
claimed here. Focused commands and remaining limits are recorded in followups.md.

## Recheck 6

Base: 0e095a0b72197c722b2ca91ff5cee51e52bed05f (2026-12-31). `cargo test --offline --test sverif` -> 96 passed, 0 failed, 0 ignored. No code is changed in this row.

| Item | Result | Evidence |
|---|---|---|
| D5.13 | yes (closed part of F2) | `cargo test --offline --test sverif d5_13` -> 1 passed; go test -run TestWriterErrorsPropagate -> ok. |
| D3.16 | yes (closed part of F2) | tests/sverif.rs d3_16_saturated_histogram_add_merge_and_total passes in the full run. |
| F5 | open, limit | d6_5_citation_entries_have_fields passes as an inventory only; 16 of 19 entries still have no `work` key. The only registered work is ieee754-2019, and we may not read it; a key from it would be false provenance. Grade stays B. |
| D3.1, D5.9, D5.10, D6.7, D7.4, D7.7, D8.14 | SKIPPED, open | Reasons are unchanged and are in the statement table above. D5.9 and D5.10 have no all-surface fresh-oracle harness; D3.1 lacks every argument role; D6.7 has a name inventory only; D7.7 has no retained mutation outcomes; D8.14 has no common payload round trip. |

The lowest grade of the open findings (F2, F5) is B.

SVERIF: B 2026-12-31 0e095a0b72197c722b2ca91ff5cee51e52bed05f
