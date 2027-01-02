# Blood port performance

This page is for developers of the library. It records benchmark instructions, coverage and measured values.

## Benchmark instructions

The package `blood/bench/` holds one function `bench_NAME(mut b: std.perf.Bencher) -> u64` for each measured public function. The inputs are fixed in the source (taken from the cases of `examples/blood_table.rs`). The result stays alive through the return value. The Blood step of the gate compiles the package with `blood check`; it runs no benchmark and compares no time, because time differs between computers.

To measure, use a work copy of `blood/` (the tool writes `.blood/bench/`, which git ignores):

```
cd WORKCOPY/blood
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood bench --save before
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood bench --compare before
```

`blood profile` needs a program entry without parameters. For the profile, add a small entry file and `entry` to `bench/package.blood` in the work copy only, then run `blood profile bench.ENTRY --alloc`.

## Environment of the before measurements

- Compiler: `blood 0.0.25 (store vintage #e480e909)`, built with `-O3` by `blood bench`.
- Operating system: Linux (Ubuntu 26.04.1 LTS), kernel 7.0.0.
- Processor architecture: x86_64 (Intel Xeon E5-2699 v4, 2.20 GHz).
- All runs: one computer, `ulimit -v 8388608`, `nice -n 10`, 3 runs of the unchanged library.
- Line samples were not available: the kernel setting `perf_event_paranoid` is 4. `blood profile --lines` was not used; `blood bench` and `blood profile --alloc` were used.

## Coverage

- Benchmarks: 40 (table below). The library has 111 public functions; the functions that compute a result and have a simple fixed input are covered, chosen by their use in `examples/blood_table.rs`, `blood/example/main.blood` and `blood/README.md`.
- Original replay coverage: 124 function names in `examples/blood_table.rs` replay against Rust; `node tools/blood_gate.mjs --names` reports 76 public functions of `src/` accounted for.
- Original test count: 82 Blood tests in `blood/verify/*_tests.blood`.
- Existing `Not ported` entries: `read_file` (`blood/verify/table.blood`), `x_bin_ratio` (`blood/verify/histogram.blood`), `growth_fit_ratio` (`blood/verify/score.blood`).
- Not benchmarked (needs a value built from a writer, a mutable output buffer, a handle or a state; most are accessors or printers): `abs_error_batch`, `rel_error_batch`, `ulp_error_batch`, `signed_ulp_error_batch`, `ulp_size_batch`, `parse_f64_f32`, `parse_expect`, `list`, `write_repr_f64`, `write_repr_f32`, `x_bin`, `x_bin_f32`, `Histogram.new`, `Histogram.add`, `Histogram.axis`, `Histogram.cell`, `Histogram.under`, `Histogram.over`, `Histogram.nan`, `merge_histograms`, `histogram_total`, `error_quantile`, `Class.name`, `class`, `class_f32`, `class_match_f32`, `write_markdown`, `write_markdown_f32`, `growth_fit_f32`, `Score.*`, `ScoreF32.*`, `write_summary`, `write_summary_f32`, `Table.*` accessors, `Records.next`, `Record.*`, `abs_rel`, `abs_rel_f32`, `ulps`, `ulps_f32`, `first_passing_f32`, `min_rel_f32`, `List.next`.

## Before measurements (median ns per iteration)

Three runs. When the runs differ by more than 10 %, the range is written. Values near 2 to 6 ns are at the resolution of the timer and the loop; treat them as the range, not as exact cost.

| Function | Median (ns) | Runs |
|---|---|---|
| bench_abs_error | 3.12 to 5.33 | range |
| bench_abs_error_f32 | 2.41 to 3.01 | range |
| bench_check | 2.50 to 3.43 | range |
| bench_check_f32 | 3.10 to 3.95 | range |
| bench_class_match | 3.00 | stable |
| bench_error_bin | 2.55 to 5.51 | range |
| bench_first_passing | 3.18 to 14.95 | range |
| bench_growth_fit | 2.47 to 242.80 | range |
| bench_l1_norm | 2.47 to 15.03 | range |
| bench_l1_norm_f32 | 3.01 to 47.82 | range |
| bench_l2_norm | 2.46 to 3.42 | range |
| bench_l2_norm_f32 | 3.26 to 4.14 | range |
| bench_max_abs_error | 2.30 to 3.79 | range |
| bench_max_abs_error_f32 | 3.09 to 20.72 | range |
| bench_max_ulp_distance | 3.22 to 42.96 | range |
| bench_max_ulp_distance_f32 | 2.40 to 57.26 | range |
| bench_max_ulp_error | 2.58 to 51.82 | range |
| bench_max_ulp_error_f32 | 3.41 | stable |
| bench_min_abs | 2.96 to 3.97 | range |
| bench_min_abs_f32 | 2.54 to 3.09 | range |
| bench_min_rel | 159.99 to 295.50 | range |
| bench_parse_f32 | 20.69 to 25.22 | range |
| bench_parse_f64 | 16.05 | stable |
| bench_parse_table | 434.50 to 688.30 | range |
| bench_rel_error | 2.52 to 5.98 | range |
| bench_rel_error_f32 | 2.94 to 5.96 | range |
| bench_rel_l1_error | 42.72 to 98.56 | range |
| bench_rel_l1_error_f32 | 32.34 to 48.13 | range |
| bench_rel_l2_error | 59.72 to 98.14 | range |
| bench_rel_l2_error_f32 | 54.44 to 64.13 | range |
| bench_rel_max_error | 33.55 to 58.36 | range |
| bench_rel_max_error_f32 | 46.95 to 56.83 | range |
| bench_signed_ulp_error | 3.19 to 23.43 | range |
| bench_signed_ulp_error_f32 | 2.55 to 10.65 | range |
| bench_ulp_distance | 2.49 to 5.43 | range |
| bench_ulp_distance_f32 | 3.30 to 5.05 | range |
| bench_ulp_error | 3.32 to 10.07 | range |
| bench_ulp_error_f32 | 2.42 to 6.84 | range |
| bench_ulp_size | 2.47 to 6.12 | range |
| bench_ulp_size_f32 | 3.33 to 5.28 | range |

