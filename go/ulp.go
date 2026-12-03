package verify

// UlpDistance counts representable steps between a and b, joining signed zeros.
// It returns false for NaNs or unequal infinities; equal infinities give zero.
// The count is in ULP steps; there are no errors.
func UlpDistance[T Float](a, b T) (uint64, bool) {
	if isNan(a) || isNan(b) {
		return 0, false
	}
	if !isFinite(a) || !isFinite(b) {
		return 0, bits(a) == bits(b)
	}
	x, y := bits(abs(a)), bits(abs(b))
	if isSignNegative(a) != isSignNegative(b) {
		return x + y, true
	}
	if x < y {
		return y - x, true
	}
	return x - y, true
}

// UlpSize returns 2^(max(e,emin)-p+1), in input units, for the binade of |x|.
// Zero and subnormals use the smallest subnormal step; MAX has finite spacing.
// InvalidInputError names x when x is nonfinite.
func UlpSize[T Float](x T) (T, error) {
	if !isFinite(x) {
		return 0, &InvalidInputError{Name: "x", Reason: "must be finite"}
	}
	fraction := uint(52)
	if is32[T]() {
		fraction = 23
	}
	field := bits(abs(x)) >> fraction
	var b uint64
	switch {
	case field <= 1:
		b = 1
	case field > uint64(fraction):
		b = (field - uint64(fraction)) << fraction
	default:
		b = uint64(1) << (field - 1)
	}
	return fromBits[T](b), nil
}
