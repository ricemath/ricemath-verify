package verify

import (
	"os"
	"strconv"
	"strings"
	"testing"
)

func TestSignedUlpErrorAndMaxUlpErrorData(t *testing.T) {
	rows := 0
	for _, line := range strings.Split(string(must(os.ReadFile(repoPath(t, "tests/data/fractional_signed.tsv")))), "\n") {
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
	assertTest(t, token(err) == strings.ReplaceAll(r[7], "ok", "-"), r, err)
	if err != nil {
		return
	}
	assertTest(t, y == float[float64](r[3]) && (r[4] == "-" || y == float[float64](r[4])), r, y)
}
