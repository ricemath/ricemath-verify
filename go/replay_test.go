package verify

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-verify-rust/go/internal/fixture"
)

type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}
type replayTester interface {
	Helper()
	Errorf(string, ...any)
}

func repoPath(relative string) string { return "../" + relative }
func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}

func demand(ok bool, message string) {
	if !ok {
		panic(message)
	}
}
func num(s string) float64                 { return must(strconv.ParseFloat(s, 64)) }
func uintNumber(s string, base int) uint64 { return must(strconv.ParseUint(s, base, 64)) }

// unescape accepts only the four escapes defined by the fixture format.
func unescape(s string) string {
	parts := strings.Split(s, "\\")
	out := parts[0]
	for i := 1; i < len(parts); i++ {
		p := parts[i]
		if p == "" && i+1 < len(parts) { out += "\\"; i++; out += parts[i]; continue }
		demand(len(p) > 0 && strings.ContainsAny(p[:1], "tnr"), "bad escape")
		out += string(map[byte]byte{'t': '\t', 'n': '\n', 'r': '\r'}[p[0]]) + p[1:]
	}
	return out
}

func readRows(name, columns string) [][]string {
	table := must(fixture.Read(repoPath("tests/fixtures/" + name)))
	demand(strings.Join(table.Columns, "\t") == columns, "bad column line")
	return table.Rows
}

func exactRows() [][]string { return readRows("exact.tsv", "function\ttype\targs\terror\tvalue\tx") }

func valueRows() [][]string { return readRows("values.tsv", "function\ttype\targs\terror\to\tk\tx") }

func typeName[T Float]() string { return "f" + strconv.Itoa(bitWidth[T]()) }

func token(err error) string {
	if err == nil {
		return "-"
	}
	var invalid *InvalidInputError
	var format *FormatError
	switch {
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.As(err, &format):
		return fmt.Sprintf("Format:%d", format.Line)
	case errors.Is(err, ErrNoValue):
		return "NoValue"
	case errors.Is(err, ErrIo):
		return "Io"
	}
	return err.Error()
}

func float[T Float](s string) T {
	width := bitWidth[T]() / 4
	demand(strings.HasPrefix(s, "0x") && len(s) == width+2, "bad bits "+s)
	return fromBits[T](uintNumber(s[2:], 16))
}

func decodeList[V any](s string, decode func(string) V) []V {
	if s == "-" {
		return nil
	}
	p := strings.Split(s, ",")
	out := make([]V, len(p))
	for i, v := range p {
		out[i] = decode(v)
	}
	return out
}
func floats[T Float](s string) []T { return decodeList(s, float[T]) }

func hex[T Float](x T) string { return fmt.Sprintf("0x%0*x", bitWidth[T]()/4, bits(x)) }

type replayTier[T Float] struct {
	Abs, Rel T
	Ulps     uint64
	IsUlps   bool
}

func tier[T Float](s string) replayTier[T] {
	p := strings.Split(s, ":")
	if len(p) == 3 && p[0] == "absrel" {
		return replayTier[T]{Abs: float[T](p[1]), Rel: float[T](p[2])}
	}
	if len(p) == 2 && p[0] == "ulps" {
		return replayTier[T]{Ulps: uintNumber(p[1], 10), IsUlps: true}
	}
	panic("bad tier " + s)
}

func tiers[T Float](s string) []replayTier[T] { return decodeList(s, tier[T]) }

func axis(s string) (bool, float64, float64) {
	p := strings.Split(s, ",")
	demand(len(p) == 3 && (p[0] == "linear" || p[0] == "log10"), "bad axis "+s)
	return p[0] == "log10", float[float64](p[1]), float[float64](p[2])
}

type replayCase[T Float] struct {
	Index         uint64
	Input         float64
	Expected, Got T
}

func cases[T Float](s string) []replayCase[T] {
	return decodeList(s, func(v string) replayCase[T] {
		f := strings.Split(v, ":")
		demand(len(f) == 4, "bad case "+v)
		return replayCase[T]{uintNumber(f[0], 10), float[float64](f[1]), float[T](f[2]), float[T](f[3])}
	})
}

// runReplay aggregates every failed row and compares errors by kind and input name.
func runReplay[V any](t replayTester, function, ty string, rows [][]string, f func(string) (V, error), compare func([]string, V) (bool, int, float64)) replayReport {
	t.Helper()
	var r replayReport
	var failed []string
	for _, row := range rows {
		if row[0] != function || row[1] != ty {
			continue
		}
		r.Rows++
		v, err := f(row[2])
		ok := token(err) == row[3]
		if row[3] != "-" && ok {
			r.ErrorRows++
		} else if row[3] == "-" && err == nil {
			var xs int
			var worst float64
			ok, xs, worst = compare(row, v)
			r.XRows += xs
			r.Worst = math.Max(r.Worst, worst)
		}
		if !ok {
			failed = append(failed, fmt.Sprintf("%s: want %v, got %v %s", row[2], row[3:], v, token(err)))
		}
	}
	if r.Rows == 0 {
		failed = append(failed, "no rows")
	}
	if len(failed) > 0 {
		t.Errorf("failed rows of %s %s: %d\n%s", function, ty, len(failed), strings.Join(failed, "\n"))
	}
	return r
}

