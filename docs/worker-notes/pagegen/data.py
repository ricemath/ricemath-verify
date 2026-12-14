# Per-function data for the Go and Perl pages. Used by gen.py. Not part of the library.
FL = "`T` (`float32` or `float64`)"
FV = "`[]T`"
F = []


def add(**k):
    F.append(k)


add(key="class", go="NewClass", gocall="func NewClass[T Float](x T) Class", pl="class", plcall="class($x)",
    inputs=[("x", FL, "number", "none", "the float to classify", "any value")],
    res=("`Class`, a whole-number type from 0 (`ClassNan`) to 8 (`ClassPosInfinite`). `Class.String` gives the name.",
         "integer code from 0 (NaN) to 8 (positive infinity), in the same order as the Go `Class` values."),
    errs=[], method="It reads the sign, exponent and fraction bits of `x`.",
    ge='fmt.Printf("class = %s\\n", verify.NewClass(0.0))',
    pe='my $c = class(0.0);\nprint "class = $c\\n";', pout="class = 5\n")
add(key="class_match", go="ClassMatch", gocall="func ClassMatch[T Float](expected, got T) bool", pl="class_match", plcall="class_match($expected, $got)",
    inputs=[("expected", FL, "number", "none", "the right value", "any value"), ("got", FL, "number", "none", "the value to check", "any value")],
    res=("`bool`: `true` when the classes match. A NaN needs a NaN. An infinity needs the same infinity. A zero needs a zero with the same sign. Any other finite value needs a finite value.",
         "integer: 1 when the classes match, else 0."),
    errs=[], method="It compares the classes of the two values.",
    ge='fmt.Printf("match = %t\\n", verify.ClassMatch(1.0, 2.5))',
    pe='printf "match = %s\\n", class_match( 1.0, 2.5 ) ? \'true\' : \'false\';')
add(key="abs_error", go="AbsError", gocall="func AbsError[T Float](expected, got T) (T, error)", pl="abs_error", plcall="abs_error($expected, $got)",
    inputs=[("expected", FL, "number", "input units", "the right value", "finite"), ("got", FL, "number", "input units", "the value to check", "finite")],
    res=("`T`, in input units: `|got - expected|`, rounded once.", "number, in input units: `|got - expected|`."),
    errs=[("IV", "expected or got", "The value is NaN or infinite. Give a finite value."), ("NV", "", "The error is larger than the largest finite float. Use smaller values.")],
    method="One subtraction, then the absolute value.",
    ge='v, err := verify.AbsError(1.0, 1.25)\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("abs_error = %.10g\\n", v)',
    pe='printf "abs_error = %.10g\\n", abs_error( 1.0, 1.25 );')
add(key="rel_error", go="RelError", gocall="func RelError[T Float](expected, got T) (T, error)", pl="rel_error", plcall="rel_error($expected, $got)",
    inputs=[("expected", FL, "number", "input units", "the right value", "finite, not 0"), ("got", FL, "number", "input units", "the value to check", "finite")],
    res=("`T`, no unit: `|got - expected| / |expected|`.", "number, no unit: `|got - expected| / |expected|`."),
    errs=[("IV", "expected or got", "The value is NaN or infinite, or `expected` is 0. Give finite values, and a non-zero `expected`."), ("NV", "", "The result is too large for the type. Use smaller differences.")],
    method="One subtraction and one division. It halves the values first when the difference would overflow.",
    ge='v, err := verify.RelError(2.0, 2.5)\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("rel_error = %.10g\\n", v)',
    pe='printf "rel_error = %.10g\\n", rel_error( 2.0, 2.5 );')
add(key="ulp_distance", go="UlpDistance", gocall="func UlpDistance[T Float](a, b T) (uint64, bool)", pl="ulp_distance", plcall="ulp_distance($a, $b)",
    inputs=[("a", FL, "number", "none", "the first float", "any value"), ("b", FL, "number", "none", "the second float", "any value")],
    res=("`uint64` in ULP steps, and a `bool`. The `bool` is `false` when a value is NaN, when exactly one value is infinite, or when the infinities have opposite signs. The values +0 and -0 count as the same number.",
         "integer in ULP steps, or `undef` in the cases where Go gives `false`."),
    errs=[], method="It puts the floats in one order by their bit patterns, and it subtracts the two positions.",
    ge='distance, ok := verify.UlpDistance(1.0, math.Nextafter(1.0, 2.0))\nfmt.Printf("distance = %d, defined = %t\\n", distance, ok)',
    pe='my $distance = ulp_distance( 1.0, 1.0000000000000002 );\nprintf "distance = %d, defined = %s\\n", $distance, defined $distance ? \'true\' : \'false\';')
