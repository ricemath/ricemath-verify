package verify

import "math"

// UlpError returns |float64(got)-oracle|/u, in ULPs of T at |oracle|.
// Subtraction rounds once in f64; u is an exact power of two.
// InvalidInputError checks oracle (finite, within T's range), then got (finite).
// NoValueError means the subtraction or division overflowed.
func UlpError[T Float](oracle float64, got T) (float64, error) {
	u, err := checkedSpacing(oracle, got)
	if err != nil {
		return 0, err
	}
	return finiteValue(math.Abs(toF64(got)-oracle) / u)
}

// SignedUlpError returns (float64(got)-oracle)/u, in signed ULPs of T at |oracle|.
// InvalidInputError checks oracle (finite, within T's range), then got (finite).
// NoValueError means the f64 subtraction or division overflowed.
func SignedUlpError[T Float](oracle float64, got T) (float64, error) {
	u, err := checkedSpacing(oracle, got)
	if err != nil {
		return 0, err
	}
	return finiteValue((toF64(got) - oracle) / u)
}

// MaxUlpError returns max(UlpError(oracle[i],got[i])) in ULPs, with its first index.
// InvalidInputError checks empty oracle then mismatched got length.
// Entry errors propagate in index order; the first maximum wins ties.
func MaxUlpError[T Float](oracle []float64, got []T) (float64, int, error) {
	if len(oracle) == 0 {
		return 0, 0, &InvalidInputError{Name: "oracle", Reason: "must not be empty"}
	}
	if len(got) != len(oracle) {
		return 0, 0, &InvalidInputError{Name: "got", Reason: "length must equal the length of oracle"}
	}
	best, index := 0., 0
	for i, o := range oracle {
		e, err := UlpError(o, got[i])
		if err != nil {
			return 0, 0, err
		}
		if i == 0 || e > best {
			best, index = e, i
		}
	}
	return best, index, nil
}

func checkedSpacing[T Float](oracle float64, got T) (float64, error) {
	if !isFinite(oracle) {
		return 0, &InvalidInputError{Name: "oracle", Reason: "must be finite"}
	}
	maximum, emin, precision := math.MaxFloat64, -1022, 53
	if is32[T]() {
		maximum, emin, precision = math.MaxFloat32, -126, 24
	}
	magnitude := math.Abs(oracle)
	if magnitude > maximum {
		return 0, &InvalidInputError{Name: "oracle", Reason: "magnitude must not exceed the maximum of the type"}
	}
	if !isFinite(got) {
		return 0, &InvalidInputError{Name: "got", Reason: "must be finite"}
	}
	exponent := emin
	if magnitude != 0 {
		_, e := math.Frexp(magnitude)
		exponent = max(e-1, emin)
	}
	return math.Ldexp(1, exponent-precision+1), nil
}
