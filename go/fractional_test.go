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
	assertTest(t, r.Rows == 51, r)
}

func TestSignedUlpErrorAndMaxUlpErrorData(t *testing.T) {
	rows := 0
	for _, line := range strings.Split(string(must(os.ReadFile(repoPath("tests/data/fractional_signed.tsv")))), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		r := strings.Split(line, "\t")
		if r[1] == "f64" {
			signedRow[float64](t, r)
		} else {
			signedRow[float32](t, r)
		}
		rows++
	}
	t.Logf("signed and vector replay: %d rows", rows)
	assertTest(t, rows == 87, rows)
}

func signedRow[T Float](t *testing.T, r []string) {
	var y float64
	var index int
	var err error
	if r[0] == "signed_ulp_error" {
		p := strings.Split(r[2], ",")
		y, err = SignedUlpError(float[float64](p[0]), float[T](p[1]))
	} else {
		p := strings.Split(r[2], "|")
		y, index, err = MaxUlpError(floats[float64](p[0]), floats[T](p[1]))
		assertTest(t, err != nil || strconv.Itoa(index) == r[6], r)
	}
	want := strings.ReplaceAll(r[7], "ok", "-")
	assertTest(t, token(err) == want, r, err)
	if err != nil {
		return
	}
	o, k := float[float64](r[3]), float[float64](r[5])
	bound := k * (float64(toF64(epsilon[T]())*math.Abs(o)) + 0x1p-1022)
	assertTest(t, math.Abs(y-o) <= bound, r, y)
	if r[4] != "-" {
		x := float[float64](r[4])
		assertTest(t, math.Abs(y-x) <= bound+math.Abs(x-o), r, y)
	}
}
