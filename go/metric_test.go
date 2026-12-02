package verify

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strconv"
	"strings"
	"testing"
)

func TestClassReplaysEveryRow(t *testing.T) { metricReplays[float64](t); metricReplays[float32](t) }
func metricReplays[T Float](t *testing.T) {
	check := func(r replayReport, rows, errs, xs int) {
		t.Logf("%s: %+v", typeName[T](), r)
		assertTest(t, r.Rows == rows && r.ErrorRows == errs && r.XRows == xs && r.Worst <= 2, r)
	}
	check(replayUnary(t, "class", NewClass[T]), 68, 0, 68)
	check(replayPair(t, "class_match", func(e, g T) (bool, error) { return ClassMatch(e, g), nil }, strconv.FormatBool), 794, 0, 794)
	check(replayPair(t, "abs_error", AbsError[T], hex[T]), 173, 71, 102)
	check(replayPairValues(t, "rel_error", RelError[T]), 133, 45, map[bool]int{false: 86, true: 88}[is32[T]()])
}

func TestAbsErrorIsSymmetricAndZeroForEqualValues(t *testing.T) {
	for _, p := range [][2]float64{{1, 3.5}, {-1e300, 1e300}, {math.SmallestNonzeroFloat64, -math.SmallestNonzeroFloat64}, {.1, .1}} {
		assertTest(t, must(AbsError(p[0], p[1])) == must(AbsError(p[1], p[0])), p)
	}
	assertTest(t, must(AbsError(float32(.1), float32(.1))) == 0 && bits(must(AbsError(0., math.Copysign(0, -1)))) == 0, "equal values")
}

func TestRelErrorDoesNotChangeUnderAPowerOfTwoScale(t *testing.T) {
	for _, p := range [][2]float64{{3, 3.3}, {-7.25, 1}, {1e-3, 1.1e-3}} {
		base := must(RelError(p[0], p[1]))
		for _, power := range []int{-40, -3, 5, 60} {
			s := ldexp(1., power)
			assertTest(t, must(RelError(p[0]*s, p[1]*s)) == base, p, power)
		}
	}
}

func TestClassMatchRules(t *testing.T) {
	values := []float64{0, math.Copysign(0, -1), math.SmallestNonzeroFloat64, 1, -2, math.Inf(1), math.Inf(-1), math.NaN()}
	for _, e := range values {
		assertTest(t, ClassMatch(e, e), e)
		for _, g := range values {
			assertTest(t, !(isFinite(e) && e != 0 && isFinite(g) && !ClassMatch(e, g)), e, g)
		}
	}
	assertTest(t, !(ClassMatch(math.Copysign(0, -1), 0.) || ClassMatch(math.Inf(1), math.MaxFloat64) || ClassMatch(float32(2), float32(math.NaN()))), "class rules")
	assertTest(t, !(NewClass(math.Float32frombits(0xffc00001)).String() != "nan"), "NaN payload")
}

func TestNewClassEdges(t *testing.T) {
	assertTest(t, !(NewClass(math.Float64frombits(0x0010000000000000)) != ClassPosNormal || NewClass(-math.Float32frombits(0x007fffff)) != ClassNegSubnormal || NewClass(float32(math.Inf(-1))) != ClassNegInfinite || NewClass(math.Float64frombits(0x7ff0000000000001)) != ClassNan || ClassPosZero.String() != "+zero" || ClassNegInfinite.String() != "-inf"), "edge classes")
}

func TestAbsErrorRelErrorOverflowPaths(t *testing.T) {
	v, err := RelError(math.MaxFloat64, -math.MaxFloat64)
	assertTest(t, !(err != nil || v != 2), v, err)
	for _, f := range []func() (float64, error){func() (float64, error) { return RelError(1e-300, 1e300) }, func() (float64, error) { return AbsError(math.MaxFloat64, -math.MaxFloat64) }} {
		_, err := f()
		assertTest(t, errors.Is(err, ErrNoValue), err)
	}
	_, err = RelError(math.NaN(), 1.)
	assertTest(t, token(err) == "InvalidInput:expected", err)
	_, err = AbsError(float32(1), float32(math.Inf(1)))
	assertTest(t, token(err) == "InvalidInput:got", err)
}

func assertTest(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}

func TestReplayRejectsWrongResultsAndMissingRows(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		c := &replayCapture{}
		replayPair(c, "abs_error", func(e, g float64) (float64, error) { v, err := AbsError(e, g); return v * factor, err }, hex[float64])
		assertTest(t, len(c.messages) == 1 && strings.HasPrefix(c.messages[0], "failed rows"), c.messages)
	}
	c := &replayCapture{}
	replayExact(c, "absent", "f64", func(string) (string, error) { return "", nil })
	assertTest(t, len(c.messages) == 1, "missing rows accepted")
}

func TestReplayDecodersAndFloatHelpers(t *testing.T) {
	assertTest(t, unescape("a\\tb\\n\\\\\\r") == "a\tb\n\\\r", "escapes")
	assertTest(t, reflect.DeepEqual(tiers[float32]("absrel:"+hex(float32(0))+":"+hex(float32(1))+",ulps:4"), []replayTier[float32]{{Rel: 1}, {Ulps: 4, IsUlps: true}}), "tiers")
	assertTest(t, fmt.Sprint(axis("log10,"+hex(1.)+","+hex(2.))) == "true 1 2", "axis")
	assertTest(t, fmt.Sprint(cases[float64]("3:"+hex(1.)+":"+hex(0.)+":"+hex(math.Copysign(0, -1)))) == "[{3 1 0 -0}]", "cases")
	assertTest(t, len(cases[float32]("-")) == 0 && len(floats[float32]("-")) == 0, "empty lists")
	m, e := frexp(float32(-.375))
	assertTest(t, m == -.75 && e == -1 && sqrt(float32(2.25)) == 1.5 && bits(ldexp(float32(.5), -148)) == 1, "float32 helpers")
	assertTest(t, bits(fromBits[float32](0x13f800000)) == bits(float32(1)) && epsilon[float32]() == 0x1p-23 && epsilon[float64]() == 0x1p-52, "constants and bits")
}