add(key="ulp_size", go="UlpSize", gocall="func UlpSize[T Float](x T) (T, error)", pl="ulp_size", plcall="ulp_size($x)",
    inputs=[("x", FL, "number", "input units", "the float to measure at", "finite; the sign does not matter")],
    res=("`T`, in input units: the distance from `|x|` to the next larger float. At 0 it is the smallest positive float.", "number, in input units: the same distance."),
    errs=[("IV", "x", "`x` is NaN or infinite. Give a finite value.")],
    method="It reads the exponent of `x` from its bit pattern and builds the power of two that is the step.",
    ge='size, err := verify.UlpSize(1.0)\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("ulp_size = %.10g\\n", size)',
    pe='printf "ulp_size = %.10g\\n", ulp_size(1.0);')
add(key="ulp_error", go="UlpError", gocall="func UlpError[T Float](oracle float64, got T) (float64, error)", pl="ulp_error", plcall="ulp_error($oracle, $got)",
    inputs=[("oracle", "`float64`", "number", "input units", "the exact answer", "finite, not larger than the largest value of the type of `got`"), ("got", FL, "number", "input units", "the result to check", "finite")],
    res=("`float64`, in fractional ULPs: `|got - oracle|` divided by the size of one step at `|oracle|`.", "number, in fractional ULPs."),
    errs=[("IV", "oracle", "`oracle` is NaN, infinite or too large for the type. Give a finite value in range."), ("IV", "got", "`got` is NaN or infinite. Give a finite value."), ("NV", "", "The result is too large for `float64`.")],
    method="It divides the difference by the exact power of two that is the step at the oracle.",
    ge='e, err := verify.UlpError(1.0, math.Nextafter(1.0, 2.0))\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("ulp_error = %.10g\\n", e)',
    pe='printf "ulp_error = %.10g\\n", ulp_error( 1.0, 1.0000000000000002 );')
add(key="signed_ulp_error", go="SignedUlpError", gocall="func SignedUlpError[T Float](oracle float64, got T) (float64, error)", pl="signed_ulp_error", plcall="signed_ulp_error($oracle, $got)",
    plain="Tells you the error of a result in steps, with a fraction and a sign. Use it when you want to know if the result is above or below the exact answer.",
    inputs=[("oracle", "`float64`", "number", "input units", "the exact answer", "finite, not larger than the largest value of the type of `got`"), ("got", FL, "number", "input units", "the result to check", "finite")],
    res=("`float64`, in fractional ULPs. It is the error of `UlpError` with a sign (the sign of `got - oracle`).", "number, in fractional ULPs, with a sign."),
    errs=[("IV", "oracle or got", "The value is NaN, infinite or (for `oracle`) too large for the type. Give a finite value in range."), ("NV", "", "The result is too large for `float64`.")],
    method="It divides the signed difference by the exact power of two that is the step at the oracle.",
    ge='e, err := verify.SignedUlpError(1.0, 0.9999999999999999)\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("signed_ulp_error = %.10g\\n", e)',
    pe='printf "signed_ulp_error = %.10g\\n", signed_ulp_error( 1.0, 0.9999999999999999 );')
add(key="max_ulp_error", go="MaxUlpError", gocall="func MaxUlpError[T Float](oracle []float64, got []T) (worst float64, at int, err error)", pl="max_ulp_error", plcall="max_ulp_error(\\@oracle, \\@got)",
    plain="Tells you the largest error of a list of results in steps, with a fraction, and where it is.",
    inputs=[("oracle", "`[]float64`", "array ref", "input units", "the exact answers", "finite; same length as `got`"), ("got", FV, "array ref", "input units", "the results to check", "finite")],
    res=("`worst` (`float64`, fractional ULPs) and `at` (`int`, zero-based index of the first case with the largest error).", "hash ref: `value` (fractional ULPs) and `index` (zero-based)."),
    errs=[("IV", "oracle or got", "The lengths differ, or a value is NaN, infinite or out of range. Give lists of the same length with finite values.")],
    method="It calls `UlpError` on each pair and keeps the largest.",
    ge='worst, at, err := verify.MaxUlpError([]float64{1, 2, 4}, []float64{1, 2.0000000000000004, 4})\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("max_ulp_error = %.10g at %d\\n", worst, at)',
    pe='my $r = max_ulp_error( [ 1, 2, 4 ], [ 1, 2.0000000000000004, 4 ] );\nprintf "max_ulp_error = %.10g at %d\\n", $r->{value}, $r->{index};')
add(key="NewAbsRel", ref="Tolerance::abs_rel", go="NewAbsRel", gocall="func NewAbsRel[T Float](abs, rel T) (Tolerance[T], error)", pl=None,
    inputs=[("abs", FL, "-", "input units", "the absolute limit", "finite, 0 or more"), ("rel", FL, "-", "none", "the relative limit", "finite, 0 or more")],
    res=("`Tolerance[T]` that passes when `|got - expected| <= abs + rel * |expected|`.", ""),
    errs=[("IV", "abs or rel", "The limit is NaN, infinite or below 0. Give a finite limit of 0 or more.")],
    method="It checks the two limits and stores them.",
    ge='tol, err := verify.NewAbsRel(1e-9, 1e-9)\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("kind is abs/rel = %t\\n", tol.Kind == verify.ToleranceAbsRel)')
