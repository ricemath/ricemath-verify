Mutants not caught before this row: 1; killed by this row: 0; listed as equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| src/ulp.rs line 46 (`ulp_distance`), col 19 | `\|\|` to `&&` | A NaN is not finite, so with one NaN the next check returns `(a.to_bits_u64() == b.to_bits_u64()).then_some(0)`, and a NaN bit pattern never equals the bit pattern of a non-NaN value, so the result is `None` as before; with two NaN the changed line still returns `None`. |
