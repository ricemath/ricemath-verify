# Go package verify

## Status

The pure Go port covers every public Rust function in this checkout. It is not published.

| Part | Content | Status |
|---|---|---|
| 1 | Module, Float, errors, fixture support | done |
| 2 | ULP distance and size, classification and scalar errors | done |
| 3 | Tolerances and minimum passing bounds | done |
| 4 | Histogram bins, merging, totals and quantiles | done |
| 5 | Fixture tables and field decoders | done |
| 6 | Fractional ULP errors, growth fits and scores | done |
| 7 | Reports and vector errors | done |
| 8 | This guide and checked examples | done |

## Use

Module: `github.com/ricemath/ricemath-verify-rust/go`. Package: `verify`.
Use Go 1.24 or newer. The package uses only the standard library, with no third-party modules.

Use a local clone until publication. In your application's `go.mod`, add:

```go
require github.com/ricemath/ricemath-verify-rust/go v0.0.0

replace github.com/ricemath/ricemath-verify-rust/go => /absolute/path/to/ricemath-verify-rust/go
```

Import it with:

```go
import verify "github.com/ricemath/ricemath-verify-rust/go"
```

## API

`Float` is the type set `~float32 | ~float64`; generic functions accept both widths
and types with those underlying types. Rust `f32` and `f64` map to Go `float32` and
`float64`. Choose a type argument when inference has no numeric argument to use,
for example `ParseTable[float64]`. `Version` is the shared release version.

These are the 36 public Rust free functions and their Go names. Names are in package `verify`.

| Rust function | Go function | Result units |
|---|---|---|
| `class` | `NewClass` | classification |
| `class_match` | `ClassMatch` | boolean |
| `abs_error` | `AbsError` | input units |
| `rel_error` | `RelError` | dimensionless ratio |
| `ulp_distance` | `UlpDistance` | representable ULP steps |
| `ulp_size` | `UlpSize` | input units |
| `ulp_error` | `UlpError` | fractional ULPs at the oracle, in the type of got |
| `signed_ulp_error` | `SignedUlpError` | signed fractional ULPs |
| `max_ulp_error` | `MaxUlpError` | fractional ULPs and first zero-based index |
| `check` | `Check` | boolean |
| `first_passing` | `FirstPassing` | zero-based tier index |
| `min_abs` | `MinAbs` | input units |
| `min_rel` | `MinRel` | dimensionless relative bound |
| `x_bin` | `NewXBin` | zero-based input bin or outside class |
| `error_bin` | `ErrorBin` | zero-based ULP-error bin |
| `merge_histograms` | `MergeHistograms` | case counts |
| `histogram_total` | `HistogramTotal` | cases |
| `error_quantile` | `ErrorQuantile` | zero-based error bin |
| `parse_table` | `ParseTable` | table text |
| `read_file` | `ReadFile` | UTF-8 file text |
| `parse_f64` | `ParseF64` | decoded input units |
| `parse_f32` | `ParseF32` | decoded input units |
| `parse_expect` | `ParseExpect` | expectation token |
| `list` | `NewList` | text items |
| `write_repr_f64` | `WriteReprF64` | round-trip text |
| `write_repr_f32` | `WriteReprF32` | round-trip text |
| `growth_fit` | `GrowthFit` | dimensionless slope and intercept in log2 space |
| `write_summary` | `WriteSummary` | score text |
| `write_markdown` | `WriteMarkdown` | Markdown report text |
| `l2_norm` | `L2Norm` | input units |
| `l1_norm` | `L1Norm` | input units |
| `rel_l2_error` | `RelL2Error` | dimensionless ratio |
| `rel_l1_error` | `RelL1Error` | dimensionless ratio |
| `rel_max_error` | `RelMaxError` | dimensionless ratio |
| `max_abs_error` | `MaxAbsError` | input units and first zero-based index |
| `max_ulp_distance` | `MaxUlpDistance` | ULP steps and first zero-based index |

