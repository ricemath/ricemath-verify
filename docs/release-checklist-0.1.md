# Release checklist 0.1 (for the owner)

Release 0.1.0 is prepared and not published. This row changed no publish setting: `publish = false` is
still in `Cargo.toml`, no tag exists, nothing was pushed to crates.io.

## Owner steps for the first publish

1. Confirm the crate name `ricemath-verify` and the scope of release 0.1 (`PLAN.md`, "Scope of release 0.1").
2. Decide whether report V1 (`docs/reports/`) stays unpublished in the package (D8, R4-9). The package has
   no `include` or `exclude` list, so it holds every file tracked in git (see below). Add an `exclude` list
   to `Cargo.toml` if the answer is yes.
3. Remove `publish = false` from `Cargo.toml`.
4. Run `tools/gate.sh`; its last line must be `GATE GREEN`.
5. Run `cargo package --offline --locked --list` and read the file list.
6. Run `cargo publish --dry-run`.
7. Run `cargo publish`.
8. Tag `v0.1.0`.

## Package file list

Not measured by `cargo package`: the call `cargo package --offline --locked --list --allow-dirty` needed an
approval in the session that made this row and was not run. The list below is the tracked files of the
head (`git ls-files`), which is what the package holds when `Cargo.toml` has no `include` or `exclude`
key. The owner must run step 5 and compare. The list is not the output of cargo.

- Root: `.cargo/config.toml`, `.gitignore`, `AGENTS.md`, `CHANGELOG.md`, `CITATION.cff`, `CLAUDE.md`,
  `Cargo.lock`, `Cargo.toml`, `LICENSE-APACHE`, `LICENSE-MIT`, `NOTICE`, `PLAN.md`, `PROVENANCE.md`,
  `README.md`, `deny.toml`, `rust-toolchain.toml`
- `docs/`: `validation-report.json`, `release-checklist-0.1.md`, `docs/reports/` (3 files)
- `examples/validation_report.rs`
- `spec/`: 12 yaml files (`field`, `fractional`, `histogram`, `metric`, `metric_rel`, `report`, `score`,
  `table`, `tolerance`, `ulp`, `vector`, `vector_max`)
- `src/`: `error.rs`, `field.rs`, `float.rs`, `fractional.rs`, `histogram.rs`, `lib.rs`, `metric.rs`,
  `report.rs`, `score.rs`, `table.rs`, `tolerance.rs`, `ulp.rs`, `vector.rs`
- `tests/`: 12 test files, `tests/common/mod.rs`, `tests/fixtures/` (4 files)
- `tools/`: the oracle, lint and verify tools

Per the tracked files, `tests/fixtures/`, `tools/` and `docs/reports/` ARE in the package unless an
`exclude` list is added. Sizes on disk: `tests/fixtures/` 581 KiB (`exact.tsv` 528.8K, `fft.tsv` 612.3K,
`values.tsv` 122.7K, `MANIFEST` 621 bytes, as listed by `ls -l`; the `du` figure is a block count);
`docs/reports/` 44 KiB (`v1-fft.md` 5.8K, `v1-fft.tsv` 58.6K, `MANIFEST`); `tools/` 152 KiB. The owner
decides if the package holds them.

## Open points of `PLAN.md` ("Not measured or not done in the seed") still open

- The IEEE 754 citations are `read: none` with locator `missing`: no book or standard text was read.
- The MSRV (1.85) is declared; there is no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. Speed is not measured.
- The package list above is not the output of `cargo package` (see above).

Closed since the seed: the stub functions exist and every fixture replays in the Rust tests.

## crates.io package

`Cargo.toml` now has an `include` list, so the "Package file list" section above is out of date: the
package holds the paths of that list only. The gate step `crates.io package: file list and size` checks the
list of `cargo package --list --allow-dirty --offline` and the size of a gzip tar archive of it (limit
5000000 bytes). Its output line on this head:

    crates.io package: 55 files, archive 387397 bytes

Extra paths in the `include` list (tuple `EXTRA` of the gate step): none. Every test data file that a packed
test reads is under `tests/`.

Left out of the package (owner answer 2026-12-07: the package holds the crate and the tests of its
functions, not the tests of the repository), each by a `"!/tests/<file>.rs"` entry at the end of `include`:

- `tests/doc_examples.rs`: checks the guide pages, `README.md` links and the `docs/` and `spec/` pages
  that they link to.
- `tests/lint_standard.rs`: runs `tools/lint/check_lints.py`, which checks `tools/lint/`,
  `.cargo/config.toml` and the lint tables of the repository `Cargo.toml`.
- `tests/matlab_generator.rs`: runs `tools/matlab/gen_mex.py`, which checks
  `capi/include/ricemath_verify.h` and `matlab/generated/`.

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io: crate `ricemath-verify`, Settings, Trusted Publishing: add repository
   `ricemath/ricemath-verify-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings: add the environment `crates-io` with required reviewers.
3. Later versions: set the version in `Cargo.toml`, then push the tag `v<version>`. The workflow
   `.github/workflows/release.yml` has never run. It publishes nothing when the version is on crates.io.

Proof run once (not a gate step). `cargo package --allow-dirty --offline`, last line:

    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.25s

Then `cargo test --offline --manifest-path target/package/ricemath-verify-0.1.0/Cargo.toml` on the packed
folder. It passed (exit 0; 21 test targets, 0 failed), last line:

    all doctests ran in 0.73s; merged doctests compilation took 0.69s

Deviation: this run used the packed folder in the cargo target folder, not a copy in a temporary folder
outside the repository, because the session that made the run could not write outside the work tree.
Cargo reads `.cargo/config.toml` of the parent folders there. The owner can repeat the run on a copy
outside the repository before the first publish by hand.
