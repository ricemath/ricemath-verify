# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, scope cuts, design points G1 to G13, fixture layout,
rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md`. To add a source: check its licence, then add a row to
   `PROVENANCE.md` first.
2. Do not read, download, run or copy the code of another testing, accuracy or FFT library. numpy and scipy
   are called by the generator and the harness only; their source is not read. No GPL library is read or
   run (D9).
3. Write the Rust code new from the rules in the spec and the stub doc.
4. Dependencies of the library: `libm` and the shared number crate (alias `num_core`), the checked copy in
   `vendor/generated/num-core/`. No other dependency or dev-dependency. Tests may call `libm`.
5. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source
   works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and
   others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace
   each formula and number to a source that was read; a number from memory is not a source. A free paper
   gives us the formula, not the right to copy its text, tables or figures.
6. Code and comments name no build box, no person other than the copyright holder and the authors of cited
   sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the models in
   `tools/oracle/formulas.py` and `tools/oracle/fft.py`. Never type a fixture value.
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, or a row
   cannot be met with a method that follows the stub doc, report it in the commit message as `PLAN.md`
   ("Fixture rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Routes O and S (Python integers, `Fraction`,
   mpmath) and route X (numpy, the Python standard library) share no code with the crate. Route P is in
   the test files.
5. The fixture header names the generator, the Python, mpmath, numpy and scipy versions, the date and the
   rules. The argument layout of each function is in `PLAN.md`, section "Fixture layout"; the decoders and
   the replay helpers are in `tests/common/mod.rs`.
6. The generator needs mpmath and numpy (the oracle environment). The gate does not run it.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), makes its own test file
   (`tests/<module>.rs`) and edits its own spec file(s) (`spec/<module>*.yaml`). It edits no other file:
   not `src/lib.rs`, `src/float.rs`, `src/error.rs`, the seed modules `src/ulp.rs` and `src/metric.rs`,
   `tests/common/`, `tests/fixtures/`, `tools/`, `docs/reports/`, `README.md`, `CHANGELOG.md`, `PLAN.md` or
   `Cargo.toml`. It may call the crate-internal helpers `crate::error::invalid`,
   `crate::error::finite_input` and `crate::error::finite_value`, and the public items of other modules.
2. The stub module doc gives the signatures, the input rules and the method. Keep them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `#[allow]` of a lint, no `todo!()`, no `unimplemented!()`. No allocation in `src/`; the one exception is
   `table::read_file` (feature `std`), which reads a file into a `String`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary and the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `#![forbid(unsafe_code)]`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in the
   repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the row
   that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Unit tests inside `src/` also run in the no_std mode: they use the `Float` trait or `libm`, not the float
   methods of `std`. Test files in `tests/` may use `std`.
9. This repository has no Python tests. Prove each criterion of a row with Rust tests.

## 4. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, DOI or locator that you did not read. A missing
   locator is written `missing`.
3. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section
   in `docs/methods/`. A function that has only a paid standard as its source stays in
   `docs/missing-citations.txt` with the reason "only a paid standard; closed by the owner's decision of
   2026-12-25". Write "the formula is published in ..."; never write that a paper makes a work public
   domain.
4. `python3 -I tools/bibliography.py --check` is in the gate. Generated files (`works.bib`,
   `docs/pages/bibliography.md`, the `# References` part of rustdoc, the Sources lines) come from
   `--write`; do not edit them by hand. The form is in `docs/bibliography/README.md`.

## 5. Report rule

1. Reports (`docs/reports/`) are made by `tools/verify/harness.py run` in the oracle environment and are
   checked by `harness.py check` in the gate. Never edit a report by hand; rows do not change them.
2. A report states facts only: the input, the oracle, the result, the measured error and the tier. It does
   not say how a library was written, and it does not say that a library is "verified" or correct (C12).
3. Reports are not published (D8). A negative finding about a library waits for the notice rule R4-9.
4. Name a library that was not run as "not run" with the reason.

## 6. Lint standard v1

