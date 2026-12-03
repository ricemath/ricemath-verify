package verify

import (
	"errors"
	"math"
	"reflect"
	"sort"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-verify-rust/go/internal/fixture"
)

func histogramDistance(s string) *uint64 {
	if s == "none" {
		return nil
	}
	d := must(strconv.ParseUint(s, 10, 64))
	return &d
}

func histogramBinText(b XBin) string {
	switch b.Kind {
	case XBinBin:
		return "bin:" + strconv.Itoa(b.Index)
	case XBinUnder:
		return "under"
	case XBinOver:
		return "over"
	case XBinNan:
		return "nan"
	}
	panic("unknown bin")
}

// Given exact.tsv, when NewXBin and ErrorBin replay it, then all 946 rows match both routes and typed errors.
func TestXBinAndErrorBinReplaysEveryRow(t *testing.T) {
	r := replayExact(t, "x_bin", "-", func(s string) (string, error) {
		p := strings.Split(s, ",")
		a := NewLinearAxis(float[float64](p[1]), float[float64](p[2]))
		if p[0] == "log10" {
			a = NewLog10Axis(a.Lo, a.Hi)
		}
		b, err := NewXBin(a, must(strconv.Atoi(p[3])), float[float64](p[4]))
		return histogramBinText(b), err
	})
	t.Logf("x_bin: %+v", r)
	assertTest(t, r.Rows == 848 && r.ErrorRows == 9 && r.XRows == 424, r)
	r = replayExact(t, "error_bin", "-", func(s string) (string, error) {
		p := strings.Split(s, ",")
		b, err := ErrorBin(must(strconv.Atoi(p[0])), histogramDistance(p[1]))
		return strconv.Itoa(b), err
	})
	t.Logf("error_bin: %+v", r)
	assertTest(t, r.Rows == 98 && r.ErrorRows == 28 && r.XRows == 55, r)
}

func histogramAxes() []Axis {
	return []Axis{
		NewLinearAxis(0, 1), NewLinearAxis(-1e300, 1e300),
		NewLinearAxis(1, 1+0x1p-52), NewLog10Axis(1e-3, 1e3),
		NewLog10Axis(math.SmallestNonzeroFloat64, 1e308), NewLog10Axis(1e300, math.Nextafter(1e300, math.Inf(1))),
	}
}

func TestAxisEndsGiveFirstAndLastXBin(t *testing.T) {
	for _, a := range histogramAxes() {
		for _, bins := range []int{1, 4, 10, 65536} {
			lo, e1 := NewXBin(a, bins, a.Lo)
			hi, e2 := NewXBin(a, bins, a.Hi)
			assertTest(t, e1 == nil && e2 == nil && lo == NewXBinBin(0) && hi == NewXBinBin(bins-1), a, bins, lo, hi)
		}
	}
	assertTest(t, NewXBinUnder().Kind == XBinUnder && NewXBinOver().Kind == XBinOver && NewXBinNan().Kind == XBinNan, "constructors")
}

func TestLinearXBinNeverGoesDownWhenXGrows(t *testing.T) {
	for _, a := range histogramAxes()[:3] {
		walk := make([]float64, 1001)
		for k := range walk {
			s := float64(k) / 1000
			walk[k] = math.Max(a.Lo, math.Min(a.Hi, float64(a.Lo*(1-s))+a.Hi*s))
		}
		sort.Float64s(walk)
		last := 0
		for _, x := range walk {
			b, err := NewXBin(a, 10, x)
			assertTest(t, err == nil && b.Kind == XBinBin && b.Index >= last && b.Index < 10, a, x, b, err)
			last = b.Index
		}
		assertTest(t, last == 9, a, last)
	}
}

func TestEveryDistanceHasOneErrorBinThatNeverGoesDown(t *testing.T) {
	for _, bins := range []int{3, 8, 66} {
		last := 0
		for e := range 64 {
			for _, d := range []uint64{(uint64(1) << e) - 1, uint64(1) << e} {
				j, err := ErrorBin(bins, &d)
				assertTest(t, err == nil && j >= last && j <= bins-2, bins, d, j, err)
				last = j
			}
		}
		d := uint64(math.MaxUint64)
		j, err := ErrorBin(bins, &d)
		assertTest(t, err == nil && j == bins-2, j, err)
		j, err = ErrorBin(bins, nil)
		assertTest(t, err == nil && j == bins-1, j, err)
	}
}

func TestHistogramCountsSumToNumberOfAdds(t *testing.T) {
	histogramCounts[float32](t)
	histogramCounts[float64](t)
}