add(key="NewUlps", ref="Tolerance::ulps", go="NewUlps", gocall="func NewUlps[T Float](n uint64) Tolerance[T]", pl=None,
    inputs=[("n", "`uint64`", "-", "ULP steps", "the largest accepted ULP distance", "0 to 2^64 - 1")],
    res=("`Tolerance[T]` that passes when the ULP distance is `n` or less.", ""),
    errs=[], method="It stores `n`.",
    ge='tol := verify.NewUlps[float64](4)\nfmt.Printf("ulps = %d\\n", tol.Ulps)')
add(key="check", go="Check", gocall="func Check[T Float](tolerance Tolerance[T], expected, got T) (bool, error)", pl="check", plcall="check($tolerance, $expected, $got)",
    inputs=[("tolerance", "`Tolerance[T]`", "hash ref", "-", "the accepted error", "from `NewAbsRel` or `NewUlps`; in Perl a hash ref with `kind`, `abs`, `rel`, `ulps`"),
            ("expected", FL, "number", "input units", "the right value", "NaN and infinity are allowed"), ("got", FL, "number", "input units", "the value to check", "NaN and infinity are allowed")],
    res=("`bool`: `true` when the case passes. When a value is NaN or infinite, the answer is the result of `ClassMatch`.", "integer: 1 when the case passes, else 0."),
    errs=[("IV", "abs or rel", "The tolerance has a limit that is NaN, infinite or below 0. Fix the tolerance."), ("IV", "expected", "The tolerance has only a relative limit and `expected` is 0. Add an absolute limit.")],
    method="It compares the ULP distance with `n`, or the error with `abs + rel * |expected|`.",
    ge='tol, err := verify.NewAbsRel(1e-9, 1e-9)\nif err != nil {\n\tlog.Fatal(err)\n}\nok, err := verify.Check(tol, 1.0, 1.0000000001)\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("pass = %t\\n", ok)',
    pe='my $tolerance = { kind => 0, abs => 1e-9, rel => 1e-9 };\nprintf "pass = %s\\n", check( $tolerance, 1.0, 1.0000000001 ) ? \'true\' : \'false\';')
add(key="first_passing", go="FirstPassing", gocall="func FirstPassing[T Float](tiers []Tolerance[T], expected, got T) (index int, found bool, err error)", pl="first_passing", plcall="first_passing(\\@tiers, $expected, $got)",
    inputs=[("tiers", "`[]Tolerance[T]`", "array ref", "-", "tolerances from strict to loose", "not empty"), ("expected", FL, "number", "input units", "the right value", "any value"), ("got", FL, "number", "input units", "the value to check", "any value")],
    res=("`index` (`int`, the first tier is 0) and `found` (`bool`; `false` when no tier passes).", "tier index (the first tier is 0), or `undef` when no tier passes."),
    errs=[("IV", "tiers", "The list is empty. Give at least one tier."), ("IV", "abs, rel or expected", "A tier fails in `Check`. The first such error is returned at once. Fix that tier.")],
    method="It calls `Check` for each tier in order and stops at the first pass.",
    ge='tiers := []verify.Tolerance[float64]{verify.NewUlps[float64](0), verify.NewUlps[float64](4)}\nindex, found, err := verify.FirstPassing(tiers, 1.0, 1.0000000000000007)\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("first passing tier = %d, found = %t\\n", index, found)',
    pe='my @tiers = ( { kind => 1, ulps => 0 }, { kind => 1, ulps => 4 } );\nmy $index = first_passing( \\@tiers, 1.0, 1.0000000000000007 );\nprintf "first passing tier = %d, found = %s\\n", $index, defined $index ? \'true\' : \'false\';')
add(key="min_abs", go="MinAbs", gocall="func MinAbs[T Float](expected, got T) (T, error)", pl="min_abs", plcall="min_abs($expected, $got)",
    plain="Tells you the smallest absolute limit that accepts a result. It is the same as the absolute error.",
    inputs=[("expected", FL, "number", "input units", "the right value", "finite"), ("got", FL, "number", "input units", "the value to check", "finite")],
    res=("`T`, in input units: the smallest `abs` limit for which `Check` passes.", "number, in input units."),
    errs=[("IV", "expected or got", "The value is NaN or infinite. Give a finite value."), ("NV", "", "The error is too large for the type.")],
    method="It calls `AbsError`.",
    ge='v, err := verify.MinAbs(1.0, 1.25)\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("min_abs = %.10g\\n", v)',
    pe='printf "min_abs = %.10g\\n", min_abs( 1.0, 1.25 );')
