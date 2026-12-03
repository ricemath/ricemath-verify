package verify

import (
	"errors"
	"io"
	"math"
	"reflect"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-verify-rust/go/internal/fixture"
)

func decodeScore[T Float](text string) (*Score[T], []replayCase[T]) {
	p := strings.Split(text, "|")
	bounds := make([]Tolerance[T], 0, 3)
	for _, v := range tiers[T](p[0]) {
		b := NewUlps[T](v.Ulps)
		if !v.IsUlps {
			b = must(NewAbsRel(v.Abs, v.Rel))
		}
		bounds = append(bounds, b)
	}
	log, lo, hi := axis(p[1])
	a := NewLinearAxis(lo, hi)
	if log {
		a = NewLog10Axis(lo, hi)
	}
	return must(NewScore(bounds, must(NewHistogram[T](a, 4, 8)))), cases[T](p[2])
}

func scoreSummary[T Float](score *Score[T]) string {
	var w strings.Builder
	if err := WriteSummary(&w, score); err != nil {
		panic(err)
	}
	return w.String()
}

func filledScore[T Float](text string) (*Score[T], []replayCase[T]) {
	s, cs := decodeScore[T](text)
	for _, c := range cs {
		s.Add(c.Index, c.Input, c.Expected, c.Got)
	}
	return s, cs
}

func replayScore[T Float](t *testing.T) {
	t.Helper()
	r := replayExact(t, "write_summary", typeName[T](), func(text string) (string, error) {
		s, _ := filledScore[T](text)
		return scoreSummary(s), nil
	})
	t.Logf("write_summary %s: %+v", typeName[T](), r)
	assertTest(t, r.Rows == 8 && r.ErrorRows == 0 && r.XRows == 0, r)
}

// Given exact.tsv, when WriteSummary replays every row, then both widths match all 16 summaries.
func TestScoreReplaysEveryRow(t *testing.T) {
	replayScore[float32](t)
	replayScore[float64](t)
}

func scoreProperties[T Float](t *testing.T) {
	t.Helper()
	for _, row := range exactRows() {
		if row[0] != "write_summary" || row[1] != typeName[T]() {
			continue
		}
		s, cs := filledScore[T](row[2])
		total := s.Failed() + s.Unscored()
		for i := range 3 {
			total += s.Passed(i)
		}
		assertTest(t, s.Cases() == uint64(len(cs)) && total == s.Cases(), row)
		assertTest(t, s.Passed(3) == 0 && s.Passed(-1) == 0, row)
		h := s.Histogram()
		cells := h.Under() + h.Over() + h.Nan()
		for i := range 4 {
			for j := range 8 {
				cells += h.Cell(i, j)
			}
		}
		assertTest(t, cells == s.Cases(), row)
		var largest, index uint64
		found := false
		for _, c := range cs {
			d, ok := UlpDistance(c.Expected, c.Got)
			if ok && (!found || d > largest) {
				largest, index, found = d, c.Index, true
			}
		}
		d, ix, ok := s.MaxUlps()
		assertTest(t, d == largest && ix == index && ok == found, row)
		reversed, _ := decodeScore[T](row[2])
		for i := len(cs) - 1; i >= 0; i-- {
			c := cs[i]
			reversed.Add(c.Index, c.Input, c.Expected, c.Got)
		}
		counts := func(s *Score[T]) string { return strings.Split(scoreSummary(s), ";max_")[0] }
		assertTest(t, counts(s) == counts(reversed) && reflect.DeepEqual(h, reversed.Histogram()), row)
	}
}

// Given fixture cases, when counted in either order, then totals, maxima, and histograms stay consistent.
func TestScoreCountsAreConsistentAndOrderFree(t *testing.T) {
	scoreProperties[float32](t)
	scoreProperties[float64](t)
}

func emptyScore[T Float]() *Score[T] {
	return must(NewScore([]Tolerance[T]{NewUlps[T](0), NewUlps[T](0), NewUlps[T](0)}, must(NewHistogram[T](NewLinearAxis(0, 1), 4, 8))))
}

