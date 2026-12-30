# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | log10 bins and the FFT oracle (50 and 60 digits), route S of the absolute error |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X (nextafter, spacing, float32 and float64 arithmetic, linalg.norm); `numpy.fft` is a target of report V1 |
| scipy | 1.18.1 | BSD-3-Clause | documentation | `scipy.fft` (fft, rfft, dct type 2) is a target of report V1 |
| Python standard library | 3.14.4 | PSF | documentation | `fractions.Fraction`, `math.ulp`, `math.nextafter`, `float`, `repr`; the generator, the harness and the gate checks |
| IEEE 754 | 2019 | copyright | not read | the binary formats and rounding as recalled (`read: none`) |
| ricemath fixture files (`special`, `graphinv`) | - | MIT OR Apache-2.0 | yes | the table format of `src/table.rs` (`read: direct`) |
| ricemathplan (plan files of the verify shelf and P00) | - | private | yes | scope, report rules D8, D9, R4-9, C12 |
| rustfft, oxifft, scirs2-fft, apollo-fft | - | - | not read | named as report targets; not run (not in the offline cache) |
| GPL libraries (for example FFTW, GSL) | - | GPL | not read | not read, not run (D9) |
| Microsoft Excel C API public reference | checked 2026-12-06 | [CC-BY-4.0 documentation licence](https://raw.githubusercontent.com/MicrosoftDocs/office-developer-client-docs/main/LICENSE); [Learn terms](https://learn.microsoft.com/en-us/legal/termsofuse) | documentation only: data types, memory, registration, Excel12v and XLL callbacks | interface facts for own 64-bit declarations; no SDK files or copied implementation; read: direct; locators: Data types used by Excel, Excel4v/Excel12v, xlfRegister (Form 1), xlGetName, xlFree, xlCoerce, xlAutoOpen |
<!-- parts -->

Values: mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (Python 3.14.4, the oracle environment of the owner).
The generator and the harness call these packages. Their source code was not read.

Statement: the authors did not read, translate or run the source or tests of any accuracy, testing or FFT
library while writing this repository. Nothing was downloaded.
| https://docs.nlr.gov/docs/fy08osti/34302.pdf | 2026-12-17 | 1b9e2b6131d89ebc17fe4c047e64a0168143c949bfe6fafe06d856d651555cc2 | not kept: docs/sources/nrel-spa-34302.pdf |
| https://iapws.org/documents/release/IF97-Rev | 2026-12-17 | 4f2209ecb86372001605327a1862e0b70ba2c5b0595c1d6ea7e69a53230171bb | not kept in git: docs/sources/iapws-if97-revised-release.pdf |
| https://iapws.org/technical-guidance/release/IF97-Rev.download | 2026-12-17 | c92f887e989cbf074af1fa982083dc54195d57691eab4fbc950ef6098d4cf1f4 | not kept in git: docs/sources/iapws-if97-revised-release.pdf (IAPWS, Revised Release on the IAPWS Industrial Formulation 1997) |
| https://gml.noaa.gov/grad/solcalc/solareqns.PDF | 2026-12-17 | 7fa1fdb5f6b5c05ab1ec3ffde92e6fb2d5df98bf1a87055075ae2c3c1240a627 | not kept: docs/sources/noaa-solareqns.pdf |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
| https://static.crates.io/crates/rustfft/rustfft-6.4.1.crate | 2026-12-22 | 21db5f9893e91f41798c88680037dba611ca6674703c1a18601b01a72c8adb89 | docs/sources/crates/rustfft-6.4.1.crate |
| https://static.crates.io/crates/oxifft/oxifft-0.4.2.crate | 2026-12-22 | 9d47858f0ced62828f8e665439079356e975cc0cc40c41d2202aeebd05a4b915 | docs/sources/crates/oxifft-0.4.2.crate |
| https://static.crates.io/crates/scirs2-fft/scirs2-fft-0.6.6.crate | 2026-12-22 | 223554e7eb056623fccdeea1dac4ab119f22deb50bceb43c82fdfa36aef0d6ce | docs/sources/crates/scirs2-fft-0.6.6.crate |
| https://static.crates.io/crates/apollo-fft/apollo-fft-0.34.0.crate | 2026-12-22 | 7cd657b2942068fa7906de6256f4937b1b5ca60bafb2fef46bc6484325c0c914 | docs/sources/crates/apollo-fft-0.34.0.crate |

Licence check of the four archives (2026-12-22; read: direct, `tar -t` list and the `license` field of the `Cargo.toml` in each archive):

| Archive | `license` field | Licence file in the archive |
|---|---|---|
| rustfft-6.4.1.crate | MIT OR Apache-2.0 | `LICENSE-APACHE`, `LICENSE-MIT` |
| oxifft-0.4.2.crate | Apache-2.0 | `LICENSE` (Apache License 2.0 text, first lines read) |
| scirs2-fft-0.6.6.crate | Apache-2.0 | none in the archive; the licence is the `Cargo.toml` field only |
| apollo-fft-0.34.0.crate | MIT | none in the archive; the licence is the `Cargo.toml` field only |