add(key="min_rel", go="MinRel", gocall="func MinRel[T Float](expected, got T) (T, error)", pl="min_rel", plcall="min_rel($expected, $got)",
    plain="Tells you the smallest relative limit that accepts a result. It is the same as the relative error.",
    inputs=[("expected", FL, "number", "input units", "the right value", "finite"), ("got", FL, "number", "input units", "the value to check", "finite")],
    res=("`T`, no unit: the smallest `rel` limit for which `Check` passes.", "number, no unit."),
    errs=[("IV", "expected or got", "A value is NaN or infinite. Give a finite value."), ("NV", "", "The result is too large for the type.")],
    method="It calls `RelError` for a non-zero `expected`.",
    ge='v, err := verify.MinRel(2.0, 2.5)\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("min_rel = %.10g\\n", v)',
    pe='printf "min_rel = %.10g\\n", min_rel( 2.0, 2.5 );')
for nm, key, plainx, a, w, mth in [
        ("L2Norm", "l2_norm", None, "3, 4", "the square root of the sum of the squares", "It sums the squares, then takes the square root."),
        ("L1Norm", "l1_norm", "Tells you the size of a list of numbers as the sum of the absolute values.", "3, -4", "the sum of the absolute values", "It sums the absolute values.")]:
    add(key=key, go=nm, gocall=f"func {nm}[T Float](x []T) (T, error)", pl=key, plcall=f"{key}(\\@x)", plain=plainx,
        inputs=[("x", FV, "array ref", "input units", "the list of values", "finite, not empty")],
        res=("`T`, in input units: " + w + " of the values.", "number, in input units."),
        errs=[("IV", "x", "The list is empty, or a value is NaN or infinite. Give a finite, non-empty list."), ("NV", "", "The norm is too large for the type.")],
        method=mth,
        ge=f'v, err := verify.{nm}([]float64{{{a}}})\nif err != nil {{\n\tlog.Fatal(err)\n}}\nfmt.Printf("{key} = %.10g\\n", v)',
        pe=f'printf "{key} = %.10g\\n", {key}( [ {a} ] );')
for nm, key, e, g, w, mth, plainx in [
        ("RelL2Error", "rel_l2_error", "3, 4", "3, 4.5", "the l2 norm of `got - expected` divided by the l2 norm of `expected`", "It takes the l2 norm of the difference and divides by the l2 norm of `expected`.", None),
        ("RelL1Error", "rel_l1_error", "2, 2", "2, 2.5", "the l1 norm of `got - expected` divided by the l1 norm of `expected`", "It takes the l1 norm of the difference and divides by the l1 norm of `expected`.",
         "Tells you the error of a list of results as a share of the size of the right list, using the sum of the absolute values."),
        ("RelMaxError", "rel_max_error", "1, 2", "1, 2.5", "the largest `|got_i - expected_i|` divided by the largest `|expected_i|`", "It divides the largest difference by the largest expected magnitude.", None)]:
    add(key=key, go=nm, gocall=f"func {nm}[T Float](expected, got []T) (T, error)", pl=key, plcall=f"{key}(\\@expected, \\@got)", plain=plainx,
        inputs=[("expected", FV, "array ref", "input units", "the right values", "finite, not empty, not all 0"), ("got", FV, "array ref", "input units", "the values to check", "finite; same length as `expected`")],
        res=("`T`, no unit: " + w + ".", "number, no unit."),
        errs=[("IV", "expected or got", "`expected` is empty, not finite or all 0, or `got` has another length or is not finite. Fix the lists."), ("NV", "", "A norm or the quotient is too large for the type.")],
        method=mth,
        ge=f'v, err := verify.{nm}([]float64{{{e}}}, []float64{{{g}}})\nif err != nil {{\n\tlog.Fatal(err)\n}}\nfmt.Printf("{key} = %.10g\\n", v)',
        pe=f'printf "{key} = %.10g\\n", {key}( [ {e} ], [ {g} ] );')
add(key="max_abs_error", go="MaxAbsError", gocall="func MaxAbsError[T Float](expected, got []T) (worst T, at int, err error)", pl="max_abs_error", plcall="max_abs_error(\\@expected, \\@got)",
    inputs=[("expected", FV, "array ref", "input units", "the right values", "finite, not empty; may all be 0"), ("got", FV, "array ref", "input units", "the values to check", "finite; same length as `expected`")],
    res=("`worst` (`T`, in input units: the largest `|got_i - expected_i|`) and `at` (`int`, zero-based index of its first place).", "hash ref: `value` (input units) and `index` (zero-based)."),
    errs=[("IV", "expected or got", "`expected` is empty or not finite, or `got` has another length or is not finite. Fix the lists."), ("NV", "", "A difference is too large for the type.")],
    method="It scans the pairs and keeps the largest difference.",
    ge='worst, at, err := verify.MaxAbsError([]float64{1, 2, 3}, []float64{1, 2.5, 3})\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("max_abs_error = %.10g at %d\\n", worst, at)',
    pe='my $r = max_abs_error( [ 1, 2, 3 ], [ 1, 2.5, 3 ] );\nprintf "max_abs_error = %.10g at %d\\n", $r->{value}, $r->{index};')
