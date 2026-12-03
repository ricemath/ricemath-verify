package verify

import "math"

// ToleranceKind selects a dimensionless tolerance variant; it has no errors.
type ToleranceKind int

const (
	// ToleranceAbsRel selects |got-expected| <= abs + rel*|expected|.
	ToleranceAbsRel ToleranceKind = iota
	// ToleranceUlps selects a bound in representable ULP steps.
	ToleranceUlps
)

// Tolerance holds either Abs in input units and dimensionless Rel, or Ulps in
type Tolerance[T Float] struct {
	Kind     ToleranceKind
	Abs, Rel T
	Ulps     uint64
}

// NewAbsRel constructs abs + rel*|expected|; abs has input units, rel is unitless.
// InvalidInputError names nonfinite or negative abs, then rel; negative zero is valid.
func NewAbsRel[T Float](abs, rel T) (Tolerance[T], error) {
	for i, v := range []T{abs, rel} {
		if !isFinite(v) || v < 0 {
			return Tolerance[T]{}, &InvalidInputError{Name: []string{"abs", "rel"}[i], Reason: "must be finite and not below 0"}
		}
	}
	return Tolerance[T]{Kind: ToleranceAbsRel, Abs: abs, Rel: rel}, nil
}

// NewUlps constructs a bound in representable ULP steps; all uint64 values are accepted without errors.
func NewUlps[T Float](n uint64) Tolerance[T] { return Tolerance[T]{Kind: ToleranceUlps, Ulps: n} }

// Check returns |got-expected| <= abs + T(rel*|expected|), or UlpDistance <= Ulps.
// Verdicts are unitless. Bounds validate before ClassMatch for nonfinite inputs.
// InvalidInputError names abs, rel, unknown tolerance kind, or relative-only zero expected.
func Check[T Float](tolerance Tolerance[T], expected, got T) (bool, error) {
	switch tolerance.Kind {
	case ToleranceAbsRel:
		if _, err := NewAbsRel(tolerance.Abs, tolerance.Rel); err != nil {
			return false, err
		}
	case ToleranceUlps:
	default:
		return false, &InvalidInputError{Name: "tolerance", Reason: "unknown kind"}
	}
	if !isFinite(expected) || !isFinite(got) {
		return ClassMatch(expected, got), nil
	}
	if tolerance.Kind == ToleranceUlps {
		d, ok := UlpDistance(expected, got)
		return ok && d <= tolerance.Ulps, nil
	}
	if expected == 0 && tolerance.Abs == 0 && tolerance.Rel > 0 {
		return false, relativeZero()
	}
	return abs(T(got-expected)) <= tolerance.Abs+T(tolerance.Rel*abs(expected)), nil
}

// FirstPassing returns the first passing index and true, or false; no numeric unit.
// InvalidInputError names empty tiers; otherwise the first Check error returns.
func FirstPassing[T Float](tiers []Tolerance[T], expected, got T) (int, bool, error) {
	if len(tiers) == 0 {
		return 0, false, &InvalidInputError{Name: "tiers", Reason: "must not be empty"}
	}
	for i, tier := range tiers {
		pass, err := Check(tier, expected, got)
		if err != nil {
			return 0, false, err
		}
		if pass {
			return i, true, nil
		}
	}
	return 0, false, nil
}

func relativeZero() error {
	return &InvalidInputError{Name: "expected", Reason: "is 0 and the tolerance is relative only"}
}

// MinAbs returns rounded |got-expected| in input units, positive zero for equality.
// InvalidInputError names nonfinite expected then got; NoValueError means overflow.
func MinAbs[T Float](expected, got T) (T, error) { return AbsError(expected, got) }

// MinRel returns the smallest unitless relative bound passing the rounded product.
// InvalidInputError names nonfinite expected then got, then zero expected.
// NoValueError means difference overflow or no finite bound; bit search handles subnormals.
func MinRel[T Float](expected, got T) (T, error) {
	d, err := MinAbs(expected, got)
	if !isFinite(expected) || !isFinite(got) {
		return 0, err
	}
	if expected == 0 {
		return 0, relativeZero()
	}
	if err != nil {
		return 0, err
	}
	if d == 0 {
		return 0, nil
	}
	scale := abs(expected)
	r := d / scale
	if !isFinite(r) {
		r = fromBits[T](bits(fromF64[T](math.Inf(1))) - 1)
	}
	for T(r*scale) < d {
		r, err = finiteValue(fromBits[T](bits(r) + 1))
		if err != nil {
			return 0, err
		}
	}
	low, high := uint64(0), bits(r)
	for high-low > 1 {
		mid := low + (high-low)/2
		if T(fromBits[T](mid)*scale) < d {
			low = mid
		} else {
			high = mid
		}
	}
	r = fromBits[T](high)
	for r > 0 && T(fromBits[T](bits(r)-1)*scale) >= d {
		r = fromBits[T](bits(r) - 1)
	}
	return r, nil
}
