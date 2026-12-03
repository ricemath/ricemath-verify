package verify

import (
	"fmt"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-verify-rust/go/internal/fixture"
)

func TestParseF64ParseF32ExpectListRepresentations(t *testing.T) {
	for _, tc := range []struct {
		name, ty     string
		rows, errors int
		run          func(string) (string, error)
	}{
		{"parse_f64", "f64", 82, 28, parseText[float64]},
		{"parse_f32", "f32", 82, 28, parseText[float32]},
		{"parse_expect", "-", 17, 11, func(s string) (string, error) {
			v, e := ParseExpect(unescape(s))
			text := []string{"value", "NoValue", "InvalidInput:" + v.Name, fmt.Sprintf("Format:%d", v.Line), "Io"}
			return text[v.Kind], e
		}},
		{"list", "-", 11, 5, func(s string) (string, error) {
			p := strings.SplitN(unescape(s), "|", 2)
			l, e := NewList(p[1], rune(p[0][0]))
			var items []string
			for v, ok := l.Next(); ok; v, ok = l.Next() {
				items = append(items, v)
			}
			return fmt.Sprintf("%d:%s", len(items), strings.Join(items, "|")), e
		}},
		{"write_repr_f64", "-", 63, 0, reprText[float64]},
	} {
		r := replayExact(t, tc.name, tc.ty, tc.run)
		t.Logf("%s: %+v", tc.name, r)
		assertTest(t, r.Rows == tc.rows && r.ErrorRows == tc.errors, r)
	}
	rows := must(fixture.Read(repoPath("tests/data/repr_f32.tsv"))).Rows
	r := runReplay(t, "write_repr_f32", "f32", rows, reprText[float32], func(row []string, v string) (bool, float64) { return v == row[4] && v == row[5], 0 })
	t.Logf("repr f32: %+v", r)
	assertTest(t, r.Rows == 40 && r.XRows == 40, r)
}

func parseText[T Float](s string) (string, error) {
	var v T
	var e error
	if is32[T]() {
		var x float32
		x, e = ParseF32(unescape(s))
		v = T(x)
	} else {
		var x float64
		x, e = ParseF64(unescape(s))
		v = T(x)
	}
	if isNan(v) {
		return "nan", e
	}
	return hex(v), e
}

func reprText[T Float](s string) (string, error) {
	var b strings.Builder
	var e error
	if is32[T]() {
		e = WriteReprF32(&b, float[float32](s))
	} else {
		e = WriteReprF64(&b, float[float64](s))
	}
	return b.String(), e
}