add(key="max_ulp_distance", go="MaxUlpDistance", gocall="func MaxUlpDistance[T Float](expected, got []T) (worst uint64, at int, err error)", pl="max_ulp_distance", plcall="max_ulp_distance(\\@expected, \\@got)",
    plain="Tells you the largest ULP distance in a list of results, and where it is.",
    inputs=[("expected", FV, "array ref", "input units", "the right values", "same length as `got`"), ("got", FV, "array ref", "input units", "the values to check", "same length as `expected`")],
    res=("`worst` (`uint64`, ULP steps) and `at` (`int`, zero-based index of its first place).", "hash ref: `value` (ULP steps) and `index` (zero-based)."),
    errs=[("IV", "expected or got", "The lists have different lengths, or a pair has no ULP distance (for example a NaN). Fix the lists.")],
    method="It calls `UlpDistance` on each pair and keeps the largest.",
    ge='worst, at, err := verify.MaxUlpDistance([]float64{1, 2, 3}, []float64{1, math.Nextafter(2, 3), 3})\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("max_ulp_distance = %d at %d\\n", worst, at)',
    pe='my $r = max_ulp_distance( [ 1, 2, 3 ], [ 1, 2.0000000000000004, 3 ] );\nprintf "max_ulp_distance = %d at %d\\n", $r->{value}, $r->{index};')
add(key="x_bin", go="NewXBin", gocall="func NewXBin(axis Axis, bins int, x float64) (XBin, error)", pl=None,
    inputs=[("axis", "`Axis`", "-", "input units", "the scale of the input values", "from `NewLinearAxis` or `NewLog10Axis`; `lo` and `hi` finite, `hi` above `lo`; for log10, `lo` above 0"),
            ("bins", "`int`", "-", "bins", "the number of groups", "1 to 65536"), ("x", "`float64`", "-", "input units", "the input value", "any value")],
    res=("`XBin`: `Kind` is `XBinBin` (with `Index` from 0 to `bins - 1`), `XBinUnder` (below `lo`), `XBinOver` (above `hi`) or `XBinNan`. The value `hi` goes in the last bin.", ""),
    errs=[("IV", "lo, hi or bins", "A value is outside its range. Fix the axis or the number of bins.")],
    method="It maps `x` to an equal-width bin on the linear or log10 scale.",
    ge='bin, err := verify.NewXBin(verify.NewLinearAxis(0, 10), 5, 7.5)\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("in a bin = %t, index = %d\\n", bin.Kind == verify.XBinBin, bin.Index)')
add(key="error_bin", go="ErrorBin", gocall="func ErrorBin(bins int, ulps *uint64) (int, error)", pl=None,
    inputs=[("bins", "`int`", "-", "bins", "the number of error groups", "3 to 66"), ("ulps", "`*uint64`", "-", "ULP steps", "the ULP distance, or `nil` when there is none", "any")],
    res=("`int`, the group number from 0 to `bins - 1`. A distance of 0 goes in group 0, 1 in group 1, 2 or 3 in group 2, and so on. Large distances go in group `bins - 2`. `nil` goes in group `bins - 1`.", ""),
    errs=[("IV", "bins", "`bins` is below 3 or above 66. Use a value from 3 to 66.")],
    method="It uses the base-2 logarithm of the distance as the group number.",
    ge='ulps := uint64(3)\nbin, err := verify.ErrorBin(8, &ulps)\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("error bin = %d\\n", bin)')
add(key="NewHistogram", ref="Histogram::new", go="NewHistogram", gocall="func NewHistogram[T Float](axis Axis, xBins, yBins int) (*Histogram[T], error)", pl=None,
    inputs=[("axis", "`Axis`", "-", "input units", "the scale of the input values", "the rules of `NewXBin`"), ("xBins", "`int`", "-", "bins", "the number of input bins", "1 to 65536"), ("yBins", "`int`", "-", "bins", "the number of error bins", "3 to 66")],
    res=("`*Histogram[T]` with all counts at 0. Its methods are `Add`, `Axis`, `Cell`, `Under`, `Over` and `Nan`.", ""),
    errs=[("IV", "lo, hi, xBins or yBins", "A value is outside its range. Fix the axis or a size.")],
    method="It checks the axis and the sizes and makes a zero grid.",
    ge='h, err := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)\nif err != nil {\n\tlog.Fatal(err)\n}\nulps := uint64(1)\nh.Add(3.0, &ulps)\nfmt.Printf("cell(1, 1) = %d, under = %d\\n", h.Cell(1, 1), h.Under())')
add(key="merge_histograms", go="MergeHistograms", gocall="func MergeHistograms[T Float](into, from *Histogram[T]) error", pl=None,
    plain="Adds the counts of one histogram to another histogram of the same shape.",
    inputs=[("into", "`*Histogram[T]`", "-", "cases", "the histogram that receives the counts", "same axis and sizes as `from`"), ("from", "`*Histogram[T]`", "-", "cases", "the histogram to add", "same axis and sizes as `into`")],
    res=("none. `into` holds the sum of the counts.", ""),
    errs=[("IV", "axis or sizes", "The two histograms have a different axis or different sizes. Make them with the same arguments.")],
    method="It adds each count of `from` to the same count of `into`.",
    ge='a, _ := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)\nb, _ := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)\nzero := uint64(0)\na.Add(1.0, &zero)\nb.Add(9.0, &zero)\nif err := verify.MergeHistograms(a, b); err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("total = %d\\n", verify.HistogramTotal(a))')
