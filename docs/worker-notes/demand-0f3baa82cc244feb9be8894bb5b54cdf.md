# Worker notes: VERIFY-PERL-4-FIXTURE-REPLAY-WITH-EQUAL-BITS

- Plan: add perl/t/lib/Replay.pm (slot decode/encode, name table) and perl/t/10-replay.t (replays every R line); list both in perl/MANIFEST (00-dist.t requires every file listed, so two lines, not one).
- Read fixture_results.rs and wasm/src/lib.rs for the argument and result slot layouts.
- Functions with no Perl binding (list, parse_expect, write_repr_*, x_bin, error_bin, histogram ones) are counted, not replayed.
- Wrote both files and the MANIFEST lines. Built the C library and made target/perl/fixture_results.tsv.
- Running perl, prove and tools/gate.sh needs approval in this session, so none ran. The code is untested: expect first-run differences (class code mapping, result slot layouts) and perltidy/perlcritic findings.
- Next run: `tools/gate.sh`, then fix the first ten differences the test prints with `note`.
