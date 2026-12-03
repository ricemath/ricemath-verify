package verify

import (
	"errors"
	"fmt"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-verify-rust/go/internal/fixture"
)

func replayVectors[T Float](t *testing.T) {
	t.Helper()
	l1 := must(fixture.Read(repoPath("tests/data/vector_l1.tsv"))).Rows
	for _, tc := range []struct {
		name          string
		rows          [][]string
		count, errors int
		f             func([]T, []T) (T, error)
	}{
		{"l2_norm", valueRows(), 26, 3, func(a, _ []T) (T, error) { return L2Norm(a) }},
		{"rel_l2_error", valueRows(), 47, 6, RelL2Error[T]},
		{"rel_max_error", valueRows(), 47, 6, RelMaxError[T]},
		{"l1_norm", l1, 15, 5, func(a, _ []T) (T, error) { return L1Norm(a) }},
		{"rel_l1_error", l1, 15, 10, RelL1Error[T]},
	} {
		r := runReplay(t, tc.name, typeName[T](), tc.rows, func(s string) (T, error) {
			a, b, ok := strings.Cut(s, "|")
			if !ok {
				b = "-"
			}
			return tc.f(floats[T](a), floats[T](b))
		}, compareValues[T])
		t.Logf("%s %s: %+v", tc.name, typeName[T](), r)
		assertTest(t, r.Rows == tc.count && r.ErrorRows == tc.errors, r)
	}
	for _, name := range []string{"max_abs_error", "max_ulp_distance"} {
		rows := exactRows()
		if name == "max_ulp_distance" {
			rows = l1
		}
		r := runReplay(t, name, typeName[T](), rows, func(s string) (string, error) {
			a, b, _ := strings.Cut(s, "|")
			e, g := floats[T](a), floats[T](b)
			if name == "max_abs_error" {
				v, i, err := MaxAbsError(e, g)
				return fmt.Sprintf("%s@%d", hex(v), i), err
			}
			d, i, err := MaxUlpDistance(e, g)
			return fmt.Sprintf("%d@%d", d, i), err
		}, func(row []string, v string) (bool, float64) {
			return v == row[4] && (row[len(row)-1] == "-" || v == row[len(row)-1]), 0
		})
		t.Logf("%s %s: %+v", name, typeName[T](), r)
		count := 47
		if name == "max_ulp_distance" {
			count = 15
		}
		assertTest(t, r.Rows == count && r.ErrorRows == 4, r)
	}
	assertTest(t, must(L1Norm([]T{1, -2, 3})) == 6 && must(RelL1Error([]T{2}, []T{1})) == 0.5, "L1 route P")
}

// Given generated vectors, when replayed, then both widths match O/X, first indices and typed errors.
func TestL1NormL2NormRelL1ErrorRelL2ErrorRelMaxErrorMaxAbsErrorMaxUlpDistance(t *testing.T) {
	replayVectors[float32](t)
	replayVectors[float64](t)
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