add(key="histogram_total", go="HistogramTotal", gocall="func HistogramTotal[T Float](h *Histogram[T]) uint64", pl=None,
    plain="Tells you how many cases a histogram holds, with the cases below, above and not a number.",
    inputs=[("h", "`*Histogram[T]`", "-", "cases", "the histogram", "not nil")],
    res=("`uint64`: the sum of all cells and of the under, over and NaN counts.", ""),
    errs=[], method="It adds all counts.",
    ge='h, _ := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)\nzero := uint64(0)\nh.Add(1.0, &zero)\nh.Add(20.0, &zero)\nfmt.Printf("total = %d\\n", verify.HistogramTotal(h))')
add(key="error_quantile", go="ErrorQuantile", gocall="func ErrorQuantile[T Float](h *Histogram[T], num, den uint64) (bin int, ok bool, err error)", pl=None,
    plain="Tells you the error bin that holds a given share of the cases. For example, the bin of the median.",
    inputs=[("h", "`*Histogram[T]`", "-", "cases", "the histogram", "not nil"), ("num", "`uint64`", "-", "none", "the numerator of the share", "`num` not above `den`"), ("den", "`uint64`", "-", "none", "the denominator of the share", "above 0")],
    res=("`bin` (`int`, zero-based error bin) and `ok` (`bool`, `false` when the histogram has no cases).", ""),
    errs=[("IV", "num or den", "The share is not between 0 and 1. Give `den` above 0 and `num` not above `den`.")],
    method="It walks the error bins in order until their sum reaches the share.",
    ge='h, _ := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)\nfor _, n := range []uint64{0, 0, 1, 3} {\n\tu := n\n\th.Add(1.0, &u)\n}\nbin, ok, err := verify.ErrorQuantile(h, 1, 2)\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("median error bin = %d, ok = %t\\n", bin, ok)')
add(key="NewScore", ref="Score::new", go="NewScore", gocall="func NewScore[T Float](tiers []Tolerance[T], histogram *Histogram[T]) (*Score[T], error)", pl=None,
    inputs=[("tiers", "`[]Tolerance[T]`", "-", "-", "tolerances from strict to loose", "at least one; finite limits of 0 or more"), ("histogram", "`*Histogram[T]`", "-", "-", "the histogram that the score fills", "not nil")],
    res=("`*Score[T]`. Its methods are `Add`, `Cases`, `Passed`, `Failed`, `ClassMismatches`, `Unscored`, `MaxUlps`, `MaxAbs`, `Tiers` and `Histogram`.", ""),
    errs=[("IV", "tiers", "The list is empty or a tolerance is not valid. Fix the tiers.")],
    method="It checks the tiers and stores them with the histogram.",
    ge='h, _ := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)\nscore, err := verify.NewScore([]verify.Tolerance[float64]{verify.NewUlps[float64](0)}, h)\nif err != nil {\n\tlog.Fatal(err)\n}\nscore.Add(0, 1.0, 1.0, 1.0)\nfmt.Printf("cases = %d, passed = %d\\n", score.Cases(), score.Passed(0))')
SC = ('h, _ := verify.NewHistogram[float64](verify.NewLinearAxis(0, 10), 5, 4)\n'
      'tiers := []verify.Tolerance[float64]{verify.NewUlps[float64](0), verify.NewUlps[float64](2)}\n'
      'score, _ := verify.NewScore(tiers, h)\nscore.Add(0, 1.0, 1.0, 1.0)\n'
      'score.Add(1, 2.0, 2.0, math.Nextafter(2.0, 3.0))\nvar buf bytes.Buffer\n')
PS = ('my $score = {\n    tiers => [ { kind => 1, ulps => 0 }, { kind => 1, ulps => 2 }, { kind => 1, ulps => 2 } ],\n'
      '    axis  => 0, lo => 0, hi => 10,\n    cases => [\n        { index => 0, input => 1.0, expected => 1.0, got => 1.0 },\n'
      '        { index => 1, input => 2.0, expected => 2.0, got => 2.0000000000000004 },\n    ],\n};\nmy $text = q{};\n')
