# ricemath-verify

The scoring core of accuracy reports for numerical code, in Rust: the ULP distance of two `f32` or `f64`
values from their bit patterns, the class match of signed zeros, NaN and infinities, absolute and relative
errors, a tolerance model with ordered tiers, a streaming score with an error-versus-input histogram, norm
errors of vectors, the error in fractions of an ULP of a high-precision oracle, a reader for tab-separated
fixture files and a markdown report writer. `no_std`, no allocation (only the file reader of the feature
`std` allocates), no unsafe code, results bit-identical on every platform (float math through `libm`).

The repository also holds the report harness `tools/verify/` (Python, standard library) and the first
report, `docs/reports/v1-fft.md`: numpy.fft and scipy.fft against mpmath fixtures of the DFT, the r2c
transform and the DCT-II. The report is a draft and is not published.

## Status: started, nothing published

The repository is seeded: the float trait, the error type, the modules `ulp` and `metric`, the oracle
fixtures of every planned function, the report harness with report V1, and the gate. The SkyBuild factory
writes the other modules row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

The functions are checked against exact Python integer and `Fraction` models, a second method (bit
patterns or mpmath), and numpy and the Python standard library.

```rust
use ricemath_verify::metric::{class_match, rel_error};
use ricemath_verify::ulp::ulp_distance;

// Test numbers: a computed value two steps above the expected value 0.1.
let expected = 0.1_f64;
let got = f64::from_bits(expected.to_bits() + 2);
assert_eq!(ulp_distance(expected, got), Some(2));
assert!(rel_error(expected, got).unwrap() < 4.0 * f64::EPSILON);
assert!(!class_match(0.0_f64, -0.0)); // the sign of an expected zero counts
```

A score states measured agreement with stated fixtures and tolerances. It is not a proof of correctness
for other inputs.

## Functions

The release row fills this table (function, rule, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