func histogramCounts[T Float](t *testing.T) {
	a := NewLinearAxis(0, 1)
	h := must(NewHistogram[T](a, 4, 8))
	for _, x := range []float64{0, .3, .6, 1, -1, 2, math.NaN(), math.Inf(1)} {
		for _, d := range []string{"0", "1", "5", "18446744073709551615", "none"} {
			h.Add(x, histogramDistance(d))
		}
	}
	assertTest(t, h.Axis() == a && HistogramTotal(h) == 40, h)
	assertTest(t, h.Under() == 5 && h.Over() == 10 && h.Nan() == 5, h)
	assertTest(t, h.Cell(0, 0) == 1 && h.Cell(3, 6) == 1 && h.Cell(3, 7) == 1, h)
	for _, p := range [][2]int{{4, 0}, {0, 8}, {-1, 0}, {0, -1}, {math.MaxInt, 0}} {
		assertTest(t, h.Cell(p[0], p[1]) == 0, p)
	}
}

// Given invalid arguments, when checked together, then errors.As identifies the first Rust input name.
func TestNewHistogramAndNewXBinValidationOrder(t *testing.T) {
	for _, tc := range []struct {
		a    Axis
		x, y int
		name string
	}{
		{NewLog10Axis(0, math.NaN()), 0, 2, "lo"},
		{NewLinearAxis(math.NaN(), math.NaN()), 0, 2, "lo"},
		{NewLinearAxis(0, math.Inf(1)), 0, 2, "hi"},
		{NewLinearAxis(1, 1), 0, 2, "hi"},
		{NewLinearAxis(-math.MaxFloat64, math.MaxFloat64), 0, 2, "hi"},
		{NewLinearAxis(0, 1), 0, 8, "bins"},
		{NewLinearAxis(0, 1), -1, 8, "bins"},
		{NewLinearAxis(0, 1), 65537, 8, "bins"},
		{NewLinearAxis(0, 1), 1, 2, "bins"},
		{NewLinearAxis(0, 1), 1, 67, "bins"},
	} {
		_, err := NewHistogram[float64](tc.a, tc.x, tc.y)
		var invalid *InvalidInputError
		assertTest(t, errors.As(err, &invalid) && invalid.Name == tc.name, tc, err)
		if tc.y == 2 && tc.x == 1 || tc.y == 67 {
			continue
		}
		_, err = NewXBin(tc.a, tc.x, math.NaN())
		assertTest(t, errors.As(err, &invalid) && invalid.Name == tc.name, tc, err)
	}
	for _, y := range []int{3, 66} {
		_, err := NewHistogram[float32](NewLinearAxis(0, 1), 1, y)
		assertTest(t, err == nil, err)
	}
}

func histogramFromCases(s string, hi float64) *Histogram[float64] {
	h := must(NewHistogram[float64](NewLinearAxis(0, hi), 4, 8))
	if s == "-" {
		return h
	}
	for _, c := range strings.Split(s, ",") {
		p := strings.Split(c, ":")
		x, _, err := fixture.Float(p[0])
		demand(err == nil, "bad case input")
		h.Add(x, histogramDistance(p[1]))
	}
	return h
}

func histogramCountsText(h *Histogram[float64]) string {
	counts := make([]string, 0, 35)
	for i := range 4 {
		for j := range 8 {
			counts = append(counts, strconv.FormatUint(h.Cell(i, j), 10))
		}
	}
	for _, n := range []uint64{h.Under(), h.Over(), h.Nan()} {
		counts = append(counts, strconv.FormatUint(n, 10))
	}
	return strings.Join(counts, ",")
}

func histogramMergeReplay(function, s string, mismatch bool) (string, error) {
	a, b, _ := strings.Cut(s, "|")
	h := histogramFromCases(a, 4)
	switch function {
	case "merge_histograms":
		hi := 4.0
		if mismatch {
			hi = 8
		}
		before := histogramCountsText(h)
		err := MergeHistograms(h, histogramFromCases(b, hi))
		if err != nil {
			demand(histogramCountsText(h) == before, "merge changed invalid destination")
		}
		return histogramCountsText(h), err
	case "histogram_total":
		return strconv.FormatUint(HistogramTotal(h), 10), nil
	case "error_quantile":
		num, den, _ := strings.Cut(b, "/")
		j, ok, err := ErrorQuantile(h, must(strconv.ParseUint(num, 10, 64)), must(strconv.ParseUint(den, 10, 64)))
		if !ok {
			return "none", err
		}
		return strconv.Itoa(j), err
	}
	panic("unknown histogram function")
}

