# Accuracy report V1: FFT family (draft, not published)

Date: 2026-12-01. Harness: tools/verify/harness.py 1.0. Python 3.14.4.

## Status of this report

- This report is NOT published. Outward posts wait for the owner decision D8. A report with a negative finding about a library waits for the notice rule R4-9 (a private notice to its authors with the failing cases, 30 days, facts only).
- It states facts only: the input, the oracle value, the result and the measured error. It does not say how a library was written.
- Only libraries with a permissive licence are run. No GPL library is read or run (D9).

## Targets

| target | version | licence | transforms | note |
|---|---|---|---|---|
| numpy | numpy 2.5.5 | BSD-3-Clause | dft, rfft | numpy.fft (pocketfft lineage) |
| scipy | scipy 1.18.1 | BSD-3-Clause | dft, rfft, dct2 | scipy.fft (pocketfft lineage) |

numpy.fft and scipy.fft both use code of the pocketfft lineage. They are not independent of each other: agreement between them is not a second check.

Not run: rustfft 6.4.1 (MIT or Apache-2.0) (Rust crate): not run: the archive is in docs/sources/crates/; its 6 direct dependencies (num-complex, num-integer, num-traits, primal-check, strength_reduce, transpose) and their own dependencies are not vendored yet; oxifft 0.4.2 (Apache-2.0) (Rust crate): not run: the archive is in docs/sources/crates/; its dependencies (hashbrown, libm, num-complex, num-traits, oxifft-codegen, serde, spin and their own dependencies) are not vendored yet; scirs2-fft 0.6.6 (Apache-2.0) (Rust crate): not run: the archive is in docs/sources/crates/; its dependencies (scirs2-core, num_cpus, serde, serde_json, thiserror and their own dependencies) are not vendored yet; the count of other crates is not measured; apollo-fft 0.34.0 (MIT) (Rust crate): not run: the archive is in docs/sources/crates/; 14 direct dependencies (apollo-fft-macros, leto, moirai and others) are not vendored yet; the count of other crates is not measured.

## Oracle, cases and measure