// replayExact checks text against routes O and X without a tolerance.
func replayExact(t replayTester, function, ty string, f func(string) (string, error)) replayReport {
	return runReplay(t, function, ty, exactRows(), f, func(row []string, v string) (bool, int, float64) {
		xs := 0
		if row[5] != "-" {
			xs = 1
		}
		return v == unescape(row[4]) && (xs == 0 || v == row[5]), xs, 0
	})
}

// replayValuesIn uses the RESULT type's eps and minimum NORMAL tiny:
// unit=eps*|o|+tiny; bound=k*unit; X permits bound+|x-o|; worst=|y-o|/unit.
func replayValuesIn[R Float](t replayTester, function, ty string, f func(string) (R, error)) replayReport {
	return runReplay(t, function, ty, valueRows(), f, func(row []string, v R) (bool, int, float64) {
		y, o := toF64(v), num(row[4])
		unit := toF64(epsilon[R]())*math.Abs(o) + toF64(minPositive[R]())
		bound := num(row[5]) * unit
		delta := math.Abs(y - o)
		ok, xs := !math.IsNaN(delta) && delta <= bound, 0
		if row[6] != "-" {
			xs = 1
			x := num(row[6])
			ok = ok && math.Abs(y-x) <= bound+math.Abs(x-o)
		}
		return ok, xs, delta / unit
	})
}

func replayValues[T Float](t replayTester, function string, f func(string) (T, error)) replayReport {
	return replayValuesIn(t, function, typeName[T](), f)
}

func replayUnary[T Float, R any](t replayTester, name string, f func(T) R, text func(R) string) replayReport {
	return replayExact(t, name, typeName[T](), func(s string) (string, error) { return text(f(float[T](s))), nil })
}

func replayBinary[T Float](t replayTester, name string, f func(T, T) bool) replayReport {
	return replayExact(t, name, typeName[T](), func(s string) (string, error) { a := floats[T](s); return strconv.FormatBool(f(a[0], a[1])), nil })
}

func replayPair[T Float](t replayTester, name string, f func(T, T) (T, error)) replayReport {
	return replayExact(t, name, typeName[T](), func(s string) (string, error) { a := floats[T](s); v, err := f(a[0], a[1]); return hex(v), err })
}

func replayPairValues[T Float](t replayTester, name string, f func(T, T) (T, error)) replayReport {
	return replayValues(t, name, func(s string) (T, error) { a := floats[T](s); return f(a[0], a[1]) })
}

type replayCapture struct{ messages []string }

func (*replayCapture) Helper() {}
func (c *replayCapture) Errorf(format string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, a...))
}

func TestReplayRejectsWrongResultsAndMissingRows(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		c := &replayCapture{}
		replayPair(c, "abs_error", func(e, g float64) (float64, error) { v, err := AbsError(e, g); return v * factor, err })
		assertTest(t, len(c.messages) == 1 && strings.HasPrefix(c.messages[0], "failed rows"), c.messages)
	}
	c := &replayCapture{}
	replayExact(c, "absent", "f64", func(string) (string, error) { return "", nil })
	assertTest(t, len(c.messages) == 1, "missing rows accepted")
}

func TestReplayDecodersAndFloatHelpers(t *testing.T) {
	assertTest(t, unescape("a\\tb\\n\\\\\\r") == "a\tb\n\\\r", "escapes")
	ts := tiers[float32]("absrel:" + hex(float32(0)) + ":" + hex(float32(1)) + ",ulps:4")
	assertTest(t, ts[0].Abs == 0 && ts[0].Rel == 1 && ts[1].IsUlps && ts[1].Ulps == 4, ts)
	log, lo, hi := axis("log10," + hex(1.) + "," + hex(2.))
	assertTest(t, log && lo == 1 && hi == 2, "axis")
	cs := cases[float64]("3:" + hex(1.) + ":" + hex(0.) + ":" + hex(math.Copysign(0, -1)))
	assertTest(t, cs[0].Index == 3 && cs[0].Input == 1 && bits(cs[0].Expected) == 0 && isSignNegative(cs[0].Got) && len(cases[float32]("-")) == 0 && len(floats[float32]("-")) == 0, cs)
	m, e := frexp(float32(-.375))
	assertTest(t, m == -.75 && e == -1 && sqrt(float32(2.25)) == 1.5 && bits(ldexp(float32(.5), -148)) == 1, "float32 helpers")
	assertTest(t, bits(fromBits[float32](0x13f800000)) == bits(float32(1)) && epsilon[float32]() == 0x1p-23 && epsilon[float64]() == 0x1p-52, "constants and bits")
}
