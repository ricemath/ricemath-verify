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

// vectorNorm accumulates absolute entries in index order: kind 1 is L1, 2 is L2, 0 is max.
func vectorNorm[T Float](v []T, kind int) (T, error) {
	m := vectorMax(v)
	if kind == 0 || m == 0 {
		return m, nil
	}
	var s T
	for _, x := range v {
		if kind == 1 {
			s += abs(x)
		} else {
			q := abs(x) / m
			s = T(q*q) + s
		}
	}
	if kind == 2 {
		s = T(m * sqrt(s))
	}
	return finiteValue(s)
}

func vectorInputNorm[T Float](x []T, kind int) (T, error) {
	if err := checkVector("x", x); err != nil {
		return 0, err
	}
	return vectorNorm(x, kind)
}

// L2Norm returns m*sqrt(sum((abs(x[i])/m)^2)) in input units, rounded in T.
// InvalidInputError names empty/nonfinite x; NoValueError means a nonfinite norm.
func L2Norm[T Float](x []T) (T, error) { return vectorInputNorm(x, 2) }

// L1Norm sums abs(x[i]) in T and index order, in input units.
// InvalidInputError names empty/nonfinite x; NoValueError means a nonfinite sum.
func L1Norm[T Float](x []T) (T, error) { return vectorInputNorm(x, 1) }

func vectorRelative[T Float](expected, got []T, kind int) (T, error) {
	if err := checkVectorRelative(expected, got); err != nil {
		return 0, err
	}
	d, err := vectorDifferences(expected, got)
	if err != nil {
		return 0, err
	}
	numerator, err := vectorNorm(d, kind)
	if err != nil {
		return 0, err
	}
	denominator, err := vectorNorm(expected, kind)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(numerator / denominator))
}

// RelL2Error returns dimensionless L2(got-expected)/L2(expected), rounded in T.
// InvalidInputError checks expected empty/nonfinite, got length/nonfinite, then zero expected; NoValueError means nonfinite arithmetic.
func RelL2Error[T Float](expected, got []T) (T, error) { return vectorRelative(expected, got, 2) }

// RelL1Error returns dimensionless L1(got-expected)/L1(expected), rounded in T and index order.
// InvalidInputError checks expected empty/nonfinite, got length/nonfinite, then zero expected; NoValueError means nonfinite arithmetic.
func RelL1Error[T Float](expected, got []T) (T, error) { return vectorRelative(expected, got, 1) }

// RelMaxError returns dimensionless max(abs(got-expected))/max(abs(expected)), rounded in T.
// InvalidInputError checks expected empty/nonfinite, got length/nonfinite, then zero expected; NoValueError means nonfinite arithmetic.
func RelMaxError[T Float](expected, got []T) (T, error) { return vectorRelative(expected, got, 0) }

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
