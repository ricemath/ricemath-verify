package verify

import (
	"errors"
	"fmt"
	"io"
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
		{"parse_f64", "f64", 82, 28, parseText(ParseF64)},
		{"parse_f32", "f32", 82, 28, parseText(ParseF32)},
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
		{"write_repr_f64", "-", 63, 0, reprText(WriteReprF64)},
	} {
		r := replayExact(t, tc.name, tc.ty, tc.run)
		t.Logf("%s: %+v", tc.name, r)
		assertTest(t, r.Rows == tc.rows && r.ErrorRows == tc.errors, r)
	}
	rows := must(fixture.Read(repoPath("tests/data/repr_f32.tsv"))).Rows
	r := runReplay(t, "write_repr_f32", "f32", rows, reprText(WriteReprF32), func(row []string, v string) (bool, float64) { return v == row[4] && row[4] == row[5], 0 })
	t.Logf("repr f32: %+v", r)
	assertTest(t, r.Rows == 40 && r.XRows == 40, r)
}

func parseText[T Float](parse func(string) (T, error)) func(string) (string, error) {
	return func(s string) (string, error) {
		v, e := parse(unescape(s))
		if isNan(v) {
			return "nan", e
		}
		return hex(v), e
	}
}

func reprText[T Float](write func(io.Writer, T) error) func(string) (string, error) {
	return func(s string) (string, error) {
		var b strings.Builder
		e := write(&b, float[T](s))
		return b.String(), e
	}
}

type refusingWriter struct{}

func (refusingWriter) Write([]byte) (int, error) { return 0, io.ErrClosedPipe }
func TestWriterErrorsPropagate(t *testing.T) {
	assertTest(t, errors.Is(WriteReprF64(refusingWriter{}, 1), io.ErrClosedPipe) && errors.Is(WriteReprF32(refusingWriter{}, 1), io.ErrClosedPipe), "writer error")
}