## Measured hotspots

- `parse_table`: 430 to 690 ns for a 5 line text. `blood profile bench.ENTRY --alloc` (200000 calls): 1.20 M allocations, 155.6 MiB, 6 allocations per call. 97.7 MiB come from `std.split_single_byte` (`std.text.split`), 58.0 MiB from `table_lines` (`blood/verify/table.blood:19`).
- `growth_fit` (about 240 to 300 ns) and `min_rel` (about 160 to 300 ns) are the next slowest; the vector functions cost 30 to 100 ns for 4 values.

No library code was changed for these measurements.

## Tried changes

Same computer as above, `ulimit -v 8388608`, `nice -n 10`. Line samples were not available (`perf_event_paranoid` is 4).

| Change | Target | Before (ns) | After (ns) | Result |
|---|---|---|---|---|
| `parse_table`: count tab bytes with a private helper in place of `std.text.split(line, "\t").len()` in the record loop | `bench_parse_table` | 259.9, 258.7 | 260.6, 259.6 (one noisy run 307.7) | No gain; the split is not the cost on this input. Reverted. `blood test`: 82 of 82 passed. |

Not changed: all other modules. The remaining cost of `parse_table` sits in `table_lines` and `std.text.split` (see Measured hotspots); a change there needs a different text API, and no change was made that is above tool noise. The public API, the replay table and the test count are unchanged (82 tests, 124 replay names, 3 existing `Not ported` entries). No signature changed, so no changelog part was added.

Unchanged modules: every file under `blood/verify/`.

## Before and after comparison

Same computer and compiler as above (`blood 0.0.25 (store vintage #e480e909)`, Linux x86_64, no host name). Before: one `blood bench --save before` run of the unchanged library in a later session (the three-run ranges of the table above were from an earlier session and are wider). After: three runs (`--compare before` two times, then `--save after`) of the same library, because no library code changed. Values are median ns per iteration. When the three after runs differ by more than 10 %, the range is written. Values near 2 ns are at the resolution of the timer and the loop.

| Function | Before, run 1 (ns) | After, 3 runs (ns) |
|---|---|---|
| bench_abs_error | 2.10 | 1.81 to 2.23 |
| bench_abs_error_f32 | 2.23 | 2.15 |
| bench_check | 2.21 | 2.14 |
| bench_check_f32 | 2.10 | 2.07 |
| bench_class_match | 2.23 | 2.18 |
| bench_error_bin | 2.19 | 2.08 |
| bench_first_passing | 6.97 | 6.91 |
| bench_growth_fit | 129.53 | 130.80 to 162.10 |
| bench_l1_norm | 8.34 | 8.34 |
| bench_l1_norm_f32 | 8.78 | 8.84 |
| bench_l2_norm | 2.11 | 1.54 to 2.20 |
| bench_l2_norm_f32 | 2.20 | 2.19 |
| bench_max_abs_error | 2.22 | 2.00 |
| bench_max_abs_error_f32 | 8.43 | 8.40 |
| bench_max_ulp_distance | 19.51 | 18.72 to 21.83 |
| bench_max_ulp_distance_f32 | 19.40 | 19.13 |
| bench_max_ulp_error | 2.12 | 2.12 |
| bench_max_ulp_error_f32 | 2.23 | 2.17 |
| bench_min_abs | 2.15 | 2.07 |
| bench_min_abs_f32 | 2.14 | 2.19 |
| bench_min_rel | 176.19 | 176.30 |
| bench_parse_f32 | 15.65 | 15.32 to 31.18 |
| bench_parse_f64 | 13.02 | 12.54 |
| bench_parse_table | 258.05 | 255.10 |
| bench_rel_error | 2.21 | 2.19 |
| bench_rel_error_f32 | 2.17 | 2.23 |
| bench_rel_l1_error | 27.05 | 26.78 |
| bench_rel_l1_error_f32 | 30.78 | 30.23 |
| bench_rel_l2_error | 36.90 | 36.85 |
| bench_rel_l2_error_f32 | 33.87 | 33.81 to 68.60 |
| bench_rel_max_error | 20.11 | 20.08 to 35.25 |
| bench_rel_max_error_f32 | 26.34 | 26.27 to 44.40 |
| bench_signed_ulp_error | 2.27 | 2.24 |
| bench_signed_ulp_error_f32 | 4.40 | 4.42 |
| bench_ulp_distance | 2.39 | 2.38 to 2.64 |
| bench_ulp_distance_f32 | 2.10 | 2.09 |
| bench_ulp_error | 2.13 | 2.07 |
| bench_ulp_error_f32 | 4.39 | 4.47 to 5.81 |
| bench_ulp_size | 2.17 | 2.10 |
| bench_ulp_size_f32 | 2.21 | 2.05 |

Result: no benchmark is faster after the work. No function has a change that makes it faster, and the differences in the table are between runs of the same code and stay inside tool noise. No change was made for a gain below that noise. No function is slower after a change for clearer code, because no library code changed.

Changes with a gain: none.
Changes tried without a gain: the `parse_table` tab-count helper (see Tried changes). Reverted.
Signatures changed: none.
Omitted above the 40-benchmark cap: the functions in the Not benchmarked list above. Modules unchanged at the limit: every file under `blood/verify/`.