// Given equal errors then a larger error, when added, then ties keep the first index and maxima advance.
func TestScoreTiesKeepTheFirstIndex(t *testing.T) {
	s := emptyScore[float64]()
	eps := epsilon[float64]()
	for _, ix := range []uint64{7, 3} {
		s.Add(ix, 0.5, 1, 1+eps)
	}
	d, ix, ok := s.MaxUlps()
	a, ai, aok := s.MaxAbs()
	assertTest(t, ok && aok && d == 1 && ix == 7 && a == eps && ai == 7, s)
	s.Add(9, 0.5, 1, 1+2*eps)
	d, ix, ok = s.MaxUlps()
	a, ai, aok = s.MaxAbs()
	assertTest(t, ok && aok && d == 2 && ix == 9 && a == 2*eps && ai == 9, s)
}

// Given an empty score, when summarized, then unset maxima and cells use dashes.
func TestScoreEmptyScoreWritesDashes(t *testing.T) {
	s := emptyScore[float32]()
	_, _, u := s.MaxUlps()
	_, _, a := s.MaxAbs()
	assertTest(t, !u && !a && strings.Contains(scoreSummary(s), ";max_ulps=-;max_abs=-;cells=-;"), s)
}

// Given empty or invalid tiers, when constructed, then errors.As names tiers.
func TestScoreNewRejectsEmptyAndInvalidTiers(t *testing.T) {
	h := must(NewHistogram[float64](NewLinearAxis(0, 1), 4, 8))
	for _, bounds := range [][]Tolerance[float64]{nil, {{Abs: -1}}, {{Rel: math.NaN()}}, {{Abs: math.Inf(1)}}, {{Kind: ToleranceKind(99)}}} {
		_, err := NewScore(bounds, h)
		var invalid *InvalidInputError
		assertTest(t, errors.As(err, &invalid) && invalid.Name == "tiers", err)
	}
}

func replayGrowth[T Float](t *testing.T) {
	t.Helper()
	table := must(fixture.Read(repoPath("tests/data/growth.tsv")))
	assertTest(t, strings.Join(table.Columns, "\t") == "function\ttype\targs\terror\to\tk\tx\ti", table.Columns)
	r := runReplay(t, "growth_fit", typeName[T](), table.Rows, func(text string) ([2]T, error) {
		ns, es, _ := strings.Cut(text, "|")
		p, c, err := GrowthFit(floats[T](ns), floats[T](es))
		return [2]T{p, c}, err
	}, func(row []string, v [2]T) (bool, float64) {
		y := float64(v[must(strconv.Atoi(row[7]))])
		o, k, x := must(strconv.ParseFloat(row[4], 64)), must(strconv.ParseFloat(row[5], 64)), must(strconv.ParseFloat(row[6], 64))
		delta := math.Abs(y - o)
		bound := k * float64(epsilon[T]()) * (math.Abs(o) + 1)
		xb := 64 * epsilon[float64]() * (math.Abs(o) + 1)
		return isFinite(y) && delta <= bound && math.Abs(x-o) <= xb && math.Abs(y-x) <= bound+xb, delta
	})
	want := [3]int{58, 18, 40}
	if is32[T]() {
		want = [3]int{57, 17, 40}
	}
	t.Logf("growth_fit %s: %+v", typeName[T](), r)
	assertTest(t, r.Rows == want[0] && r.ErrorRows == want[1] && r.XRows == want[2], r)
}

// Given 115 generated rows, when GrowthFit runs, then O/X bounds and typed input errors match Rust.
func TestGrowthFitGeneratedRowsOXAndErrorNames(t *testing.T) {
	replayGrowth[float32](t)
	replayGrowth[float64](t)
}

func growthProperties[T Float](t *testing.T) {
	t.Helper()
	for _, p := range []float64{0, 0.5, 1, 1.5} {
		for _, c := range []float64{-3, 0, 2} {
			ns := []T{1, 4, 16, 64, 256}
			es := make([]T, len(ns))
			for i, n := range ns {
				es[i] = T(math.Pow(2, c) * math.Pow(float64(n), p))
			}
			a, b, err := GrowthFit(ns, es)
			bound := 16 * float64(epsilon[T]()) * (1 + math.Abs(p) + math.Abs(c))
			assertTest(t, err == nil && math.Abs(float64(a)-p) <= bound && math.Abs(float64(b)-c) <= bound, err)
			doubled := make([]T, len(es))
			for i, e := range es {
				doubled[i] = e * 2
			}
			d, e, err := GrowthFit(ns, doubled)
			assertTest(t, err == nil && math.Abs(float64(d-a)) <= bound && math.Abs(float64(e-b)-1) <= bound, err)
			for turn := range ns {
				ns = append(ns[1:], ns[0])
				es = append(es[1:], es[0])
				ns[0], ns[turn] = ns[turn], ns[0]
				es[0], es[turn] = es[turn], es[0]
				d, e, err = GrowthFit(ns, es)
				assertTest(t, err == nil && math.Abs(float64(d-a)) <= bound && math.Abs(float64(e-b)) <= bound, err)
			}
		}
	}
}

