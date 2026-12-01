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
