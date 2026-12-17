# X70: Rust target runner for rustfft, oxifft, scirs2-fft, apollo-fft

Result: nothing built in `src/`. Change: this file and the worker note only.

## Functions in the task text

| Function | Status | Reason |
|---|---|---|
| Rust target runner (a generated binary per crate) | left out | See below. |

## Evidence

- `PLAN.md:41-42`: the generated binary that runs a Rust crate as a target is listed as later work, and the four crates "are not in the offline cache".
- `PLAN.md:224`: the runner comes "once the crates are in an offline cache".
- `PROVENANCE.md:14`: the four crates are "not read", "not run (not in the offline cache)".
- `tools/verify/harness.py:58-61` and `docs/reports/v1-fft.md:20`: each is reported as "not run".
- `AGENTS.md` section 1.4: the library depends on `libm` only; no other dependency or dev-dependency without owner approval. A binary that links these crates needs those dependencies.
- `AGENTS.md` section 3.1: a row may not change `tools/`, `docs/reports/` or `Cargo.toml`. The runner belongs to the Python harness in `tools/verify/` and its generated binaries, not to `src/`.
- The task asks for the Rust crate `src/` only. A runner is not a numeric function of the crate, so there are no signatures, units or reference values to add.

## What is needed first

1. The owner puts the four crates in an offline cache and adds them to `PROVENANCE.md`.
2. The owner approves the dependency, and a row for `tools/verify/` writes the generator and the adapter.
