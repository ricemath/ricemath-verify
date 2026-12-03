package verify

import (
	"errors"
	"math"
	"strconv"
	"testing"
)

func TestUlpReplaysEveryRow(t *testing.T) { ulpReplays[float64](t); ulpReplays[float32](t) }
func ulpReplays[T Float](t *testing.T) {
	r := replayExact(t, "ulp_distance", typeName[T](), func(s string) (string, error) {
		a := floats[T](s)
		d, ok := UlpDistance(a[0], a[1])
		if !ok {
			return "none", nil
		}
		return strconv.FormatUint(d, 10), nil
	})
	t.Logf("distance %s: %+v", typeName[T](), r)
	assertTest(t, r.Rows == 864 && r.XRows == map[bool]int{true: 121, false: 108}[is32[T]()], r)
	r = replayExact(t, "ulp_size", typeName[T](), func(s string) (string, error) { v, e := UlpSize(float[T](s)); return hex(v), e })
	t.Logf("size %s: %+v", typeName[T](), r)
	assertTest(t, r.Rows == 68 && r.ErrorRows == 8 && r.XRows == map[bool]int{true: 58, false: 60}[is32[T]()], r)
	for _, row := range exactRows() {
		if row[0] != "ulp_distance" || row[1] != typeName[T]() {
			continue
		}
		a := floats[T](row[2])
		d, ok := UlpDistance(a[0], a[1])
		e, valid := UlpDistance(a[1], a[0])
		assertTest(t, d == e && ok == valid, row)
		assertTest(t, !ok || d != 0 || bits(a[0]) == bits(a[1]) || (a[0] == 0 && a[1] == 0), row)
	}
}

func nextUp[T Float](x T) T {
	if x == 0 {
		return fromBits[T](1)
	}
	if isSignNegative(x) {
		return fromBits[T](bits(x) - 1)
	}
	return fromBits[T](bits(x) + 1)
}

func walkUlp[T Float](t *testing.T, start T, steps uint64) {
	x := start
	for k := uint64(1); k <= steps; k++ {
		x = nextUp(x)
		d, ok := UlpDistance(start, x)
		assertTest(t, ok && d == k, start, x, k)
	}
}

func TestUlpEdgesAndNextUp(t *testing.T) {
	walkUlp(t, -math.Float64frombits(3), 6)
	walkUlp(t, math.Float32frombits(0x007ffffe), 4)
	walkUlp(t, 1.-2*0x1p-52, 4)
	walkUlp(t, math.Float32frombits(0x7f7ffffd), 2)
	walkUlp(t, -math.MaxFloat64, 3)
	d, ok := UlpDistance(-math.MaxFloat64, math.MaxFloat64)
	assertTest(t, ok && d == 0xffdffffffffffffe, d)
	for _, x := range []float64{1, 3, 1e-310, 0x1p-1022, 1e300, -7.5} {
		assertTest(t, must(UlpSize(x)) == nextUp(math.Abs(x))-math.Abs(x), x)
	}
	assertTest(t, bits(must(UlpSize(float32(math.Copysign(0, -1))))) == 1, "zero")
	assertTest(t, must(UlpSize(float32(math.MaxFloat32))) == 0x1p104 && must(UlpSize(math.MaxFloat64)) == 0x1p971, "max")
	assertTest(t, bits(must(UlpSize(0x1p-1021))) == 2, "binade")
	for _, x := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := UlpSize(x)
		var invalid *InvalidInputError
		assertTest(t, errors.As(err, &invalid) && invalid.Name == "x", err)
	}
}
