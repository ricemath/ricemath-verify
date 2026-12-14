// Package verify ports the Rust crate ricemath-verify: the scoring core of
// accuracy reports for numerical code. It checks a computed number against an
// expected number.
//
// Absolute errors use the units of the input. Relative errors are
// dimensionless. ULP distances count representable values. Vector errors use
// norm units. Fractional ULP errors use the ULP at the oracle value. Tolerance
// tiers, histograms, fixture tables and Markdown reports support comparisons
// of computed and expected values.
//
// The package is pure Go. It uses only the standard library.
//
// # Types
//
// [Float] is the type set ~float32 | ~float64. Generic functions accept both
// widths. [Class] names the kind of a float. [Tolerance] holds a limit, from
// [NewAbsRel] or [NewUlps]. [Axis], [XBin], [Histogram] and [Score] count test
// cases. [Table] and [Expect] read fixture text.
//
// # Errors
//
// A function that can fail returns an error as its last result. Use
// [errors.Is] with [ErrInvalidInput], [ErrNoValue], [ErrFormat] or [ErrIo] to
// find the category. Use [errors.As] with [InvalidInputError], [NoValueError],
// [FormatError] or [IoError] to read the fields. A result that can be missing
// has a bool next to it.
//
// # Examples
//
// See the examples of this package, and the README.md file of the module
// folder, for a program for each function.
package verify