- Cases: tests/fixtures/fft.tsv (sha256 320616f82660178d5247ac66ad43aa7722e878000a1617c3bda22623c091808e): the forward DFT (sign -, no scaling), the r2c transform (the first n // 2 + 1 outputs) and the DCT-II without scaling (y_k = 2 sum x_j cos(pi k (2 j + 1) / (2 n))), lengths 1 to 64 with random dyadic inputs (exact in f32 and f64) and the edge cases E01, E02, E03 (n = 1031, prime), E04 (n = 2062), E06, E07 and E08 of the ricemath test plan.
- Oracle: mpmath direct sums at 50 digits (closed forms for the impulse rows), rounded to the nearest float64 value.
- Measure: the l2 error ||y - o|| in units u = eps log2(max(n, 2)) ||o|| + tau sqrt(m), eps = 2^-52 (f64) or 2^-23 (f32), tau the smallest positive subnormal value of the type, m the number of output values (tau sqrt(m) is the error of a correct rounding of subnormal outputs). The results file also holds the plain relative l2 error. Tiers: T1 <= 1 u, T2 <= 4 u, T3 <= 32 u, F above or a result that is not finite or has the wrong length. The f32 rows (E13) use the f32 inputs of the random rows; the oracle is the same.

## Results

| target | transform | precision | cases | T1 | T2 | T3 | F | largest error (u) | at case | output type |
|---|---|---|---|---|---|---|---|---|---|---|
| numpy | dft | f64 | 68 | 68 | 0 | 0 | 0 | 0.791 | subnormal-16 | complex128 |
| numpy | rfft | f64 | 68 | 68 | 0 | 0 | 0 | 0.577 | subnormal-16 | complex128 |
| numpy | dft | f32 | 64 | 64 | 0 | 0 | 0 | 0.0981 | random-5 | complex64 |
| numpy | rfft | f32 | 64 | 64 | 0 | 0 | 0 | 0.106 | random-6 | complex64 |
| scipy | dft | f64 | 68 | 68 | 0 | 0 | 0 | 0.791 | subnormal-16 | complex128 |
| scipy | rfft | f64 | 68 | 68 | 0 | 0 | 0 | 0.577 | subnormal-16 | complex128 |
| scipy | dct2 | f64 | 68 | 67 | 1 | 0 | 0 | 1.03 | subnormal-16 | float64 |
| scipy | dft | f32 | 64 | 64 | 0 | 0 | 0 | 0.161 | random-5 | complex64 |
| scipy | rfft | f32 | 64 | 64 | 0 | 0 | 0 | 0.159 | random-6 | complex64 |
| scipy | dct2 | f32 | 64 | 64 | 0 | 0 | 0 | 0.248 | random-3 | float32 |

## Edge cases with no oracle (behaviour only, no verdict)

| target | transform | precision | case | edge | outcome |
|---|---|---|---|---|---|
| numpy | dft | f64 | empty | E01 | raised ValueError |
| numpy | dft | f64 | nan-8 | E06 | non-finite: nan 8, inf 0 of 16 |
| numpy | dft | f64 | inf-8 | E06 | non-finite: nan 0, inf 8 of 16 |
| numpy | rfft | f64 | empty | E01 | raised ValueError |
| numpy | rfft | f64 | nan-8 | E06 | non-finite: nan 5, inf 0 of 10 |
| numpy | rfft | f64 | inf-8 | E06 | non-finite: nan 0, inf 5 of 10 |
| scipy | dft | f64 | empty | E01 | raised ValueError |
| scipy | dft | f64 | nan-8 | E06 | non-finite: nan 8, inf 0 of 16 |
| scipy | dft | f64 | inf-8 | E06 | non-finite: nan 0, inf 8 of 16 |
| scipy | rfft | f64 | empty | E01 | raised ValueError |
| scipy | rfft | f64 | nan-8 | E06 | non-finite: nan 5, inf 0 of 10 |
| scipy | rfft | f64 | inf-8 | E06 | non-finite: nan 0, inf 5 of 10 |
| scipy | dct2 | f64 | empty | E01 | raised ValueError |
| scipy | dct2 | f64 | nan-8 | E06 | non-finite: nan 8, inf 0 of 8 |
| scipy | dct2 | f64 | inf-8 | E06 | non-finite: nan 6, inf 2 of 8 |

## Hard cases with a verdict

| target | transform | precision | case | edge | error (u) | tier |
|---|---|---|---|---|---|---|
| numpy | dft | f64 | impulse-1-1031 | E03 | 0.198 | 1 |
| numpy | dft | f64 | impulse-7-2062 | E04 | 0.193 | 1 |
| numpy | dft | f64 | huge-16 | E07 | 0.123 | 1 |
| numpy | dft | f64 | subnormal-16 | E07 | 0.791 | 1 |
| numpy | rfft | f64 | impulse-1-1031 | E03 | 0.202 | 1 |
| numpy | rfft | f64 | impulse-7-2062 | E04 | 0.191 | 1 |
| numpy | rfft | f64 | huge-16 | E07 | 0.0495 | 1 |
| numpy | rfft | f64 | subnormal-16 | E07 | 0.577 | 1 |
| scipy | dft | f64 | impulse-1-1031 | E03 | 0.198 | 1 |
| scipy | dft | f64 | impulse-7-2062 | E04 | 0.18 | 1 |
| scipy | dft | f64 | huge-16 | E07 | 0.123 | 1 |
| scipy | dft | f64 | subnormal-16 | E07 | 0.791 | 1 |
| scipy | rfft | f64 | impulse-1-1031 | E03 | 0.202 | 1 |
| scipy | rfft | f64 | impulse-7-2062 | E04 | 0.18 | 1 |
| scipy | rfft | f64 | huge-16 | E07 | 0.0495 | 1 |
| scipy | rfft | f64 | subnormal-16 | E07 | 0.577 | 1 |
| scipy | dct2 | f64 | impulse-1-1031 | E03 | 0.164 | 1 |
| scipy | dct2 | f64 | impulse-7-2062 | E04 | 0.192 | 1 |
| scipy | dct2 | f64 | huge-16 | E07 | 0.164 | 1 |
| scipy | dct2 | f64 | subnormal-16 | E07 | 1.03 | 2 |

## Not in this report

- E05 (n above 2^31), E09 to E12 and E14 to E16 of the test plan: not applicable to this one-dimensional run, or later. Speed is not measured.
- Rust targets: see Targets.