add(key="write_summary", go="WriteSummary", gocall="func WriteSummary[T Float](w io.Writer, score *Score[T]) error", pl="write_summary", plcall="write_summary($writer, $score)",
    inputs=[("w", "`io.Writer`", "code ref", "-", "where to write the text", "a Perl writer receives byte chunks"), ("score", "`*Score[T]`", "hash ref", "-", "the score to write", "in Perl: `tiers` (three tolerances), `axis`, `lo`, `hi` and `cases`")],
    res=("none. One line of text goes to `w`: the counts, the worst errors and the histogram, with `;` between the parts.", "integer: the number of bytes written."),
    errs=[("IO", "", "The writer gave an error. Go returns that error as the writer gave it, not as one of the four kinds. In Perl it is an `Io` error."), ("IV", "score", "The score is not valid. Fix its fields.")],
    method="It writes each count in a fixed order.",
    ge=SC + 'if err := verify.WriteSummary(&buf, score); err != nil {\n\tlog.Fatal(err)\n}\nfmt.Println(buf.String())',
    pe=PS + 'write_summary( sub { $text .= $_[0] }, $score );\nprint +( split /;/, $text )[0], "\\n";')
add(key="write_markdown", go="WriteMarkdown", gocall="func WriteMarkdown[T Float](w io.Writer, title string, score *Score[T]) error", pl="write_markdown", plcall="write_markdown($writer, $title, $score)",
    inputs=[("w", "`io.Writer`", "code ref", "-", "where to write the text", "a Perl writer receives byte chunks"), ("title", "`string`", "string", "-", "the name of the table", "any text"), ("score", "`*Score[T]`", "hash ref", "-", "the score to write", "as for `write_summary`")],
    res=("none. A Markdown table goes to `w`.", "integer: the number of bytes written."),
    errs=[("IO", "", "The writer gave an error. Go returns that error as the writer gave it. In Perl it is an `Io` error."), ("IV", "score", "The score is not valid. Fix its fields.")],
    method="It writes one table row for each measure.",
    ge=SC + 'if err := verify.WriteMarkdown(&buf, "demo", score); err != nil {\n\tlog.Fatal(err)\n}\nfmt.Println(buf.String())',
    pe=PS + 'write_markdown( sub { $text .= $_[0] }, \'demo\', $score );\nprint +( split /\\n/, $text )[0], "\\n";')
add(key="parse_table", go="ParseTable", gocall="func ParseTable[T Float](text string) (Table[T], error)", pl="parse_table", plcall="parse_table($text)",
    inputs=[("text", "`string`", "string", "-", "the text of the table", "`#` lines at the top are the header; then one line of column names (not empty, not repeated); then records with tab-separated fields")],
    res=("`Table[T]` with `HeaderLines`, `Header`, `ColumnCount`, `Column`, `ColumnName`, `RecordCount` and `Records`.", "hash ref: `columns`, `header` and `records`."),
    errs=[("FM", "line", "A line has a wrong form: no column line, an empty or repeated column name, or a record with the wrong number of fields. Fix the text at that line.")],
    method="It reads the text line by line and checks each line.",
    ge='table, err := verify.ParseTable[float64]("# demo\\nx\\ty\\n1\\t2\\n3\\t4\\n")\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("columns = %d, records = %d\\n", table.ColumnCount(), table.RecordCount())',
    pe='my $table = parse_table("# demo\\nx\\ty\\n1\\t2\\n3\\t4\\n");\nprintf "columns = %d, records = %d\\n", scalar @{ $table->{columns} }, scalar @{ $table->{records} };')
add(key="read_file", go="ReadFile", gocall="func ReadFile(path string) (string, error)", pl="read_file", plcall="read_file($path)",
    inputs=[("path", "`string`", "string", "-", "the path of the file", "UTF-8 text")],
    res=("`string`, the file text.", "the file bytes, as a string."),
    errs=[("IO", "", "The file is missing, unreadable or not UTF-8. Check the path and the file.")],
    method="It reads the whole file and checks that it is UTF-8.",
    ge='f, err := os.CreateTemp("", "demo-*.tsv")\nif err != nil {\n\tlog.Fatal(err)\n}\ndefer os.Remove(f.Name())\n_, _ = f.WriteString("x\\n1\\n")\n_ = f.Close()\ntext, err := verify.ReadFile(f.Name())\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("%d bytes\\n", len(text))',
    pe='use File::Temp qw(tempfile);\nmy ( $fh, $path ) = tempfile( UNLINK => 1 );\nprint {$fh} "x\\n1\\n";\nclose $fh;\nprintf "%d bytes\\n", length read_file($path);')
for nm, key, w in [("ParseF64", "parse_f64", "float64"), ("ParseF32", "parse_f32", "float32")]:
    add(key=key, go=nm, gocall=f"func {nm}(text string) ({w}, error)", pl=key, plcall=f"{key}($text)",
        inputs=[("text", "`string`", "string", "-", "a number in the usual form", "for example `1.5`, `-2e10`, `inf` or `nan`; upper and lower case are allowed")],
        res=(f"`{w}`: the nearest {w} to the number. A number that is too large gives infinity.", "number: the nearest float to the number."),
        errs=[("IV", "text", "The text is not a number. Fix the text.")],
        method=f"It uses the number reader of the Go standard library for {w}.",
        ge=f'v, err := verify.{nm}("2.5")\nif err != nil {{\n\tlog.Fatal(err)\n}}\nfmt.Printf("{key} = %.10g\\n", v)',
        pe=f'printf "{key} = %.10g\\n", {key}(\'2.5\');')
