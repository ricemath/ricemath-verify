package verify

import (
	"errors"
	"math"
	"testing"
)

func TestClassReplaysEveryRow(t *testing.T) { metricReplays[float64](t); metricReplays[float32](t) }

func metricReplays[T Float](t *testing.T) {
	check := func(r replayReport, rows, errs, xs int) {
		t.Helper()
		t.Logf("%s: %+v", typeName[T](), r)
		if r.Rows != rows || r.ErrorRows != errs || r.XRows != xs || r.Worst > 2 {
			t.Errorf("unexpected report: %+v", r)
		}
	}
	check(replayUnary(t, "class", NewClass[T], func(c Class) string { return c.String() }), 68, 0, 68)
	check(replayBinary(t, "class_match", ClassMatch[T]), 794, 0, 794)
	check(replayPair(t, "abs_error", AbsError[T]), 173, 71, 102)
	xs := 86
	if is32[T]() {
		xs = 88
	}
	check(replayPairValues(t, "rel_error", RelError[T]), 133, 45, xs)
}

func TestAbsErrorIsSymmetricAndZeroForEqualValues(t *testing.T) {
	for _, p := range [][2]float64{{1, 3.5}, {-1e300, 1e300}, {math.SmallestNonzeroFloat64, -math.SmallestNonzeroFloat64}, {.1, .1}} {
		a, ae := AbsError(p[0], p[1])
		b, be := AbsError(p[1], p[0])
		if ae != nil || be != nil || a != b {
			t.Fatal(a, ae, b, be)
		}
	}
	a, err := AbsError(float32(.1), float32(.1))
	if err != nil || a != 0 {
		t.Fatal(a, err)
	}
	b, err := AbsError(0., math.Copysign(0, -1))
	if err != nil || math.Float64bits(b) != 0 {
		t.Fatal(b, err)
	}
}

func TestRelErrorDoesNotChangeUnderAPowerOfTwoScale(t *testing.T) {
	for _, p := range [][2]float64{{3, 3.3}, {-7.25, 1}, {1e-3, 1.1e-3}} {
		base, err := RelError(p[0], p[1])
		if err != nil {
			t.Fatal(err)
		}
		for _, power := range []int{-40, -3, 5, 60} {
			s := math.Ldexp(1, power)
			got, err := RelError(p[0]*s, p[1]*s)
			if err != nil || got != base {
				t.Fatal(p, power, got, err)
			}
		}
	}
}

func TestClassMatchRules(t *testing.T) {
	values := []float64{0, math.Copysign(0, -1), math.SmallestNonzeroFloat64, 1, -2, math.Inf(1), math.Inf(-1), math.NaN()}
	for _, e := range values {
		if !ClassMatch(e, e) {
			t.Fatal(e)
		}
		for _, g := range values {
			if isFinite(e) && e != 0 && isFinite(g) && !ClassMatch(e, g) {
				t.Fatal(e, g)
			}
		}
	}
	if ClassMatch(math.Copysign(0, -1), 0.) || ClassMatch(math.Inf(1), math.MaxFloat64) || ClassMatch(float32(2), float32(math.NaN())) {
		t.Fatal("class rules")
	}
	if NewClass(math.Float32frombits(0xffc00001)).String() != "nan" {
		t.Fatal("NaN payload")
	}
}

func TestNewClassEdges(t *testing.T) {
	if NewClass(math.Float64frombits(0x0010000000000000)) != ClassPosNormal || NewClass(-math.Float32frombits(0x007fffff)) != ClassNegSubnormal || NewClass(float32(math.Inf(-1))) != ClassNegInfinite || NewClass(math.Float64frombits(0x7ff0000000000001)) != ClassNan || ClassPosZero.String() != "+zero" || ClassNegInfinite.String() != "-inf" {
		t.Fatal("edge classes")
	}
}

func TestAbsErrorRelErrorOverflowPaths(t *testing.T) {
	v, err := RelError(math.MaxFloat64, -math.MaxFloat64)
	if err != nil || v != 2 {
		t.Fatal(v, err)
	}
	for _, f := range []func() (float64, error){func() (float64, error) { return RelError(1e-300, 1e300) }, func() (float64, error) { return AbsError(math.MaxFloat64, -math.MaxFloat64) }} {
		_, err := f()
		if !errors.Is(err, ErrNoValue) {
			t.Fatal(err)
		}
	}
	for _, p := range [][2]float64{{math.NaN(), math.Inf(1)}, {1, math.Inf(1)}, {0, math.Inf(1)}, {0, 1}} {
		_, err := RelError(p[0], p[1])
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) {
			t.Fatal(err)
		}
		want := "got"
		if math.IsNaN(p[0]) || p[1] == 1 {
			want = "expected"
		}
		if invalid.Name != want {
			t.Fatal(invalid)
		}
	}
	_, err = AbsError(float32(1), float32(math.Inf(1)))
	if token(err) != "InvalidInput:got" {
		t.Fatal(err)
	}
}
