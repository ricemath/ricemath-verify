package verify

// Class identifies one of nine IEEE classes; it has no unit and cannot error.
type Class int

// The nine IEEE classes are ordered from NaN through negative to positive values.
const (
	ClassNan          Class = iota // ClassNan is any NaN, regardless of payload or sign.
	ClassNegInfinite               // ClassNegInfinite is negative infinity.
	ClassNegNormal                 // ClassNegNormal is a negative normal value.
	ClassNegSubnormal              // ClassNegSubnormal is a negative subnormal value.
	ClassNegZero                   // ClassNegZero is negative zero.
	ClassPosZero                   // ClassPosZero is positive zero.
	ClassPosSubnormal              // ClassPosSubnormal is a positive subnormal value.
	ClassPosNormal                 // ClassPosNormal is a positive normal value.
	ClassPosInfinite               // ClassPosInfinite is positive infinity.
)

// String returns the unitless fixture class name, or "unknown" for an invalid Class.
func (c Class) String() string {
	names := [...]string{"nan", "-inf", "-normal", "-subnormal", "-zero", "+zero", "+subnormal", "+normal", "+inf"}
	if c < ClassNan || c > ClassPosInfinite {
		return "unknown"
	}
	return names[c]
}

// NewClass classifies x by sign, magnitude and finiteness; no unit or errors.
func NewClass[T Float](x T) Class {
	if isNan(x) {
		return ClassNan
	}
	neg, pos := ClassNegNormal, ClassPosNormal
	switch {
	case !isFinite(x):
		neg, pos = ClassNegInfinite, ClassPosInfinite
	case bits(abs(x)) == 0:
		neg, pos = ClassNegZero, ClassPosZero
	case abs(x) < minPositive[T]():
		neg, pos = ClassNegSubnormal, ClassPosSubnormal
	}
	if isSignNegative(x) {
		return neg
	}
	return pos
}

// ClassMatch requires NaN for NaN, identical bits for infinity or zero, and a
// finite got for finite nonzero expected. It has no unit and returns no errors.
func ClassMatch[T Float](expected, got T) bool {
	if isNan(expected) {
		return isNan(got)
	}
	if !isFinite(expected) || bits(abs(expected)) == 0 {
		return bits(expected) == bits(got)
	}
	return isFinite(got)
}

// AbsError returns |got-expected| rounded once, in input units. Nonfinite inputs
// give InvalidInputError (expected before got); overflow gives NoValueError.
func AbsError[T Float](expected, got T) (T, error) {
	if err := metricInputs(expected, got); err != nil {
		return 0, err
	}
	return finiteValue(abs(T(got - expected)))
}

// RelError returns dimensionless |got-expected|/|expected|, using halves when the
// difference overflows. InvalidInputError checks expected then got, then rejects
// zero expected. NoValueError means the result overflows its type.
func RelError[T Float](expected, got T) (T, error) {
	if err := metricInputs(expected, got); err != nil {
		return 0, err
	}
	if bits(abs(expected)) == 0 {
		return 0, &InvalidInputError{Name: "expected", Reason: "must not be 0 for a relative error; use abs_error"}
	}
	d := abs(T(got - expected))
	if isFinite(d) {
		return finiteValue(T(d / abs(expected)))
	}
	half := T(1) / T(2)
	return finiteValue(T(abs(T(T(got*half)-T(expected*half)))/abs(expected)) * T(2))
}

func metricInputs[T Float](expected, got T) error {
	for _, arg := range []struct {
		name  string
		value T
	}{{"expected", expected}, {"got", got}} {
		if !isFinite(arg.value) {
			return &InvalidInputError{Name: arg.name, Reason: "must be finite"}
		}
	}
	return nil
}

func finiteValue[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}
