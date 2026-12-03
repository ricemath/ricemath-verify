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
		m = max(m, abs(x))
	}
	return m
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
	if err := checkVector("x", v); err != nil {
		return 0, err
	}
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

// L2Norm returns m*sqrt(sum((abs(x[i])/m)^2)) in input units, rounded in T.
// InvalidInputError names empty/nonfinite x; NoValueError means a nonfinite norm.
func L2Norm[T Float](x []T) (T, error) { return vectorNorm(x, 2) }

// L1Norm sums abs(x[i]) in T and index order, in input units.
// InvalidInputError names empty/nonfinite x; NoValueError means a nonfinite sum.
func L1Norm[T Float](x []T) (T, error) { return vectorNorm(x, 1) }

func vectorRelative[T Float](expected, got []T, kind int) (T, error) {
	if err := checkVectorPair(expected, got); err != nil {
		return 0, err
	}
	if vectorMax(expected) == 0 {
		return 0, &InvalidInputError{Name: "expected", Reason: "must not be all 0 for a relative error"}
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

func vectorWorst[T Float, V Float | uint64](expected, got []T, distance func(T, T) (V, error)) (V, int, error) {
	var best V
	index := 0
	if err := checkVectorPair(expected, got); err != nil {
		return best, 0, err
	}
	for i, e := range expected {
		d, err := distance(e, got[i])
		if err != nil {
			return 0, 0, err
		}
		if d > best {
			best, index = d, i
		}
	}
	return best, index, nil
}

// MaxAbsError returns max(abs(got-expected)) in input units and its first index.
// InvalidInputError checks expected empty/nonfinite, then got length/nonfinite; NoValueError means a nonfinite difference rounded in T.
func MaxAbsError[T Float](expected, got []T) (T, int, error) {
	return vectorWorst(expected, got, AbsError[T])
}

// MaxUlpDistance returns the largest ULP step count and its first index; signed zeros coincide.
// InvalidInputError checks expected empty/nonfinite, then got length/nonfinite; NoValueError means no finite distance.
func MaxUlpDistance[T Float](expected, got []T) (uint64, int, error) {
	return vectorWorst(expected, got, vectorUlp[T])
}

func vectorUlp[T Float](e, g T) (uint64, error) {
	d, ok := UlpDistance(e, g)
	if !ok {
		return 0, &NoValueError{Reason: "finite pair has no ULP distance"}
	}
	return d, nil
}
