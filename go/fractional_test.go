package verify

import (
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func TestUlpErrorReplaysEveryRow(t *testing.T) {
	fractionalReplay[float64](t)
	fractionalReplay[float32](t)
}

func fractionalReplay[T Float](t *testing.T) {
	r := runReplay(t, "ulp_error", typeName[T](), valueRows(), func(s string) (float64, error) {
		p := strings.Split(s, ",")
		return UlpError(float[float64](p[0]), float[T](p[1]))
	}, compareValues[float64])
	t.Logf("ulp error %s: %+v", typeName[T](), r)
	assertTest(t, r.Rows == 51 && r.ErrorRows == map[bool]int{false: 4, true: 3}[is32[T]()] && r.XRows == map[bool]int{false: 47, true: 41}[is32[T]()], r)
}

func TestSignedUlpErrorAndMaxUlpErrorData(t *testing.T) {
	data := must(os.ReadFile(repoPath("tests/data/fractional_signed.tsv")))
	counts := [4]int{}
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		r := strings.Split(line, "\t")
		assertTest(t, len(r) == 8, line)
		switch {
		case r[7] != "ok":
			counts[3]++
		case r[0] == "max_ulp_error":
			counts[2]++
		case r[1] == "f64":
			counts[0]++
		default:
			counts[1]++
		}
		if r[1] == "f64" {
			signedRow[float64](t, r)
		} else {
			signedRow[float32](t, r)
		}
	}
	t.Logf("signed and vector replay counts: %v", counts)
	assertTest(t, counts == [4]int{34, 31, 12, 10}, counts)
}

func signedRow[T Float](t *testing.T, r []string) {
	var y float64
	var index int
	var err error
	if r[0] == "signed_ulp_error" {
		p := strings.Split(r[2], ",")
		o, g := float[float64](p[0]), float[T](p[1])
		y, err = SignedUlpError(o, g)
		if err == nil {
			assertTest(t, bits(math.Abs(y)) == bits(must(UlpError(o, g))), r)
			reflected := float64(2*o) - toF64(g)
			if !is32[T]() && o != 0 && math.Signbit(toF64(g)) == math.Signbit(o) && math.Abs(o) <= math.Abs(toF64(g)) && math.Abs(toF64(g)) <= 4*math.Abs(o) {
				assertTest(t, must(SignedUlpError(o, T(reflected))) == -y, r)
			}
		}
	} else {
		p := strings.Split(r[2], "|")
		o, g := floats[float64](p[0]), floats[T](p[1])
		y, index, err = MaxUlpError(o, g)
		if err == nil {
			best, first := must(UlpError(o[0], g[0])), 0
			for i := range o {
				e := must(UlpError(o[i], g[i]))
				if e > best {
					best, first = e, i
				}
			}
			assertTest(t, y == best && index == first && strconv.Itoa(index) == r[6], r)
		}
	}
	want := r[7]
	if want == "ok" {
		want = "-"
	}
	assertTest(t, token(err) == want, r, err)
	if err != nil {
		return
	}
	o := float[float64](r[3])
	k := float[float64](r[5])
	bound := k * (float64(toF64(epsilon[T]())*math.Abs(o)) + 0x1p-1022)
	assertTest(t, math.Abs(y-o) <= bound, r, y)
	if r[4] != "-" {
		x := float[float64](r[4])
		assertTest(t, math.Abs(y-x) <= bound+math.Abs(x-o), r, y)
	}
}

func TestFractionalProperties(t *testing.T) {
	fractionalProperties[float64](t)
	fractionalProperties[float32](t)
}