| Rust type or variant | Go name | Construction or access |
|---|---|---|
| `Float` | `Float` | `float32`, `float64`, or types with those underlying types |
| `Class` | `Class` | `NewClass`, `String` (Rust `name`) |
| `Class::Nan` | `ClassNan` | any NaN payload or sign |
| `Class::NegInfinite`, `Class::PosInfinite` | `ClassNegInfinite`, `ClassPosInfinite` | signed infinities |
| `Class::NegNormal`, `Class::PosNormal` | `ClassNegNormal`, `ClassPosNormal` | signed normal values |
| `Class::NegSubnormal`, `Class::PosSubnormal` | `ClassNegSubnormal`, `ClassPosSubnormal` | signed subnormals |
| `Class::NegZero`, `Class::PosZero` | `ClassNegZero`, `ClassPosZero` | signed zeros |
| `Tolerance<T>` | `Tolerance[T]`, `ToleranceKind` | `NewAbsRel`, `NewUlps`; `ToleranceAbsRel`, `ToleranceUlps` |
| `Axis::Linear`, `Axis::Log10` | `Axis`, `AxisKind` | `NewLinearAxis`, `NewLog10Axis`; `AxisLinear`, `AxisLog10` |
| `XBin` | `XBin`, `XBinKind` | `Kind` and `Index` |
| `XBin::Bin` | `XBinBin` | `NewXBinBin` |
| `XBin::Under` | `XBinUnder` | `NewXBinUnder` |
| `XBin::Over` | `XBinOver` | `NewXBinOver` |
| `XBin::Nan` | `XBinNan` | `NewXBinNan` |
| `Histogram<X, Y>` | `Histogram[T]` | `NewHistogram`; runtime bin dimensions, `Add`, `Axis`, `Cell`, `Under`, `Over`, `Nan` |
| `Score<T, N, X, Y>` | `Score[T]` | `NewScore`; runtime tiers and dimensions, `Add`, `Cases`, `Passed`, `Failed`, `ClassMismatches`, `Unscored`, `MaxUlps`, `MaxAbs`, `Tiers`, `Histogram` |
| `Table` | `Table[T]` | `HeaderLines`, `Header`, `ColumnCount`, `Column`, `ColumnName`, `RecordCount`, `Records` |
| `Records` | `Records[T]` | `Next` returns a record and availability boolean |
| `Record` | `Record[T]` | `Line`, `Field`, `Get` |
| `Expect` | `Expect`, `ExpectKind` | `Kind`, `Name`, `Line` |
| `Expect::Value` | `ExpectValue` | `NewExpectValue` |
| `Expect::NoValue` | `ExpectNoValue` | `NewExpectNoValue` |
| `Expect::InvalidInput` | `ExpectInvalidInput` | `NewExpectInvalidInput` |
| `Expect::Format` | `ExpectFormat` | `NewExpectFormat` |
| `Expect::Io` | `ExpectIo` | `NewExpectIo` |
| `List` | `List` | `NewList`, `Next` |
| `Error` | `error` | the four concrete pointer types below |
| `Error::InvalidInput` | `InvalidInputError` | `Name`, `Reason` |
| `Error::NoValue` | `NoValueError` | `Reason` |
| `Error::Format` | `FormatError` | `Line`, `Reason` |
| `Error::Io` | `IoError` | `Reason` |

Go returns errors as the final result. Optional results use an availability boolean;
`UlpDistance` returns false for NaNs or unequal infinities, and zero/true for equal
infinities. Signed zeros share one ULP point. `FirstPassing` and `ErrorQuantile`
return an index, availability boolean, and error. All indices are zero-based except
physical table line numbers, which start at 1. Writers accept `io.Writer` and return
its errors. Go uses slices and allocated storage for tables, histograms and scores.

## Errors

