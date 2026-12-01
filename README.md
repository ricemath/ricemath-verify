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

## Status: release 0.1 is ready for the owner's decision

All modules of release 0.1 are written, the fixtures replay in the tests, and the gate is green. The owner
decides on the release and then publishes (`docs/release-checklist-0.1.md`). Nothing is on crates.io yet;
the crate has `publish = false` and version `0.1.0`.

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

All 24 public functions. The last two columns give the fixture rows and the largest error (`worst`) of
`docs/validation-report.json` for `f64` and `f32`. `exact` means the function is replayed against
`exact.tsv` and the largest error is 0; a number is the largest error of a `values.tsv` function in the unit
of the function. A function with no float type has one count, in the `f64` column.

| Function | Gives | Rule or method | f64 rows, worst | f32 rows, worst |
|---|---|---|---|---|
| `ulp_distance` | ULP distance of two values | steps on the ordered line, `+0` and `-0` one point | 864, exact | 864, exact |
| `ulp_size` | size of one ULP of a value | `2^(max(e, emin) - p + 1)` | 68, exact | 68, exact |
| `class` | class of a value | nine classes from the bit pattern | 68, exact | 68, exact |
| `class_match` | class match of expected and computed value | NaN needs NaN, zero and infinity need the same bits | 794, exact | 794, exact |
| `abs_error` | absolute error | one rounding of `abs(got - expected)` | 173, exact | 173, exact |
| `rel_error` | relative error | `abs(got - expected) / abs(expected)` with an overflow path | 133, 5.000e-1 | 133, 5.000e-1 |
| `check` | verdict of one tolerance on one case | `abs + rel * abs(expected)`, or a bound in ULP | 653, exact | 653, exact |
| `first_passing` | first tier of an ordered list that passes | tiers checked in order | 120, exact | 120, exact |
| `x_bin` | input bin of a value | linear or log10 axis, `floor(t * bins)`, clamped | 848, exact (no float type) | - |
| `error_bin` | error bin of a ULP distance | bit length of the distance | 98, exact (no float type) | - |
| `parse_table` | records of a fixture text | header lines, column line, tab-separated records | 20, exact (no float type) | - |
| `read_file` | a fixture file as a table (feature `std`) | reads the file into a `String` | 4, exact (no float type) | - |
| `parse_f64` | `f64` of a fixture field | grammar and rounding of core `str::parse` | 82, exact | - |
| `parse_f32` | `f32` of a fixture field | grammar and rounding of core `str::parse` | - | 82, exact |
| `parse_expect` | expected value or error token of a field | tokens `-`, `NoValue`, `InvalidInput:<name>`, `Format:<line>`, `Io` | 17, exact (no float type) | - |
| `list` | items of a separated list | `,` or `;` separator, `-` for the empty list | 11, exact (no float type) | - |
| `write_repr_f64` | Python `repr` text of an `f64` | shortest round-trip digits | 63, exact | - |
| `l2_norm` | l2 norm of a vector | scaled sum of squares, no overflow or underflow | 26, 8.657e-1 | 26, 8.153e-1 |
| `rel_l2_error` | relative l2 error of a vector | l2 norm of the difference over the l2 norm of the expected vector | 47, 4.755e14 | 47, 5.285e5 |
| `rel_max_error` | relative max error of a vector | largest element error over the largest expected element | 47, 0 | 47, 4.072e-1 |
| `max_abs_error` | largest absolute error and its first index | element-wise absolute error | 47, exact | 47, exact |
| `ulp_error` | error in fractions of an ULP of an oracle | `abs(got - oracle) / u`, `u` the ULP of the type at `abs(oracle)` | 51, 0 | 51, 0 |
| `write_summary` | one-line summary of a score | counts per tier, failures, largest errors | 8, exact | 8, exact |
| `write_markdown` | markdown report of a score | counts table and heat map of the histogram | 8, exact | 8, exact |

The large `worst` values of `rel_l2_error` and `rel_error` are the largest values measured over all rows of
the fixture file, including the rows of hard cases. The numbers state measured agreement with the fixtures;
they do not state how the function behaves on other inputs.

```rust
use ricemath_verify::histogram::{Axis, Histogram};
use ricemath_verify::report::write_markdown;
use ricemath_verify::score::Score;
use ricemath_verify::tolerance::Tolerance;

// Three tiers (an absolute and relative bound, 4 ULP, 16 ULP), 4 input bins on a linear axis, 8 error bins.
let tiers = [
    Tolerance::abs_rel(0.0_f64, 1e-15).unwrap(),
    Tolerance::ulps(4),
    Tolerance::ulps(16),
];
let histogram = Histogram::<4, 8>::new(Axis::Linear { lo: 0.0, hi: 4.0 }).unwrap();
let mut score = Score::new(tiers, histogram).unwrap();

// Test numbers 0, 1 and 2: the input is a test number's x value, the expected value is 0.1, and the
// computed value is 0, 3 and 100 steps above it.
for (index, steps) in [0_u64, 3, 100].into_iter().enumerate() {
    let expected = 0.1_f64;
    let got = f64::from_bits(expected.to_bits() + steps);
    score.add(index, index as f64 + 0.5, expected, got);
}

let mut text = String::new();
write_markdown(&mut text, "Example report", &score).unwrap();
println!("{text}");
```

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
