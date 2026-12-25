# Methods of src/report.rs

## write_markdown

What it writes: a Markdown report of a `Score`: a title line, a table of measures, a table of the
input bins and a line for the counts outside the input range. The text is a definition of this
crate; nothing is calculated except the tier number `t + 1`.

Steps the code does:

1. `## <title>`, then the header `| measure | value |`.
2. Rows: `cases`; for each tier `t` a row `tier t+1: abs <abs> + rel <rel>` or `tier t+1: <n> ULP`
   with `passed(t)`; then `failed`, `class mismatch`, `no verdict`.
3. Row `largest ULP distance`: `<d> (case <i>)` or `-` when none. Row `largest absolute error`:
   the value and `(case <i>)`, or `-`.
4. The input-bin table: columns `e0` to `e{Y-1}`, one row for each of the `X` bins with the cell
   counts.
5. The last line: `outside the input range: under U, over O, NaN N`.

Floats are written by `write_repr_f64`. The only error is the one of the writer `W`. The format is
checked by the tests of this crate, and no outside source was read.