1. This crate follows lint standard v1 (`tools/lint/`): the lint tables of `Cargo.toml`,
   `.cargo/config.toml`, `tools/lint/clippy.toml`, `tools/lint/ruff.toml` and the checker
   `tools/lint/check_lints.py`. New code passes it. No row weakens `tools/lint/` or the lint tables.
2. An exception is an item-level `#[expect(<lint>, reason = "...")]`, never `#[allow]`. Each exception is
   counted in `tools/lint/baseline.txt` (today: `src/float.rs 1`, the f64 to f32 narrowing). A row that
   adds an exception changes its count in the same commit; the aim is an empty baseline.
3. Python files have no `# noqa`. Python exceptions are pairs in `tools/lint/ruff-baseline.toml` (today:
   `tools/lint/check_lints.py` S603, the call of ruff; `tools/oracle/gen_fixtures.py` C901, PLR0911 to
   PLR0917 and S311: the grid builders branch over many cases and use a seeded `random.Random`;
   `tools/verify/harness.py` C901, the check command).

## 7. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. All float math that is not plain IEEE
   arithmetic goes through `libm` (through the `Float` trait).
3. Every public function has a spec in `spec/` with the routes O, X and P, all three tested through
   `tests/common/` and the test file of the spec.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and checks all required tools, targets and modules before running checks. A missing prerequisite
   prints `MISSING TOOL: name` and exits 1.
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
8. The Perl dist `perl/` (Math::RiceMath::Verify) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

9. The MATLAB/Octave functions (`ricemath.verify`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `VERIFY`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

12. The Java package `java/` uses Java 22 FFM over `capi/`, with no JNI or third-party package.
Java rows edit `java/`, their gate steps, and the named user pages and page checker.
Tests are plain Java main programs; compile with `--release 22 -Xlint:all -Werror`,
run with `--enable-native-access=ALL-UNNAMED`, and keep full javadoc doclint clean.
The JDK tools are required, not skipped. Keep each test under one minute.

13. The Ada crate `ada/` (`ricemath_verify`, Ada 2022) has no Alire dependency in the library; AUnit is only in `ada/tests/`. An error is a value, not an exception. Ada rows edit only `ada/`, their gate steps and the named user pages; the gate builds with `-gnatwe`, runs `gnatformat --check`, `gnatcheck`, `gnatprove` and the AUnit tests, and a missing Ada tool is an error.

## 8. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, scope cuts, design points, fixture layout, routes, rows, later work |
| `src/float.rs`, `src/error.rs` | The shared API: the float trait, the error type and the input checks (seed; rows do not edit) |
| `src/ulp.rs`, `src/metric.rs` | The seed modules; the models for a function, its docs and its tests |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures, input rules and method |
| `tests/common/` | Fixture reader, decoders and replay helpers (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values (`exact.tsv`, `values.tsv`, `fft.tsv`) and their MANIFEST |
| `tools/oracle/` | The exact models, the FFT oracle and the fixture generator |
| `tools/verify/` | The report harness (V0) |
| `docs/reports/` | Reports with their results files and MANIFEST (V1: `v1-fft.md`) |
| `tools/lint/` | Lint standard v1 |
| `spec/` | One spec per module |
| `kotlin/`, `php/`, `swift/`, `vb/` | Each folder has its package, its tests, its page and its own `gate.sh`; a task of one language changes only its folder and its generator in `tools/` |

## C library error details
The last argument is caller-owned error detail; null is allowed.
The fixed kind, kind-name and version functions have no detail argument.
`Fault` describes a failure; `finish` writes the whole detail once and returns its code.
Check null pointers in parameter order, then call the core, write outputs, and finish.
On success, clear every detail field; on failure, fill only fields present in the core error.
Text fields are UTF-8, terminated by zero, and cut at character boundaries.
No error state is stored.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
A Rust test that reads a joined file gets its text at run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR); it uses no `include_str!` and no read_to_string of a joined file, because `cargo test --offline` must pass in a fresh clone where `tools/parts.py --write` never ran.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not have
the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of
finished functions.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal. A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
