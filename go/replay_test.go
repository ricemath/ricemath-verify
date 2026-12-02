package verify

import (
	"errors"
	"fmt"
	"math"
	"path/filepath"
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
type (
	exactRow struct{ function, ty, args, err, value, x string }
	valueRow struct {
		function, ty, args, err string
		o, k                    float64
		x                       *float64
	}
)

func repoPath(relative string) string { return filepath.Join("..", filepath.FromSlash(relative)) }
func num(s string) float64 {
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func uintNumber(s string, base int) uint64 {
	v, err := strconv.ParseUint(s, base, 64)
	if err != nil {
		panic(err)
	}
	return v
}

// unescape accepts only the four escapes defined by the fixture format.
func unescape(s string) string {
	var out strings.Builder
	for i := 0; i < len(s); i++ {
		c := s[i]
		if c == '\\' {
			i++
			if i == len(s) {
				panic("bad escape")
			}
			v, ok := map[byte]byte{'t': '\t', 'n': '\n', 'r': '\r', '\\': '\\'}[s[i]]
			if !ok {
				panic("bad escape")
			}
			c = v
		}
		out.WriteByte(c)
	}
	return out.String()
}

func readRows(name, columns string) [][]string {
	table, err := fixture.Read(repoPath("tests/fixtures/" + name))
	if err != nil {
		panic(err)
	}
	if strings.Join(table.Columns, "\t") != columns {
		panic("bad column line")
	}
	return table.Rows
}

func exactRows() []exactRow {
	rows := readRows("exact.tsv", "function\ttype\targs\terror\tvalue\tx")
	out := make([]exactRow, 0, len(rows))
	for _, f := range rows {
		out = append(out, exactRow{f[0], f[1], f[2], f[3], unescape(f[4]), f[5]})
	}
	return out
}

func valueRows() []valueRow {
	rows := readRows("values.tsv", "function\ttype\targs\terror\to\tk\tx")
	out := make([]valueRow, 0, len(rows))
	for _, f := range rows {
		r := valueRow{function: f[0], ty: f[1], args: f[2], err: f[3], o: math.NaN(), k: math.NaN()}
		if r.err == "-" {
			r.o, r.k = num(f[4]), num(f[5])
		}
		if f[6] != "-" {
			x := num(f[6])
			r.x = &x
		}
		out = append(out, r)
	}
	return out
}

func typeName[T Float]() string {
	if is32[T]() {
		return "f32"
	}
	return "f64"
}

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
	width := 16
	if is32[T]() {
		width = 8
	}
	if !strings.HasPrefix(s, "0x") || len(s) != width+2 {
		panic("bad bits " + s)
	}
	return fromBits[T](uintNumber(s[2:], 16))
}

func floats[T Float](s string) []T {
	if s == "-" {
		return nil
	}
	parts := strings.Split(s, ",")
	out := make([]T, len(parts))
	for i, p := range parts {
		out[i] = float[T](p)
	}
	return out
}

func hex[T Float](x T) string {
	width := 16
	if is32[T]() {
		width = 8
	}
	return fmt.Sprintf("0x%0*x", width, bits(x))
}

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

func tiers[T Float](s string) []replayTier[T] {
	p := strings.Split(s, ",")
	out := make([]replayTier[T], len(p))
	for i, v := range p {
		out[i] = tier[T](v)
	}
	return out
}

func axis(s string) (bool, float64, float64) {
	p := strings.Split(s, ",")
	if len(p) != 3 || (p[0] != "linear" && p[0] != "log10") {
		panic("bad axis " + s)
	}
	return p[0] == "log10", float[float64](p[1]), float[float64](p[2])
}

type replayCase[T Float] struct {
	Index         uint64
	Input         float64
	Expected, Got T
}

func cases[T Float](s string) []replayCase[T] {
	if s == "-" {
		return nil
	}
	p := strings.Split(s, ",")
	out := make([]replayCase[T], len(p))
	for i, v := range p {
		f := strings.Split(v, ":")
		if len(f) != 4 {
			panic("bad case " + v)
		}
		out[i] = replayCase[T]{uintNumber(f[0], 10), float[float64](f[1]), float[T](f[2]), float[T](f[3])}
	}
	return out
}

func finishReplay(t replayTester, function, ty string, r replayReport, failed []string) replayReport {
	t.Helper()
	if r.Rows == 0 {
		failed = append(failed, "no rows")
	}
	if len(failed) > 0 {
		t.Errorf("failed rows of %s %s: %d\n%s", function, ty, len(failed), strings.Join(failed, "\n"))
	}
	return r
}

// replayExact compares text exactly against routes O and X, and typed error tokens.
// Every failed check is collected into one Errorf; an absent function also fails.
func replayExact(t replayTester, function, ty string, f func(string) (string, error)) replayReport {
	t.Helper()
	var r replayReport
	var failed []string
	for _, row := range exactRows() {
		if row.function != function || row.ty != ty {
			continue
		}
		r.Rows++
		got, err := f(row.args)
		switch {
		case row.err != "-" && token(err) == row.err:
			r.ErrorRows++
		case row.err == "-" && err == nil && got == row.value:
			if row.x != "-" {
				r.XRows++
				if got != row.x {
					failed = append(failed, row.args+": route X differs")
				}
			}
		default:
			failed = append(failed, fmt.Sprintf("%s: want %s %s, got %s %s", row.args, row.err, row.value, token(err), got))
		}
	}
	return finishReplay(t, function, ty, r, failed)
}

// replayValuesIn uses the RESULT type's epsilon and minimum NORMAL value, even
// when the fixture input type differs. Bounds are identical to the Rust helper:
// unit = eps*|o|+tiny, bound = k*unit; X permits bound+|x-o|. Worst is |y-o|/unit.
func replayValuesIn[R Float](t replayTester, function, ty string, f func(string) (R, error)) replayReport {
	t.Helper()
	var r replayReport
	var failed []string
	for _, row := range valueRows() {
		if row.function != function || row.ty != ty {
			continue
		}
		r.Rows++
		v, err := f(row.args)
		if row.err != "-" && token(err) == row.err {
			r.ErrorRows++
			continue
		}
		if row.err != "-" || err != nil {
			failed = append(failed, fmt.Sprintf("%s: want %s, got %s", row.args, row.err, token(err)))
			continue
		}
		y := float64(v)
		unit := float64(epsilon[R]())*math.Abs(row.o) + float64(minPositive[R]())
		bound := row.k * unit
		delta := math.Abs(y - row.o)
		r.Worst = math.Max(r.Worst, delta/unit)
		if math.IsNaN(delta) || delta > bound {
			failed = append(failed, fmt.Sprintf("%s: y %g o %g error %g of bound", row.args, y, row.o, delta/bound))
		}
		if row.x != nil {
			r.XRows++
			if math.Abs(y-*row.x) > bound+math.Abs(*row.x-row.o) {
				failed = append(failed, row.args+": route X differs")
			}
		}
	}
	return finishReplay(t, function, ty, r, failed)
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
		if len(c.messages) != 1 || !strings.HasPrefix(c.messages[0], "failed rows") {
			t.Fatal(c.messages)
		}
	}
	c := &replayCapture{}
	replayExact(c, "absent", "f64", func(string) (string, error) { return "", nil })
	if len(c.messages) != 1 {
		t.Fatal("missing rows accepted")
	}
}
