# Report harness (milestone V0)

`harness.py` runs targets on oracle cases, scores each result and writes a report. It uses the Python
standard library; a target adapter imports its package (numpy, scipy) only when it runs.

## Adapter interface

A target is a `Target` record: `name`, `package`, `version`, `licence`, `note`, `transforms` (the names it
supports) and `run(transform, values, precision)`. `run` returns `(outputs, dtype)` (a flat list of floats,
a complex value as two entries) or raises. To add a target, write one function that returns a `Target` and
add it to the list `targets` of `command_run`. A target with a GPL licence is not added (D9). A target that cannot run is
named in `NOT_RUN` with the reason.

## Runner and scoring

- Cases: `tests/fixtures/fft.tsv` (inputs and the float64 nearest to the oracle).
- Measure: `||y - o|| / (eps log2(max(n, 2)) ||o|| + tau sqrt(m))`, exact in `Fraction` (tau: the smallest
  positive subnormal value of the precision). Tiers: T1 <= 1, T2 <= 4, T3 <= 32, F above, or a result that
  is not finite or has the wrong length.
- Edge rows with no oracle (E01 empty, E06 NaN and infinity) record the behaviour only, with no verdict.
- f32 runs use the f32 inputs of the random rows.

## Report template

`render` writes the markdown report: the status head (not published, D8, R4-9, D9), the targets with
versions and licences, the shared lineage of targets, the targets not run, the oracle and the measure, the
result table per target, transform and precision, the edge rows, the hard cases and the list of what is
not in the report. The results file (`<name>.tsv`) holds one line per result; `MANIFEST` holds the sha256
of the report, the results file, the case file and the harness.

## Commands

    python3 -I tools/verify/harness.py self-test   # gate: a naive stdlib target passes, a broken one fails
    python3 -I tools/verify/harness.py check       # gate: MANIFEST matches, the report re-renders
    nice -n 10 <oracle python> -I tools/verify/harness.py run --date YYYY-MM-DD --name v1-fft