Use `errors.Is` to identify a category, including through wrapping with `%w`.
Use `errors.As` to read the corresponding pointer type's fields. The error strings
match Rust `Display`; braces below mark substituted field values.

| Sentinel | Concrete type | Text |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `invalid input {name}: {reason}` |
| `ErrNoValue` | `*NoValueError` | `no value: {reason}` |
| `ErrFormat` | `*FormatError` | `format error on line {line}: {reason}` |
| `ErrIo` | `*IoError` | `input or output error: {reason}` |

Invalid input identifies an argument outside its domain. No value means valid
arguments produced a nonfinite result. Format errors identify malformed fixture
text; I/O errors identify unreadable files or invalid UTF-8. Writer errors propagate
as returned by the writer rather than being converted to one of these categories.

## Results and bits

The Go functions follow the steps of the Rust code. Go's `math` transcendental
functions use algorithms different from Rust's `libm`; Go computes the `float32`
math operations in `float64`, then narrows the result. A Go result can therefore
differ from the Rust result in the last bits: results are not guaranteed bit-identical.
The Go tests hold every replayed result within the tolerance of its fixture row,
using the same bounds as the Rust tests. Exact rows require exact results.
These measured bounds apply to the fixture inputs, not every possible input.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds
the product before addition, so no architecture fuses those operations into an FMA.
Absolute errors and vector norms have input units; relative errors are dimensionless.
Fractional ULP errors use the spacing at the oracle for the type of the computed value.

## Tests

The Go tests replay `tests/fixtures/exact.tsv` and `tests/fixtures/values.tsv`, plus
`tests/data/fractional_signed.tsv`, `tests/data/growth.tsv`, `tests/data/histogram_merge.tsv`,
`tests/data/tolerance_min.tsv`, `tests/data/vector_l1.tsv` and `tests/data/repr_f32.tsv`.
The `fft.tsv` fixture is input to the separate report harness, not a Go replay.
Tests cover both float widths, typed errors, properties and first-index tie rules.

Run the complete project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Go steps run the following commands from `go/` (formatter paths are shown
from the repository root, as in the gate). Optional tools print SKIPPED when absent.

```sh
go build ./...
go vet ./...
gofumpt -l go
goimports -l go
staticcheck ./...
golangci-lint run ./... # configuration: go/.golangci.yml
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

The gate checks that formatter output is empty and that no third-party dependency
or `go.sum` exists. With no C compiler it uses `CGO_ENABLED=0` tests and benchmarks
and skips the race detector. It sets `GOTOOLCHAIN=local`, `GOPROXY=off`, `GOWORK=off`.
It cross-builds with `CGO_ENABLED=0 GOOS=<os> GOARCH=<arch> go build ./...` for
`linux/arm64`, `darwin/arm64`, `windows/amd64`, `js/wasm` and big-endian
`linux/s390x`; it also runs `go vet ./...` for `linux/s390x`.

To run only the examples and document checks:

```sh
cd go && go test -race -run 'Example|Docs' -v ./...
```

## Example

The following bodies are copied from the marked examples in `go/example_test.go`.
Use imports `fmt` and the package path above for classification, and add `errors`
and `math` for the error example. The five executable examples use the first
successful fixture row of their function, or the first `ulp_size` error row.
Floating-point values print with 10 significant digits (`%.10g`).

```go
x := 0.0
fmt.Printf("class(%.10g) = %s\n", x, verify.NewClass(x))
```

```go
_, err := verify.UlpSize(math.Inf(1))
fmt.Printf("invalid input = %t\n", errors.Is(err, verify.ErrInvalidInput))
var invalid *verify.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Printf("argument = %s, reason = %s\n", invalid.Name, invalid.Reason)
}
fmt.Printf("%v\n", err)
```

Their combined output, in source order:

<!-- expected output of go/example_test.go -->
```text
class(0) = +zero
invalid input = true
argument = x, reason = must be finite
invalid input x: must be finite
```
