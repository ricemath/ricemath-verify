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

## Update 2026-12-22 (VERIFY-FFT-TARGET-RUNNERS)

- The owner approved the four crates for test runs only. The archives are in `docs/sources/crates/` and in `PROVENANCE.md`.
- A runner package for rustfft is in `tools/verify/targets/rustfft/` (outside the workspace). The harness adapter is `runner_target` in `tools/verify/harness.py`. `tools/check_fft_targets.py` is a gate check that no published manifest names the crates.
- Not done: no target is built, because the dependency archives (for rustfft: num-complex, num-integer, num-traits, primal-check, strength_reduce, transpose and their dependencies) are not in `docs/sources/crates/`. Runners for oxifft, scirs2-fft and apollo-fft are not written. The licence file inside each archive is not yet checked.

## What is needed first

1. The owner puts the four crates in an offline cache and adds them to `PROVENANCE.md`.
2. The owner approves the dependency, and a row for `tools/verify/` writes the generator and the adapter.
