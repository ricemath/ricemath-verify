package verify

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func TestUlpReplaysEveryRowAndUlpError(t *testing.T) { ulpReplays[float64](t); ulpReplays[float32](t) }

func ulpReplays[T Float](t *testing.T) {
	r := replayPair(t, "ulp_distance", func(a, b T) (string, error) {
		d, ok := UlpDistance(a, b)
		if !ok {
			return "none", nil
		}
		return strconv.FormatUint(d, 10), nil
	}, func(s string) string { return s })
	t.Logf("distance %s: %+v", typeName[T](), r)
	assertTest(t, r.Rows == 864, r)
	r = replayExact(t, "ulp_size", typeName[T](), func(s string) (string, error) { v, e := UlpSize(float[T](s)); return hex(v), e })
	t.Logf("size %s: %+v", typeName[T](), r)
	assertTest(t, r.Rows == 68 && r.ErrorRows == 8, r)
	for _, x := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
		_, err := UlpSize(x)
		var invalid *InvalidInputError
		assertTest(t, errors.As(err, &invalid) && invalid.Name == "x", err)
	}
	r = runReplay(t, "ulp_error", typeName[T](), valueRows(), func(s string) (float64, error) {
		p := strings.Split(s, ",")
		return UlpError(float[float64](p[0]), float[T](p[1]))
	}, compareValues[float64])
	t.Logf("ulp error %s: %+v", typeName[T](), r)
	assertTest(t, r.Rows == 51, r)
}
