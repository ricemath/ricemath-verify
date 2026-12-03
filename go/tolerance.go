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
// representable steps. Kind selects the active fields. Check validates bounds.
type Tolerance[T Float] struct {
	Kind     ToleranceKind
	Abs, Rel T
	Ulps     uint64
}

// NewAbsRel constructs abs + rel*|expected|. Abs has input units; rel is
// dimensionless. InvalidInputError names nonfinite or negative abs, then rel.
// Negative zero is accepted.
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

// Check returns a unitless verdict for |got-expected| <= abs + rel*|expected|,
// rounding each operation in T, or UlpDistance <= Ulps. Nonfinite inputs use
// ClassMatch after bound validation. IEEE overflow semantics are retained.
// InvalidInputError names bad abs, then rel, then zero expected for a relative-only
// bound. An unknown Kind is InvalidInputError with name tolerance.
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

// FirstPassing returns the zero-based index of the first passing tier and true,
// or false if none pass. No unit. InvalidInputError names tiers for an empty list;
// otherwise the first Check error is returned. Tiers after a pass are not checked.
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

func minimumInputs[T Float](expected, got T) error {
	for i, v := range []T{expected, got} {
		if !isFinite(v) {
			return &InvalidInputError{Name: []string{"expected", "got"}[i], Reason: "must be finite"}
		}
	}
	return nil
}

// MinAbs returns rounded |got-expected|, the smallest passing absolute bound in
// input units. Equal inputs give positive zero. InvalidInputError names nonfinite
// expected, then got; NoValueError reports difference overflow.
func MinAbs[T Float](expected, got T) (T, error) {
	if err := minimumInputs(expected, got); err != nil {
		return 0, err
	}
	return finiteValue(abs(T(got - expected)))
}

// MinRel returns the smallest dimensionless relative bound whose rounded product
// passes Check with zero absolute bound. It searches subnormal plateaus by bits.
// InvalidInputError names nonfinite expected, then got, then zero expected.
// NoValueError means difference overflow or no finite passing relative bound.
func MinRel[T Float](expected, got T) (T, error) {
	if err := minimumInputs(expected, got); err != nil {
		return 0, err
	}
	if expected == 0 {
		return 0, relativeZero()
	}
	d, err := finiteValue(abs(T(got - expected)))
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
