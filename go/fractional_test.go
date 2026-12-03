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
		if r[7] != "ok" {
			counts[3]++
		} else if r[0] == "max_ulp_error" {
			counts[2]++
		} else if r[1] == "f64" {
			counts[0]++
		} else {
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
	bound := k * (toF64(epsilon[T]())*math.Abs(o) + 0x1p-1022)
	assertTest(t, math.Abs(y-o) <= bound, r, y)
	if r[4] != "-" {
		x := float[float64](r[4])
		assertTest(t, math.Abs(y-x) <= bound+math.Abs(x-o), r, y)
	}
}
