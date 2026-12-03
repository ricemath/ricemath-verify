package verify

func checkVector[T Float](name string, v []T) error {
	if len(v) == 0 {
		return &InvalidInputError{Name: name, Reason: "must not be empty"}
	}
	return checkVectorFinite(name, v)
}

func checkVectorFinite[T Float](name string, v []T) error {
	for _, x := range v {
		if !isFinite(x) {
			return &InvalidInputError{Name: name, Reason: "must be finite"}
		}
	}
	return nil
}

func checkVectorPair[T Float](expected, got []T) error {
	if err := checkVector("expected", expected); err != nil {
		return err
	}
	if len(got) != len(expected) {
		return &InvalidInputError{Name: "got", Reason: "must have the length of expected"}
	}
	return checkVectorFinite("got", got)
}

func vectorMax[T Float](v []T) T {
	var m T
	for _, x := range v {
		if a := abs(x); a > m {
			m = a
		}
	}
	return m
}

func checkVectorRelative[T Float](expected, got []T) error {
	if err := checkVectorPair(expected, got); err != nil {
		return err
	}
	if vectorMax(expected) == 0 {
		return &InvalidInputError{Name: "expected", Reason: "must not be all 0 for a relative error"}
	}
	return nil
}

func vectorDifferences[T Float](expected, got []T) ([]T, error) {
	d := make([]T, len(expected))
	for i, e := range expected {
		v, err := finiteValue(T(got[i] - e))
		if err != nil {
			return nil, err
		}
		d[i] = v
	}
	return d, nil
}

func vectorScaledNorm[T Float](v []T) (T, error) {
	m := vectorMax(v)
	if m == 0 {
		return 0, nil
	}
	var s T
	for _, x := range v {
		q := abs(x) / m
		s = T(q*q) + s
	}
	return finiteValue(T(m * sqrt(s)))
}

func vectorSumAbs[T Float](v []T) (T, error) {
	var s T
	for _, x := range v {
		s += abs(x)
	}
	return finiteValue(s)
}

// L2Norm returns m*sqrt(sum((abs(x[i])/m)^2)), or zero for all zeros,
// in input units. InvalidInputError names x for empty/nonfinite inputs;
// NoValueError means the norm is nonfinite. Operations round in T, in index order.
func L2Norm[T Float](x []T) (T, error) {
	if err := checkVector("x", x); err != nil {
		return 0, err
	}
	return vectorScaledNorm(x)
}

// L1Norm sums abs(x[i]) in T and index order, in input units.
// InvalidInputError names x for empty/nonfinite inputs; NoValueError means
// the sum is nonfinite.
func L1Norm[T Float](x []T) (T, error) {
	if err := checkVector("x", x); err != nil {
		return 0, err
	}
	return vectorSumAbs(x)
}

func vectorRelative[T Float](expected, got []T, norm func([]T) (T, error)) (T, error) {
	if err := checkVectorRelative(expected, got); err != nil {
		return 0, err
	}
	d, err := vectorDifferences(expected, got)
	if err != nil {
		return 0, err
	}
	numerator, err := norm(d)
	if err != nil {
		return 0, err
	}
	denominator, err := norm(expected)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(numerator / denominator))
}

// RelL2Error returns the dimensionless L2Norm(got-expected)/L2Norm(expected).
// InvalidInputError checks expected empty/nonfinite, got length/nonfinite,
// then expected all-zero, in that order. NoValueError means a nonfinite
// difference, norm or quotient. Each operation rounds in T.
func RelL2Error[T Float](expected, got []T) (T, error) {
	return vectorRelative(expected, got, vectorScaledNorm[T])
}

// RelL1Error returns the dimensionless L1Norm(got-expected)/L1Norm(expected).
// InvalidInputError checks expected empty/nonfinite, got length/nonfinite,
// then expected all-zero, in that order. NoValueError means a nonfinite
// difference, sum or quotient. Each operation rounds in T and index order.
func RelL1Error[T Float](expected, got []T) (T, error) {
	return vectorRelative(expected, got, vectorSumAbs[T])
}

// RelMaxError returns max(abs(got-expected))/max(abs(expected)), dimensionless.
// InvalidInputError checks expected empty/nonfinite, got length/nonfinite,
// then expected all-zero, in that order. NoValueError means a nonfinite
// difference or quotient; differences and division round in T.
func RelMaxError[T Float](expected, got []T) (T, error) {
	if err := checkVectorRelative(expected, got); err != nil {
		return 0, err
	}
	d, err := vectorDifferences(expected, got)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(vectorMax(d) / vectorMax(expected)))
}

// MaxAbsError returns max(abs(got-expected)) in input units and its first index.
// InvalidInputError checks expected empty/nonfinite, then got length/nonfinite;
// NoValueError means a nonfinite difference. Each difference rounds once in T.
func MaxAbsError[T Float](expected, got []T) (T, int, error) {
	if err := checkVectorPair(expected, got); err != nil {
		return 0, 0, err
	}
	d, err := vectorDifferences(expected, got)
	if err != nil {
		return 0, 0, err
	}
	var best T
	index := 0
	for i, x := range d {
		if a := abs(x); a > best {
			best, index = a, i
		}
	}
	return best, index, nil
}

// MaxUlpDistance returns max(UlpDistance(expected[i],got[i])) in ULP steps
// and its first index; signed zeros coincide. InvalidInputError checks expected
// empty/nonfinite, then got length/nonfinite. NoValueError means no finite distance.
func MaxUlpDistance[T Float](expected, got []T) (uint64, int, error) {
	if err := checkVectorPair(expected, got); err != nil {
		return 0, 0, err
	}
	var best uint64
	index := 0
	for i, e := range expected {
		d, ok := UlpDistance(e, got[i])
		if !ok {
			return 0, 0, &NoValueError{Reason: "finite pair has no ULP distance"}
		}
		if d > best {
			best, index = d, i
		}
	}
	return best, index, nil
}
