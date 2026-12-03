package verify

import (
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-verify-rust/go/internal/fixture"
)

func decodeTolerance[T Float](s string) ([]Tolerance[T], T, T, error) {
	p := strings.Split(s, ",")
	var bounds []Tolerance[T]
	for _, v := range tiers[T](strings.Join(p[:len(p)-2], ",")) {
		bound := NewUlps[T](v.Ulps)
		if !v.IsUlps {
			var err error
			bound, err = NewAbsRel(v.Abs, v.Rel)
			if err != nil {
				return nil, 0, 0, err
			}
		}
		bounds = append(bounds, bound)
	}
	return bounds, float[T](p[len(p)-2]), float[T](p[len(p)-1]), nil
}

func replayTolerance[T Float](t *testing.T) {
	for _, name := range []string{"check", "first_passing", "min_abs", "min_rel"} {
		rows := exactRows()
		if strings.HasPrefix(name, "min_") {
			rows = must(fixture.Read(repoPath("tests/data/tolerance_min.tsv"))).Rows
		}
		r := runReplay(t, name, typeName[T](), rows, func(s string) (string, error) {
			if strings.HasPrefix(name, "min_") {
				a := floats[T](s)
				f := MinAbs[T]
				if name == "min_rel" {
					f = MinRel[T]
				}
				v, err := f(a[0], a[1])
				return hex(v), err
			}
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
		}, func(row []string, v string) (bool, float64) {
			return v == row[4] && (row[5] == "-" || v == row[5]), 0
		})
		want := map[string][3]int{"check": {653, 9, 331}, "first_passing": {120, 26, 0}, "min_abs": {40, 6, 34}, "min_rel": {40, 10, 30}}[name]
		t.Logf("%s %s: %+v", name, typeName[T](), r)
		assertTest(t, r.Rows == want[0] && r.ErrorRows == want[1] && r.XRows == want[2], r)
	}
	r := replayPair[T](t, "abs_error", MinAbs[T], hex[T])
	t.Logf("min_abs via abs_error %s: %+v", typeName[T](), r)
	assertTest(t, r.Rows == 173 && r.ErrorRows == 71, r)
}

// Given exact and minimum fixtures, when replayed, then both widths match O/X and typed errors.
func TestCheckFirstPassingMinAbsMinRelReplays(t *testing.T) {
	replayTolerance[float32](t)
	replayTolerance[float64](t)
}
