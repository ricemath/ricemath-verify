package verify

import (
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-verify-rust/go/internal/fixture"
)

func decodeTolerance[T Float](s string) ([]Tolerance[T], T, T, error) {
	p := strings.Split(s, ",")
	var result []Tolerance[T]
	for _, v := range tiers[T](strings.Join(p[:len(p)-2], ",")) {
		bound := NewUlps[T](v.Ulps)
		if !v.IsUlps {
			var err error
			bound, err = NewAbsRel(v.Abs, v.Rel)
			if err != nil {
				return nil, 0, 0, err
			}
		}
		result = append(result, bound)
	}
	return result, float[T](p[len(p)-2]), float[T](p[len(p)-1]), nil
}

func replayTolerance[T Float](t *testing.T) {
	for _, name := range []string{"check", "first_passing"} {
		r := replayExact(t, name, typeName[T](), func(s string) (string, error) {
			bounds, e, g, err := decodeTolerance[T](s)
			if err != nil {
				return "", err
			}
			if name == "check" {
				v, err := Check(bounds[0], e, g)
				return strconv.FormatBool(v), err
			}
			i, ok, err := FirstPassing(bounds, e, g)
			if !ok {
				return "none", err
			}
			return strconv.Itoa(i), err
		})
		t.Logf("%s %s: %+v", name, typeName[T](), r)
		want := map[string][3]int{"check": {653, 9, 331}, "first_passing": {120, 26, 0}}[name]
		assertTest(t, r.Rows == want[0] && r.ErrorRows == want[1] && r.XRows == want[2], r)
	}
}

// Given exact.tsv, when Check and FirstPassing replay both widths, then all 1546 rows match routes O and X.
func TestCheckAndFirstPassingReplaysEveryRow(t *testing.T) {
	replayTolerance[float32](t)
	replayTolerance[float64](t)
}

func toleranceMax[T Float]() T {
	if is32[T]() {
		return T(math.MaxFloat32)
	}
	return fromBits[T](0x7fefffffffffffff)
}

func toleranceGrid[T Float](t *testing.T) {
	largest := toleranceMax[T]()
	grid := []T{-largest, -2, -1, -minPositive[T](), fromF64[T](math.Copysign(0, -1)), 0, fromBits[T](1), minPositive[T](), 1, 2, largest}
	bounds := []T{0, epsilon[T](), 1, largest}
	zero := NewUlps[T](0)
	for _, e := range grid {
		for _, g := range grid {
			d, ok := UlpDistance(e, g)
			assertTest(t, must(Check(zero, e, g)) == (ok && d == 0), e, g)
			for _, a := range bounds {
				for _, r := range bounds {
					toleranceGridCase(t, e, g, a, r, bounds)
				}
			}
		}
	}
}

func toleranceGridCase[T Float](t *testing.T, e, g, a, r T, bounds []T) {
	tight := must(NewAbsRel(a, r))
	pass, err := Check(tight, e, g)
	i, ok, tierErr := FirstPassing([]Tolerance[T]{tight}, e, g)
	flipped, flippedErr := Check(tight, -e, -g)
	assertTest(t, token(err) == token(tierErr) && ok == pass && (!ok || i == 0), e, g)
	assertTest(t, pass == flipped && token(err) == token(flippedErr), e, g)
	if err != nil || !pass {
		return
	}
	for _, larger := range bounds {
		if larger >= a {
			loose := must(NewAbsRel(larger, r))
			assertTest(t, must(Check(loose, e, g)), e, g)
			i, ok, err := FirstPassing([]Tolerance[T]{tight, loose}, e, g)
			assertTest(t, err == nil && ok && i == 0, i, err)
		}
		if larger >= r && (e != 0 || a != 0 || larger <= 0) {
			assertTest(t, must(Check(must(NewAbsRel(a, larger)), e, g)), e, g)
		}
	}
}

// Given finite grids, when checked at ordered bounds, then signs, tier order and monotonicity hold in both widths.
func TestCheckFiniteGridProperties(t *testing.T) {
	toleranceGrid[float32](t)
	toleranceGrid[float64](t)
}

// Given invalid bounds and special values, when checked, then validation precedes class matching and tiers short circuit.
func TestCheckValidationAndTierOrder(t *testing.T) {
	nan := math.NaN()
	badAbs := Tolerance[float64]{Kind: ToleranceAbsRel, Abs: -1, Rel: nan}
	badRel := Tolerance[float64]{Kind: ToleranceAbsRel, Rel: math.Inf(1)}
	_, err := NewAbsRel(-1.0, nan)
	assertTest(t, token(err) == "InvalidInput:abs", err)
	for _, tc := range []struct {
		bound Tolerance[float64]
		want  string
	}{{badAbs, "InvalidInput:abs"}, {badRel, "InvalidInput:rel"}} {
		_, err := Check(tc.bound, nan, nan)
		assertTest(t, token(err) == tc.want, err)
	}
	exact := NewUlps[float64](0)
	for _, tc := range []struct {
		tiers []Tolerance[float64]
		got   float64
		want  string
		index int
		ok    bool
	}{
		{nil, 1, "InvalidInput:tiers", 0, false},
		{[]Tolerance[float64]{exact, badAbs}, 1, "-", 0, true},
		{[]Tolerance[float64]{exact, badAbs, NewUlps[float64](math.MaxUint64)}, 2, "InvalidInput:abs", 0, false},
		{[]Tolerance[float64]{exact, NewUlps[float64](math.MaxUint64)}, 2, "-", 1, true},
		{[]Tolerance[float64]{exact}, 2, "-", 0, false},
	} {
		i, ok, err := FirstPassing(tc.tiers, 1, tc.got)
		assertTest(t, token(err) == tc.want && ok == tc.ok && (!ok || i == tc.index), i, ok, err)
	}
	_, err = NewAbsRel(float32(math.Copysign(0, -1)), float32(math.Copysign(0, -1)))
	assertTest(t, err == nil, err)
}

