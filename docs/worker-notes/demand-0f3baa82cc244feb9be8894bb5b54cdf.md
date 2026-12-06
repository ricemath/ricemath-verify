# Worker notes: VERIFY-PERL-4-FIXTURE-REPLAY-WITH-EQUAL-BITS

- Plan: add perl/t/lib/Replay.pm (slot decode/encode, name table) and perl/t/10-replay.t (replays every R line); list both in perl/MANIFEST (00-dist.t requires every file listed, so two lines, not one).
- Read fixture_results.rs and wasm/src/lib.rs for the argument and result slot layouts.
- Functions with no Perl binding (list, parse_expect, write_repr_*, x_bin, error_bin, histogram ones) are counted, not replayed.