// Given power laws, when errors double or pairs permute, then slopes and intercepts obey the algebraic identities.
func TestGrowthFitPowersDoublingAndPermutations(t *testing.T) {
	growthProperties[float32](t)
	growthProperties[float64](t)
}

type scoreFailWriter struct{}

func (scoreFailWriter) Write([]byte) (int, error) { return 0, io.ErrClosedPipe }

// Given a failed writer, when writing a summary, then its error is returned.
func TestWriteSummaryWriterError(t *testing.T) {
	assertTest(t, errors.Is(WriteSummary(scoreFailWriter{}, emptyScore[float64]()), io.ErrClosedPipe), "writer error")
}

// Given saturated counts, when cases are added, then each counter remains at MaxUint64.
func TestScoreSaturatesCounts(t *testing.T) {
	s := emptyScore[float64]()
	s.cases, s.failed, s.classMismatches, s.unscored, s.passed[0] = math.MaxUint64, math.MaxUint64, math.MaxUint64, math.MaxUint64, math.MaxUint64
	s.Add(0, 0.5, 1, 1)
	s.Add(1, 0.5, 1, math.NaN())
	s.tiers = []Tolerance[float64]{must(NewAbsRel(0.0, 1.0))}
	s.Add(2, 0.5, 0, 0)
	assertTest(t, s.Cases() == math.MaxUint64 && s.Passed(0) == math.MaxUint64 && s.Failed() == math.MaxUint64 && s.ClassMismatches() == math.MaxUint64 && s.Unscored() == math.MaxUint64, s)
}

// Given an existing histogram and tiers, when a score or accessor copies them, then counts survive and copies stay independent.
func TestScorePreservesHistogramAndCopiesInputs(t *testing.T) {
	h := must(NewHistogram[float64](NewLinearAxis(0, 1), 4, 8))
	h.Add(-1, nil)
	bounds := []Tolerance[float64]{NewUlps[float64](0)}
	s := must(NewScore(bounds, h))
	bounds[0] = NewUlps[float64](10)
	h.Add(-1, nil)
	s.Tiers()[0] = NewUlps[float64](20)
	snapshot := s.Histogram()
	snapshot.Add(-1, nil)
	s.Add(4, 0.5, 1, math.Nextafter(1, 2))
	assertTest(t, s.Failed() == 1 && s.Passed(0) == 0 && s.Histogram().Under() == 1 && s.Cases() == 1, s)
	_, err := NewScore(bounds, (*Histogram[float64])(nil))
	var invalid *InvalidInputError
	assertTest(t, errors.As(err, &invalid) && invalid.Name == "histogram", err)
}

// Given competing validation failures or indistinguishable logarithms, when fitted, then Rust error order and types are retained.
func TestGrowthFitValidationOrderAndNoValueType(t *testing.T) {
	for _, tc := range []struct {
		sizes, errors []float64
		name          string
	}{
		{nil, nil, "sizes"},
		{[]float64{math.NaN(), 1}, nil, "sizes"},
		{[]float64{1, 1}, nil, "errors"},
		{[]float64{1, 1}, []float64{0, 1}, "errors"},
		{[]float64{1, 1}, []float64{1, 1}, "sizes"},
	} {
		_, _, err := GrowthFit(tc.sizes, tc.errors)
		var invalid *InvalidInputError
		assertTest(t, errors.As(err, &invalid) && invalid.Name == tc.name, err)
	}
	_, _, err := GrowthFit([]float64{math.MaxFloat64, math.Nextafter(math.MaxFloat64, 0)}, []float64{1, 2})
	var noValue *NoValueError
	assertTest(t, errors.As(err, &noValue), err)
}
