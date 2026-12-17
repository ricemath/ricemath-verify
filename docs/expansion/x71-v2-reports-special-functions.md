# X71: V2 reports, special functions and Bessel

Result: nothing built in `src/`. Change: this file and the worker note only.

## Audit (first section)

Search of `src/` (by name: gamma, erf, erfc, beta, bessel, steam, solar) found no hit. `tools/oracle` has no such model either. `src/lib.rs` declares these modules only: `error`, `float`, `metric`, `ulp`, `field`, `fractional`, `histogram`, `report`, `score`, `table`, `tolerance`, `vector`.

| Group | Status | Evidence |
|---|---|---|
| Special functions (gamma, log-gamma, erf, erfc, beta) | left out | `PLAN.md:43`, `PLAN.md:223`: listed as later work (reports V2). Not built, see below. |
| Bessel (J, Y, I, K) | left out | Same lines. |
| Steam tables | left out | Same lines. Also a data table; no licence note exists in `PROVENANCE.md`. |
| Solar position | left out | Same lines. |

None of the four groups exists. The recorded decision in `PLAN.md` (scope cuts, line 43, and "Later, not in 0.1", line 223) defers all four.

## Why nothing is built

- `AGENTS.md` section 2.1 and 2.2: fixtures come only from `tools/oracle/gen_fixtures.py` and `formulas.py`; a row may not change `tools/` or `tests/fixtures/`, and no value is typed by hand. The task needs mpmath reference values, so a generator change in `tools/oracle` is first needed. A row cannot make it.
- `AGENTS.md` section 3.1: a row edits no `src/lib.rs`. A new public module needs `pub mod` there, so it would not be reachable.
- `AGENTS.md` section 1.2 and 1.3: the crate is a testing and accuracy tool; the first read of any source must be listed in `PROVENANCE.md` first. No paper or standard for these methods is listed, and this run is offline.
- `PLAN.md:223`: V2 is a later release, not 0.1.

## What is needed first

1. The owner approves V2 scope and adds the published sources to `PROVENANCE.md`.
2. A row for `tools/oracle` adds the mpmath models and regenerates `tests/fixtures/` and `MANIFEST`.
3. A row edits `src/lib.rs` (and `Cargo.toml` if needed) to declare the new modules; then function rows build them.
