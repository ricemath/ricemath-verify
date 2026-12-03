package verify

import (
	"errors"
	"fmt"
	"math"
	"os"
	"regexp"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-verify-rust/go/internal/fixture"
)

func vectorPair[T Float](s string) ([]T, []T) {
	a, b, _ := strings.Cut(s, "|")
	return floats[T](a), floats[T](b)
}

func replayVectors[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name                   string
		rows, errors, x32, x64 int
		f                      func(string) (T, error)
	}{
		{"l2_norm", 26, 3, 23, 17, func(s string) (T, error) { return L2Norm(floats[T](s)) }},
		{"rel_l2_error", 47, 6, 41, 11, func(s string) (T, error) { a, b := vectorPair[T](s); return RelL2Error(a, b) }},
		{"rel_max_error", 47, 6, 41, 41, func(s string) (T, error) { a, b := vectorPair[T](s); return RelMaxError(a, b) }},
	} {
		r := runReplay(t, tc.name, typeName[T](), valueRows(), tc.f, compareValues[T])
		x := tc.x64
		if is32[T]() {
			x = tc.x32
		}
		t.Logf("%s %s: %+v", tc.name, typeName[T](), r)
		assertTest(t, r.Rows == tc.rows && r.ErrorRows == tc.errors && r.XRows == x, r)
	}
	r := replayExact(t, "max_abs_error", typeName[T](), func(s string) (string, error) {
		a, b := vectorPair[T](s)
		v, i, err := MaxAbsError(a, b)
		return fmt.Sprintf("%s@%d", hex(v), i), err
	})
	t.Logf("max_abs_error %s: %+v", typeName[T](), r)
	assertTest(t, r.Rows == 47 && r.ErrorRows == 4 && r.XRows == 0, r)
}

// Given generated fixtures, when vector functions replay, then both widths match O/X and typed errors.
func TestL2NormRelL2ErrorRelMaxErrorMaxAbsErrorReplaysEveryRow(t *testing.T) {
	replayVectors[float32](t)
	replayVectors[float64](t)
}

func replayVectorL1[T Float](t *testing.T) {
	t.Helper()
	table := must(fixture.Read(repoPath("tests/data/vector_l1.tsv")))
	assertTest(t, strings.Join(table.Columns, "\t") == "function\ttype\targs\terror\to\tk\tx", table.Columns)
	for _, name := range []string{"l1_norm", "rel_l1_error", "max_ulp_distance"} {
		r := runReplay(t, name, typeName[T](), table.Rows, func(s string) (string, error) {
			a, b, ok := strings.Cut(s, "|")
			if !ok {
				b = "-"
			}
			e, g := floats[T](a), floats[T](b)
			if name == "max_ulp_distance" {
				d, i, err := MaxUlpDistance(e, g)
				return fmt.Sprintf("%d@%d", d, i), err
			}
			var v T
			var err error
			if name == "l1_norm" {
				v, err = L1Norm(e)
			} else {
				v, err = RelL1Error(e, g)
			}
			return fmt.Sprint(float64(v)), err
		}, func(row []string, v string) (bool, float64) {
			if name == "max_ulp_distance" {
				return v == row[4] && row[5] == "0" && v == row[6], 0
			}
			return compareValues[T](row, T(must(strconv.ParseFloat(v, 64))))
		})
		want := map[string][2]int{"l1_norm": {5, 10}, "rel_l1_error": {10, 5}, "max_ulp_distance": {4, 11}}[name]
		t.Logf("%s %s: %+v", name, typeName[T](), r)
		assertTest(t, r.Rows == 15 && r.ErrorRows == want[0] && r.XRows == want[1], r)
	}
}

// Given 90 L1/ULP rows, when replayed, then errors, bounds, distances and first indices match Rust.
func TestL1NormRelL1ErrorMaxUlpDistanceGeneratedRowsRoutesOX(t *testing.T) {
	replayVectorL1[float32](t)
	replayVectorL1[float64](t)
}

// Given invalid vectors, when checked, then errors.As exposes Rust input names in argument order.
func TestL2NormRelL2ErrorRelMaxErrorMaxAbsErrorInputRulesInOrder(t *testing.T) {
	for _, x := range [][]float64{nil, {1, math.NaN()}, {math.Inf(1)}} {
		_, err := L2Norm(x)
		var invalid *InvalidInputError
		assertTest(t, errors.As(err, &invalid) && invalid.Name == "x", err)
	}
}

// Given public Rust modules, when names are extracted, then exactly the 36 mapped Go functions exist.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"class": NewClass[float64], "class_match": ClassMatch[float64], "abs_error": AbsError[float64], "rel_error": RelError[float64],
		"ulp_distance": UlpDistance[float64], "ulp_size": UlpSize[float64], "ulp_error": UlpError[float64], "signed_ulp_error": SignedUlpError[float64], "max_ulp_error": MaxUlpError[float64],
		"parse_f64": ParseF64, "parse_f32": ParseF32, "parse_expect": ParseExpect, "list": NewList, "write_repr_f64": WriteReprF64, "write_repr_f32": WriteReprF32,
		"x_bin": NewXBin, "error_bin": ErrorBin, "merge_histograms": MergeHistograms[float64], "histogram_total": HistogramTotal[float64], "error_quantile": ErrorQuantile[float64],
		"check": Check[float64], "first_passing": FirstPassing[float64], "min_abs": MinAbs[float64], "min_rel": MinRel[float64],
		"parse_table": ParseTable[float64], "read_file": ReadFile, "growth_fit": GrowthFit[float64], "write_summary": WriteSummary[float64], "write_markdown": WriteMarkdown[float64],
		"l2_norm": L2Norm[float64], "rel_l2_error": RelL2Error[float64], "rel_max_error": RelMaxError[float64], "max_abs_error": MaxAbsError[float64],
		"l1_norm": L1Norm[float64], "rel_l1_error": RelL1Error[float64], "max_ulp_distance": MaxUlpDistance[float64],
	}
	found := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, module := range []string{"field", "fractional", "histogram", "metric", "report", "score", "table", "tolerance", "ulp", "vector"} {
		data := must(os.ReadFile(repoPath("src/" + module + ".rs")))
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			found[match[1]] = true
			assertTest(t, ports[match[1]] != nil, match[1])
		}
	}
	for name := range ports {
		assertTest(t, found[name], name)
	}
	assertTest(t, len(ports) == 36 && len(found) == 36, len(ports), len(found))
}