// Given zeros and nonfinite inputs, when checked, then relative-only zero errors and class matching follow Rust order.
func TestCheckRelativeOnlyZeroAndSpecialValues(t *testing.T) {
	relative := must(NewAbsRel(0.0, 1e-6))
	mixed := must(NewAbsRel(1e-300, 1e-6))
	for _, e := range []float64{0, math.Copysign(0, -1)} {
		_, err := Check(relative, e, 1e-301)
		assertTest(t, token(err) == "InvalidInput:expected" && must(Check(mixed, e, 1e-301)), err)
	}
	zero := NewUlps[float64](0)
	assertTest(t, must(Check(zero, math.NaN(), -math.NaN())), "NaN")
	for _, e := range []float64{math.Inf(1), math.Inf(-1)} {
		assertTest(t, must(Check(zero, e, e)) && !must(Check(zero, e, -e)) && !must(Check(zero, e, math.MaxFloat64)), e)
	}
	assertTest(t, !must(Check(relative, 0, math.Inf(1))), "special before zero")
	assertTest(t, must(Check(must(NewAbsRel(math.MaxFloat64, 2.0)), math.MaxFloat64, -math.MaxFloat64)), "overflow")
	assertTest(t, !must(Check(must(NewAbsRel(math.MaxFloat64, 0.0)), math.MaxFloat64, -math.MaxFloat64)), "finite bound")
}

func passingMinimum[T Float](t *testing.T, e, g, bound T, relative bool) {
	makeTier := func(v T) Tolerance[T] {
		if relative {
			return must(NewAbsRel(T(0), v))
		}
		return must(NewAbsRel(v, T(0)))
	}
	assertTest(t, must(Check(makeTier(bound), e, g)), e, g, bound)
	if bound > 0 {
		assertTest(t, !must(Check(makeTier(fromBits[T](bits(bound)-1)), e, g)), e, g, bound)
	} else {
		assertTest(t, bits(bound) == 0, bound)
	}
}

func minimumProperties[T Float](t *testing.T) {
	tiny := fromBits[T](1)
	for _, e := range []T{1, -1, toleranceMax[T](), tiny, tiny * 2} {
		for _, g := range []T{e, 0, e / 2, tiny, -tiny} {
			if a, err := MinAbs(e, g); err == nil {
				assertTest(t, must(MinAbs(g, e)) == a, e, g)
				passingMinimum(t, e, g, a, false)
			}
			if r, err := MinRel(e, g); err == nil {
				assertTest(t, must(MinRel(-e, -g)) == r, e, g)
				passingMinimum(t, e, g, r, true)
			}
		}
	}
}

// Given finite pairs, when minima are computed, then both widths pass at the bound and fail at its predecessor.
func TestMinAbsMinRelRoutePBothTypes(t *testing.T) {
	minimumProperties[float32](t)
	minimumProperties[float64](t)
}

// Given invalid inputs, when minima are computed, then signature order precedes the zero rule and overflow is NoValue.
func TestMinAbsMinRelValidationOrderAndZeroRule(t *testing.T) {
	for _, f := range []func(float64, float64) (float64, error){MinAbs[float64], MinRel[float64]} {
		for _, tc := range []struct {
			e, g float64
			want string
		}{
			{math.NaN(), math.Inf(1), "InvalidInput:expected"}, {0, math.Inf(1), "InvalidInput:got"}, {math.MaxFloat64, -math.MaxFloat64, "NoValue"},
		} {
			_, err := f(tc.e, tc.g)
			assertTest(t, token(err) == tc.want, err)
		}
	}
	for _, e := range []float64{0, math.Copysign(0, -1)} {
		assertTest(t, bits(must(MinAbs(e, -e))) == 0, e)
		_, err := MinRel(e, e)
		assertTest(t, token(err) == "InvalidInput:expected", err)
	}
}

func replayMinimum[T Float](t *testing.T) {
	report := replayPair[T](t, "abs_error", MinAbs[T], hex[T])
	t.Logf("min_abs via abs_error %s: %+v", typeName[T](), report)
	assertTest(t, report.Rows == 173, report)
	rows := must(fixture.Read(repoPath("tests/data/tolerance_min.tsv"))).Rows
	for _, tc := range []struct {
		name   string
		f      func(T, T) (T, error)
		errors int
	}{{"min_abs", MinAbs[T], 6}, {"min_rel", MinRel[T], 10}} {
		r := runReplay(t, tc.name, typeName[T](), rows, func(s string) (T, error) {
			a := floats[T](s)
			return tc.f(a[0], a[1])
		}, func(row []string, v T) (bool, float64) {
			a := floats[T](row[2])
			passingMinimum(t, a[0], a[1], v, tc.name == "min_rel")
			return hex(v) == row[4] && row[4] == row[5], 0
		})
		t.Logf("%s %s: %+v", tc.name, typeName[T](), r)
		assertTest(t, r.Rows == 40 && r.ErrorRows == tc.errors && r.XRows == 40-tc.errors, fmt.Sprint(r))
	}
}

// Given generated tolerance_min.tsv, when minima replay it, then all 160 rows match O/X bits and typed errors.
func TestMinAbsMinRelGeneratedRowsRoutesOAndX(t *testing.T) {
	replayMinimum[float32](t)
	replayMinimum[float64](t)
}