// Given generated histogram_merge.tsv, when the other three functions replay it, then all 38 rows match O and X.
func TestHistogramGeneratedRowsRoutesOAndX(t *testing.T) {
	rows := must(fixture.Read(repoPath("tests/data/histogram_merge.tsv"))).Rows
	for _, tc := range []struct {
		name         string
		rows, errors int
	}{{"merge_histograms", 10, 1}, {"histogram_total", 8, 0}, {"error_quantile", 20, 3}} {
		r := runReplay(t, tc.name, "-", rows, func(s string) (string, error) {
			mismatch := false
			for _, row := range rows {
				if row[0] == tc.name && row[2] == s {
					mismatch = row[3] != "-"
					break
				}
			}
			return histogramMergeReplay(tc.name, s, mismatch)
		}, func(row []string, v string) (bool, float64) { return v == row[4] && row[4] == row[5], 0 })
		t.Logf("%s: %+v", tc.name, r)
		assertTest(t, r.Rows == tc.rows && r.ErrorRows == tc.errors && r.XRows == tc.rows-tc.errors, r)
	}
}

func TestHistogramRoutePMergeAndQuantiles(t *testing.T) {
	a := histogramFromCases("0.5:0,1.5:2,-1:none,5:0,NaN:none", 4)
	b := histogramFromCases("3.5:32,2.5:none,0.5:1", 4)
	ab := histogramFromCases("0.5:0,1.5:2,-1:none,5:0,NaN:none", 4)
	ba := histogramFromCases("3.5:32,2.5:none,0.5:1", 4)
	assertTest(t, MergeHistograms(ab, b) == nil && MergeHistograms(ba, a) == nil, "merge")
	assertTest(t, reflect.DeepEqual(ab, ba) && HistogramTotal(ab) == HistogramTotal(a)+HistogramTotal(b), ab, ba)
	last := 0
	for num := uint64(0); num <= 100; num++ {
		j, ok, err := ErrorQuantile(ab, num, 100)
		assertTest(t, err == nil && ok && j >= last, num, j, err)
		last = j
	}
	for _, q := range []struct {
		num, den uint64
		bin      int
	}{{0, 1, 0}, {1, 2, 2}, {1, 1, 7}} {
		j, ok, err := ErrorQuantile(ab, q.num, q.den)
		assertTest(t, err == nil && ok && j == q.bin, q, j, err)
	}
	huge := histogramFromCases("0.5:1,3.5:32,-1:0,5:0,NaN:0", 4)
	for range 65 {
		assertTest(t, MergeHistograms(huge, huge) == nil, "self merge")
	}
	assertTest(t, huge.Cell(0, 1) == math.MaxUint64 && huge.Under() == math.MaxUint64 && huge.Over() == math.MaxUint64 && huge.Nan() == math.MaxUint64, huge)
	assertTest(t, HistogramTotal(huge) == math.MaxUint64, huge)
	for _, q := range []struct {
		num, den uint64
		bin      int
	}{{1, 2, 1}, {math.MaxUint64 - 1, math.MaxUint64, 6}} {
		j, ok, err := ErrorQuantile(huge, q.num, q.den)
		assertTest(t, err == nil && ok && j == q.bin, q, j, err)
	}
}

// Given empty or outside-only counts, when quantiles run, then they have no bin and invalid fractions keep validation order.
func TestErrorQuantileEmptyOutsideAndValidation(t *testing.T) {
	h := histogramFromCases("-1:none,5:0,nan:1", 4)
	for _, q := range [][2]uint64{{0, 1}, {1, 1}, {1, 0}, {2, 1}} {
		j, ok, err := ErrorQuantile(h, q[0], q[1])
		if q[1] == 0 || q[0] > q[1] {
			name := "num"
			if q[1] == 0 {
				name = "den"
			}
			var invalid *InvalidInputError
			assertTest(t, errors.As(err, &invalid) && invalid.Name == name, q, err)
		} else {
			assertTest(t, err == nil && !ok && j == 0, q, j, ok, err)
		}
	}
}

// Given saturated counts and different dimensions, when adding or merging, then counts saturate and invalid merges are atomic.
func TestHistogramSaturatingAddAndMergeDimensions(t *testing.T) {
	h := histogramFromCases("0.5:0,-1:0,5:0,nan:0", 4)
	for range 64 {
		assertTest(t, MergeHistograms(h, h) == nil, "self merge")
	}
	for _, x := range []float64{.5, -1, 5, math.NaN()} {
		h.Add(x, histogramDistance("0"))
	}
	assertTest(t, h.Cell(0, 0) == math.MaxUint64 && h.Under() == math.MaxUint64 && h.Over() == math.MaxUint64 && h.Nan() == math.MaxUint64, h)
	before := histogramCountsText(h)
	for _, dimensions := range [][2]int{{1, 8}, {4, 3}} {
		other := must(NewHistogram[float64](h.Axis(), dimensions[0], dimensions[1]))
		err := MergeHistograms(h, other)
		var invalid *InvalidInputError
		assertTest(t, errors.As(err, &invalid) && invalid.Name == "from" && before == histogramCountsText(h), err)
	}
}