func fractionalProperties[T Float](t *testing.T) {
	maximum := T(math.MaxFloat32)
	if !is32[T]() {
		maximum = fromF64[T](math.MaxFloat64)
	}
	for _, x := range []T{0, T(math.Copysign(0, -1)), fromBits[T](1), -fromBits[T](1), minPositive[T](), T(.1), 1, -maximum, maximum} {
		assertTest(t, must(UlpError(toF64(x), x)) == 0, x)
	}
	for _, start := range []T{fromBits[T](2), 1.5, 7.25, maximum} {
		for offset := uint64(1); offset <= 32; offset++ {
			x := fromBits[T](bits(start) - 1 + offset)
			if !isFinite(x) {
				break
			}
			up := fromBits[T](bits(x) + 1)
			if isFinite(up) {
				assertTest(t, must(UlpError(toF64(x), up)) == 1, x)
			}
			down := fromBits[T](bits(x) - 1)
			assertTest(t, must(UlpError(-toF64(x), -down)) == 1, x)
		}
	}
	for _, o := range []float64{0, math.Copysign(0, -1), 1e-40, .1, 1, 3.25, toF64(maximum)} {
		for _, g := range []T{0, T(o), -maximum, maximum} {
			a, e := UlpError(o, g)
			b, f := UlpError(-o, -g)
			assertTest(t, a == b && token(e) == token(f), o, g)
		}
	}
}

func TestF32UlpErrorArithmeticSpacingAndRounding(t *testing.T) {
	for _, x := range []float32{0, math.Float32frombits(1), math.Float32frombits(0x007fffff), 0x1p-126, .5, 1, 3.25, math.MaxFloat32} {
		u := float64(must(UlpSize(x)))
		for _, o := range []float64{float64(x), -float64(x)} {
			for _, g := range []float32{0, x, -x, 1.5, -math.MaxFloat32, math.MaxFloat32} {
				assertTest(t, must(UlpError(o, g)) == math.Abs(float64(g)-o)/u, x, o, g)
			}
		}
	}
	for _, exponent := range []int{-125, -60, -1, 0, 30, 126} {
		x := float32(math.Ldexp(1.5, exponent))
		u := float64(must(UlpSize(x)))
		for _, fraction := range []float64{-.5, -.25, 0, .25, .5} {
			o := float64(fraction*u) + float64(x)
			assertTest(t, must(UlpError(o, float32(o))) <= .5, o)
		}
	}
	for _, exponent := range []int{-100, 0, 100} {
		edge := math.Ldexp(1, exponent)
		o := math.Float64frombits(bits(edge) - 1)
		g := float32(edge)
		below := math.Float32frombits(math.Float32bits(g) - 1)
		assertTest(t, must(UlpError(o, g)) == (edge-o)/float64(must(UlpSize(below))), exponent)
	}
}

func TestSignedUlpErrorInputOrderAndMaxUlpErrorTies(t *testing.T) {
	for _, o := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), math.MaxFloat64} {
		_, e := UlpError(o, float32(math.NaN()))
		_, f := SignedUlpError(o, float32(math.NaN()))
		assertTest(t, token(e) == "InvalidInput:oracle" && token(f) == token(e), o)
	}
	for _, g := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, e := UlpError(1, g)
		_, f := SignedUlpError(1, g)
		assertTest(t, token(e) == "InvalidInput:got" && token(f) == token(e), g)
	}
	for _, o := range []float64{math.MaxFloat64, 0} {
		_, e := UlpError(o, -math.MaxFloat64)
		_, f := SignedUlpError(o, -math.MaxFloat64)
		assertTest(t, token(e) == "NoValue" && token(f) == token(e), o)
	}
	for _, tc := range []struct {
		o, g []float64
		want string
	}{
		{nil, nil, "InvalidInput:oracle"},
		{nil, []float64{1}, "InvalidInput:oracle"},
		{[]float64{math.NaN()}, nil, "InvalidInput:got"},
		{[]float64{1, math.NaN()}, []float64{math.Inf(1), 1}, "InvalidInput:got"},
		{[]float64{math.NaN()}, []float64{math.Inf(1)}, "InvalidInput:oracle"},
	} {
		_, _, e := MaxUlpError(tc.o, tc.g)
		assertTest(t, token(e) == tc.want, tc, e)
	}
	y, i, e := MaxUlpError([]float64{1, 1, 1}, []float64{1, 1 + 0x1p-52, 1 + 0x1p-52})
	assertTest(t, e == nil && y == 1 && i == 1, y, i, e)
	y, i, e = MaxUlpError([]float64{0, 0}, []float64{0, math.Copysign(0, -1)})
	assertTest(t, e == nil && y == 0 && i == 0, y, i, e)
}
