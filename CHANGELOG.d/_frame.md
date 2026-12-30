# Release notes

This file lists what is new for a user of `ricemath-verify`, release by release. The newest release is first.

## Unreleased

<!-- parts -->
- A review (`SKYBUILD_REVIEW_BASE` set) runs only the gate steps of the languages that changed; the merge gate runs every step as before. Tools only; no library change.

- The GitHub check runs with corrected tool versions: its CI image digest is updated to the new shared image.

- Two tests of `tests/sverif.rs` (`d3_19_read_file` and `d3_29_public_error_variants`) no longer share a temporary file: a helper takes a name part for each test, and no assertion was removed. Verified: 200 runs of the two tests with `--test-threads=8` gave 200 passed, 0 failed. No other test of `tests/` shares a temporary file name with another test. Tests only; no library change.

- Kotlin, PHP, Swift and Visual Basic have their own pages; each says that its package is in preparation and names the page to use now.

- The C library's shared file names itself (`libricemath_verify_capi.so` on Linux, `@rpath/libricemath_verify_capi.dylib` on macOS), so a program that links with it starts on another machine, not only on the build machine.

- The same-bits claim is stated with its limit: numbers, zeros and infinities have the same bits on every platform, and whether a result is NaN is the same. The sign and payload bits of a NaN can differ between platforms. Documentation only; no function or result changed.

- NOTICE now carries the licence text of each crate that a compiled package contains; the gate checks it
  with `tools/third_party_notices.py --check`. libm is listed as MIT only. The wheel carries NOTICE.

- The package that a user downloads is tested as it is: the gate and the release platforms unpack the `.crate` file and run `cargo test` in it; tests that read repository files or start other programs are no longer in the package.
- The GitHub gate (`ci.yml`) runs on pushes to `main`, `dev-*` and `release/**`, on tags and on pull requests, not on every `task/...` branch push; a newer push to the same branch cancels the older run, except for tags and `release/` branches.
- The test of the guide examples in `tests/doc_examples.rs` compiles them only where `rustc` builds for the system that runs the test. On other systems it prints one line with both names and skips.
- Ada: `Merge_Histograms`, `Histogram_Total` and `Error_Quantile` are in the package `Ricemath_Verify.Histograms`. They are tested against `tests/data/histogram_merge.tsv`. Go, JavaScript and Excel have these functions already.
- The C library has `rm_verify_merge_histograms`, `rm_verify_histogram_total` and `rm_verify_error_quantile` (and `_f32` twins) for histograms of 4 input bins and 8 error bins. C#, Java, Python (ctypes and pyo3), Perl, MATLAB, R (binary64), Fortran, COBOL and Excel (XLL, binary64) bind them too, each tested against `tests/data/histogram_merge.tsv`.
- Python: a source package (for systems with Rust and no wheel) and wheels for free-threaded Python 3.14t are built by the wheels workflow. Neither is on PyPI yet.
- A start of the Ada crate `ricemath_verify` is in `ada/` (Ada 2022, generic over the float type, instances for `Float` and `Long_Float`). It has the error values, `abs_error`, `rel_error`, `class`, `class_match`, `ulp_distance`, `ulp_size` and `ulp_error`. It is in no package registry.
- The C library releases have an archive for Windows on ARM64 and archives for x86-64-v3 and x86-64-v4 (Linux and Windows). The normal archives stay baseline.
- A new page, `docs/pages/functions.md`, explains the library and each function in plain words: the question that the function answers, its inputs with limits, its result and when it fails.
- A new page, `docs/pages/under-construction.md`, lists the languages that have no package yet.
- The C library, Go, Perl, MATLAB and Octave, and Excel are in this repository. They are in no package registry. Build them from a checkout.

- The accuracy report names four Rust Fourier transform crates (rustfft, oxifft, scirs2-fft, apollo-fft) as "not run", with the reason and the version of each. They are for test runs only: no package of this project depends on them, and the gate checks that.

## 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- A new page, `docs/pages/under-construction.md`, lists the languages that have no package yet.
- Rust: crate `ricemath-verify` 0.1.2. Python: package `pyrmathverify` 0.1.2.
- No change to the functions or their results.

## 0.1.1 (Rust 2026-12-08, Python 2026-12-10, JavaScript 2026-12-11)

- Rust: crate `ricemath-verify` on crates.io. It has the same functions as 0.1.0.
- Python: package `pyrmathverify` on PyPI, first release. It calls the C library through `ctypes` and has the same functions as the Rust crate.
- JavaScript and TypeScript: package `@ricemath/verify` on npm, first release. It runs the library as a WebAssembly module and has type declarations.
- The version number is 0.1.1 in all packages.

## 0.1.0 (2026-12-08)

- First release of the Rust crate `ricemath-verify` on crates.io.
- Tolerance checks: `Tolerance`, `check` and `first_passing` accept a result by absolute error, relative error or ULP distance (the distance in floats between two numbers).
- Error measures for one number: `abs_error`, `rel_error`, `class`, `class_match`, `ulp_distance`, `ulp_size` and `ulp_error`.
- Error measures for lists of numbers: `l2_norm`, `rel_l2_error`, `rel_max_error` and `max_abs_error`.
- Histograms: `Axis`, `XBin`, `x_bin`, `error_bin` and `Histogram` count test cases by input value and error size.
- Scores and reports: `Score`, `write_summary` and `write_markdown` collect the results of many cases and write them as text or as a Markdown table.
- Test data: `Table`, `Records`, `Record`, `parse_table` and `read_file` read tab-separated tables. `parse_f64`, `parse_f32`, `parse_expect`, `list` and `write_repr_f64` read and write the fields.
- The library works without the standard library (`no_std`), uses no allocation, and has `libm` as its only dependency.
- A validation report, `docs/validation-report.json`, gives the number of test rows and the largest error for each function.
