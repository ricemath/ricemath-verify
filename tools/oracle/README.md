# Oracle and fixture generator

- `formulas.py`: exact models of IEEE binary32 and binary64 values (Python integers and `Fraction`):
  decoding of bit patterns, rounding to nearest even with subnormals and overflow, the ordered line, and
  route O of every function of the crate. Route S methods are next to them.
- `fft.py`: the FFT oracle of report V1: mpmath direct sums of the DFT, the r2c transform and the DCT-II
  at 50 digits, a second sum with `expjpi` at 60 digits, closed forms of impulse inputs, energy checks.
- `gen_fixtures.py`: writes `tests/fixtures/fft.tsv`, `values.tsv`, `exact.tsv` and `MANIFEST`. It stops
  when two routes differ.

Run it in the oracle environment (mpmath, numpy), at low priority:

    nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

The gate does not run it. `tools/check_fixtures.py` checks the MANIFEST. Rows do not change these files.
