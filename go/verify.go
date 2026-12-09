// Package verify ports the Rust crate ricemath-verify in this repository: the
// scoring core of accuracy reports for numerical code. Absolute errors use the
// units of the input, relative errors are dimensionless, and ULP distances count
// representable values. Vector errors use norm units; fractional ULP errors use
// the ULP at the oracle value. Tolerance tiers, histograms, fixture tables, and
// markdown reports support comparisons of computed and expected values.
package verify

// Version is the release version shared with the Rust crate.
const Version = "0.1.1"

// Float admits float32, float64, and types with those underlying types.
type Float interface{ ~float32 | ~float64 }
