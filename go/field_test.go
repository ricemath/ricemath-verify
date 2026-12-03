package verify

import (
	"errors"
	"fmt"
	"io"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-verify-rust/go/internal/fixture"
)

func TestParseF64AndParseF32ReplaysEveryRow(t *testing.T) {
	for _, tc := range []struct {
		name, ty string
		parse    func(string) (string, error)
	}{
		{"parse_f64", "f64", func(s string) (string, error) {
			v, e := ParseF64(unescape(s))
			if isNan(v) {
				return "nan", e
			}
			return hex(v), e
		}},
		{"parse_f32", "f32", func(s string) (string, error) {
			v, e := ParseF32(unescape(s))
			if isNan(v) {
				return "nan", e
			}
			return hex(v), e
		}},
	} {
		r := replayExact(t, tc.name, tc.ty, tc.parse)
		t.Logf("%s: %+v", tc.name, r)
		assertTest(t, r.Rows == 82 && r.ErrorRows == 28 && r.XRows == 54, r)
	}
}

func TestParseExpectAndNewListReplay(t *testing.T) {
	r := replayExact(t, "parse_expect", "-", func(s string) (string, error) { v, e := ParseExpect(unescape(s)); return expectText(v), e })
	t.Logf("expect: %+v", r)
	assertTest(t, r.Rows == 17 && r.ErrorRows == 11, r)
	r = replayExact(t, "list", "-", func(s string) (string, error) {
		p := strings.SplitN(unescape(s), "|", 2)
		l, e := NewList(p[1], rune(p[0][0]))
		items := listItems(l)
		return fmt.Sprintf("%d:%s", len(items), strings.Join(items, "|")), e
	})
	t.Logf("list: %+v", r)
	assertTest(t, r.Rows == 11 && r.ErrorRows == 5, r)
}

func expectText(e Expect) string {
	switch e.Kind {
	case ExpectValue:
		return "value"
	case ExpectNoValue:
		return "NoValue"
	case ExpectInvalidInput:
		return "InvalidInput:" + e.Name
	case ExpectFormat:
		return fmt.Sprintf("Format:%d", e.Line)
	case ExpectIo:
		return "Io"
	}
	panic("bad expectation")
}

func listItems(l List) []string {
	var items []string
	for {
		v, ok := l.Next()
		if !ok {
			return items
		}
		items = append(items, v)
	}
}

func TestRepresentationsReplaysEveryRow(t *testing.T) {
	r := replayExact(t, "write_repr_f64", "-", func(s string) (string, error) {
		var b strings.Builder
		e := WriteReprF64(&b, float[float64](s))
		return b.String(), e
	})
	t.Logf("repr f64: %+v", r)
	assertTest(t, r.Rows == 63 && r.XRows == 63, r)
	table := must(fixture.Read(repoPath("tests/data/repr_f32.tsv")))
	r = runReplay(t, "write_repr_f32", "f32", table.Rows, func(s string) (string, error) {
		var b strings.Builder
		e := WriteReprF32(&b, float[float32](s))
		return b.String(), e
	}, func(row []string, v string) (bool, float64) { return v == row[4] && row[4] == row[5], 0 })
	t.Logf("repr f32: %+v", r)
	assertTest(t, r.Rows == 40 && r.XRows == 40, r)
}