add(key="parse_expect", go="ParseExpect", gocall="func ParseExpect(text string) (Expect, error)", pl=None,
    inputs=[("text", "`string`", "-", "-", "the expectation token", "`-`, `NoValue`, `Io`, `InvalidInput:<name>` or `Format:<line>`")],
    res=("`Expect` with `Kind`, `Name` and `Line`. The kind is `ExpectValue`, `ExpectNoValue`, `ExpectInvalidInput`, `ExpectFormat` or `ExpectIo`.", ""),
    errs=[("IV", "text", "The text is none of the forms. Use one of the forms.")],
    method="It compares the text with each form.",
    ge='e, err := verify.ParseExpect("Format:12")\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("format = %t, line = %d\\n", e.Kind == verify.ExpectFormat, e.Line)')
add(key="list", go="NewList", gocall="func NewList(text string, separator rune) (List, error)", pl=None,
    inputs=[("text", "`string`", "-", "-", "the items with a separator between them", "`-` is the empty list; no empty item"), ("separator", "`rune`", "-", "-", "the separator character", "`,` or `;`")],
    res=("`List`. Call `Next` to get each item as a `string` and a `bool` that is `false` at the end.", ""),
    errs=[("IV", "separator or text", "The separator is not `,` or `;`, or an item is empty. Fix the argument.")],
    method="It splits the text at the separator.",
    ge='list, err := verify.NewList("a,b,c", \',\')\nif err != nil {\n\tlog.Fatal(err)\n}\nfor item, ok := list.Next(); ok; item, ok = list.Next() {\n\tfmt.Println(item)\n}')
add(key="write_repr_f64", go="WriteReprF64", gocall="func WriteReprF64(w io.Writer, x float64) error", pl=None,
    inputs=[("w", "`io.Writer`", "-", "-", "where to write the text", "any writer"), ("x", "`float64`", "-", "input units", "the number to write", "any value")],
    res=("none. The text goes to `w`, in the form of Python `repr`, for example `0.1`, `100.0`, `1e-05`, `nan` or `-inf`.", ""),
    errs=[("IO", "", "The writer gave an error. Go returns it as the writer gave it.")],
    method="It takes the shortest digits that give `x` back and sets the decimal point.",
    ge='var buf bytes.Buffer\nif err := verify.WriteReprF64(&buf, 1e-5); err != nil {\n\tlog.Fatal(err)\n}\nfmt.Println(buf.String())')
add(key="write_repr_f32", go="WriteReprF32", gocall="func WriteReprF32(w io.Writer, x float32) error", pl=None,
    plain="Writes a single-precision number as the shortest text that gives the same number back.",
    inputs=[("w", "`io.Writer`", "-", "-", "where to write the text", "any writer"), ("x", "`float32`", "-", "input units", "the number to write", "any value")],
    res=("none. The text goes to `w`, in the form of Python `repr` for a single-precision number.", ""),
    errs=[("IO", "", "The writer gave an error. Go returns it as the writer gave it.")],
    method="It takes the shortest digits that give `x` back as a `float32`.",
    ge='var buf bytes.Buffer\nif err := verify.WriteReprF32(&buf, 0.1); err != nil {\n\tlog.Fatal(err)\n}\nfmt.Println(buf.String())')
add(key="growth_fit", go="GrowthFit", gocall="func GrowthFit[T Float](sizes, errors []T) (slope, intercept T, err error)", pl="growth_fit", plcall="growth_fit(\\@sizes, \\@errors)",
    plain="Fits a line to the error of a function against the size of the problem, on a log scale. The slope tells you how fast the error grows.",
    inputs=[("sizes", FV, "array ref", "problem size", "the sizes of the problems", "finite, above 0; same length as `errors`"), ("errors", FV, "array ref", "input units", "the measured errors", "finite, above 0")],
    res=("`slope` and `intercept` (`T`, no unit): the fit in log2 space.", "hash ref: `exponent` (the slope) and `intercept`."),
    errs=[("IV", "sizes or errors", "A list is too short, has another length, or has a value that is not finite or not above 0. Fix the lists."), ("NV", "", "The fit is not finite.")],
    method="It makes a least-squares line through the points (log2 size, log2 error).",
    ge='slope, intercept, err := verify.GrowthFit([]float64{1, 2, 4, 8}, []float64{2, 4, 8, 16})\nif err != nil {\n\tlog.Fatal(err)\n}\nfmt.Printf("slope = %.6g, intercept = %.6g\\n", slope, intercept)',
    pe='my $fit = growth_fit( [ 1, 2, 4, 8 ], [ 2, 4, 8, 16 ] );\nprintf "slope = %.6g, intercept = %.6g\\n", $fit->{exponent}, $fit->{intercept};')
