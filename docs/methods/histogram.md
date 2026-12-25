# Methods of src/histogram.rs

An axis is `Linear { lo, hi }` or `Log10 { lo, hi }`. Rules of `ends`: `lo` and `hi` finite; for
`Log10`, `lo > 0`; `hi > lo`; for `Linear`, `hi - lo` finite. A failure is `InvalidInput`.

## x_bin

What it calculates: the bin of an input `x` on an axis with `bins` bins.

Equation: `t = (x - lo) / (hi - lo)` for `Linear`; `t = (log10 x - log10 lo) / (log10 hi - log10 lo)`
for `Log10`. The bin is `i = min(max(floor(t * bins), 0), bins - 1)`.

Steps the code does:

1. The axis rules, then `bins` must be from 1 to 65536 (`InvalidInput`, name `bins`).
2. NaN gives `Nan`; `x < lo` gives `Under`; `x > hi` gives `Over`.
3. `x >= hi` (so `x == hi`) sets `t = 1`, so the upper end is in the last bin and `0/0` cannot occur.
4. `max` before `min` also takes a NaN `t` to bin 0.
5. The index is converted by `whole`, an exact float-to-integer step.

## error_bin

What it calculates: the column of an error. Equation: for `Some(d)`,
`j = min(bit_length(d), bins - 2)`, with `bit_length(0) = 0`; for `None`, `j = bins - 1`.
`bins` must be from 3 to 66, else `InvalidInput`. So column 0 is "exact", column `j` holds the
distances in `[2^(j-1), 2^j)` up to the cap, and the last column holds "no distance".

## Histogram::new

What it does: builds an empty histogram. It checks the axis (`ends`), `X` (1 to 65536) and `Y`
(3 to 66, by `error_bin(Y, None)`). The cells and the three counters start at 0.

## Histogram::add

What it does: counts one case. `x_bin(axis, X, x)` gives the bin: `Bin(i)` adds 1 to cell
`(i, error_bin(Y, ulps))`; `Under`, `Over` and `Nan` add 1 to their counter. The add saturates at
`u64::MAX`. It cannot fail: `new` checked the sizes.

## Histogram accessors

`axis` returns the axis. `under`, `over` and `nan` return the counters. `cell(i, j)` returns the
count of the cell, and 0 when `i` or `j` is outside the grid (no error). They read stored values and
calculate nothing.

## merge_histograms

What it does: adds the counts of `from` into `into`. The axes must be equal (`InvalidInput`, name
`from`). Each cell and each counter is `a = min(a + b, u64::MAX)` (saturating add). The sizes are equal
by type.

## histogram_total

What it calculates: the sum of all cells and the three counters, `sum(cells) + under + over + nan`,
with a saturating add in `u64`.

## error_quantile

What it calculates: the first error column `j` whose running count reaches a rank.

Equation: `n` is the sum of all cells (under, over and NaN are not in it). `rank = max(1, ceil(n * num / den))`.
The code gets the ceiling without overflow: `rank = (n / den) * num + ceil((n % den) * num / den)`
in `u128`, then `max(1)`. The result is the smallest `j` with `sum over i of cell(i, j'), j' <= j` not
below `rank`; `None` when the grid is empty (`n = 0`).

Errors: `den = 0` gives `InvalidInput` (name `den`); `num > den` gives `InvalidInput` (name `num`).