func TestExpectTokensAndListProperties(t *testing.T) {
	for _, sep := range []rune{',', ';'} {
		for k := 0; k < 32; k++ {
			items := make([]string, k)
			for i := range items {
				items[i] = fmt.Sprintf("item%d", i)
			}
			text := strings.Join(items, string(sep))
			if k == 0 {
				text = "-"
			}
			assertTest(t, strings.Join(listItems(must(NewList(text, sep))), "|") == strings.Join(items, "|"), text)
		}
	}
	for _, s := range []string{"", " Value", "InvalidInput:", "InvalidInput:a-b", "InvalidInput:é", "Format:0", "Format:+1", "Format:01"} {
		_, e := ParseExpect(s)
		assertTest(t, token(e) == "InvalidInput:text", s)
	}
	for _, name := range []string{"x", "a_0", "Z9", "123"} {
		assertTest(t, must(ParseExpect("InvalidInput:"+name)) == NewExpectInvalidInput(name), name)
	}
	copied := must(NewList(" a,b;c", ','))
	first := copied
	_, _ = first.Next()
	assertTest(t, strings.Join(listItems(copied), "|") == " a|b;c" && strings.Join(listItems(first), "|") == "b;c", "copy position")
	maxLine := ^uint(0)
	s := fmt.Sprintf("Format:%d", maxLine)
	assertTest(t, must(ParseExpect(s)) == NewExpectFormat(maxLine), s)
	_, e := ParseExpect(s + "0")
	assertTest(t, e != nil, "overflow")
	for _, v := range []Expect{NewExpectValue(), NewExpectNoValue(), NewExpectInvalidInput("x"), NewExpectFormat(1), NewExpectIo()} {
		s := expectText(v)
		if s == "value" {
			s = "-"
		}
		assertTest(t, must(ParseExpect(s)) == v, s)
	}
	_, e = NewList("", '|')
	assertTest(t, token(e) == "InvalidInput:separator", e)
}

func TestFiniteRepresentationsRoundTrip(t *testing.T) {
	for _, start := range []uint64{0, 1, 0xffffffffffff0, 0x3feffffffffffff0, 0x7feffffffffffff0} {
		for offset := uint64(0); offset < 16; offset++ {
			for _, sign := range []uint64{0, 1 << 63} {
				b := (start + offset) | sign
				var out strings.Builder
				assertTest(t, WriteReprF64(&out, math.Float64frombits(b)) == nil, b)
				assertTest(t, bits(must(ParseF64(out.String()))) == b, out.String())
				if strings.Contains(out.String(), "e") {
					digits := func(s string) int {
						return len(strings.ReplaceAll(strings.TrimPrefix(strings.Split(s, "e")[0], "-"), ".", ""))
					}
					assertTest(t, digits(out.String()) == digits(strconv.FormatFloat(math.Float64frombits(b), 'e', -1, 64)), out.String())
				}
			}
		}
	}
	for i := uint32(0); i < 2000; i++ {
		b := i * (0x7f7fffff / 1999)
		x := math.Float32frombits(b)
		var pos, neg strings.Builder
		assertTest(t, WriteReprF32(&pos, x) == nil && WriteReprF32(&neg, -x) == nil, b)
		assertTest(t, bits(must(ParseF32(pos.String()))) == uint64(b) && bits(must(ParseF32(neg.String()))) == uint64(b|1<<31), pos.String())
		digits := strings.ReplaceAll(strings.Split(pos.String(), "e")[0], ".", "")
		assertTest(t, len(strings.Trim(digits, "0")) <= 9 && neg.String() == "-"+pos.String(), pos.String())
	}
	for _, start := range []uint32{0, 1, 0x007ffff0, 0x3f7ffff0, 0x7f7ffff0} {
		for offset := uint32(0); offset < 16; offset++ {
			for _, sign := range []uint32{0, 1 << 31} {
				b := (start + offset) | sign
				text := strconv.FormatFloat(float64(math.Float32frombits(b)), 'g', -1, 32)
				assertTest(t, bits(must(ParseF32(text))) == uint64(b), text)
			}
		}
	}
}

type refusingWriter struct{}

func (refusingWriter) Write([]byte) (int, error) { return 0, io.ErrClosedPipe }

type shortWriter struct{}

func (shortWriter) Write(p []byte) (int, error) { return len(p) - 1, nil }
func TestWriterErrorsPropagate(t *testing.T) {
	for _, x := range []float64{0, math.Copysign(0, -1), .1, 1e30, math.Inf(1), math.Inf(-1), math.NaN()} {
		assertTest(t, errors.Is(WriteReprF64(refusingWriter{}, x), io.ErrClosedPipe) && errors.Is(WriteReprF32(refusingWriter{}, float32(x)), io.ErrClosedPipe), x)
		assertTest(t, errors.Is(WriteReprF64(shortWriter{}, x), io.ErrShortWrite), x)
	}
}
