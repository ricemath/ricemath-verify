package verify

import (
	"math"
	"reflect"
)

// Abs, bit conversions, frexp and finite/sign predicates are exact, as in libm.
// Sqrt is correctly rounded for both widths (float32 inputs widen exactly).
// Go math uses other algorithms than libm; float32 ldexp is computed in float64
// then narrowed. Scaling is exact except at overflow or subnormal rounding.
func bitWidth[T Float]() int { return reflect.TypeFor[T]().Bits() }
func is32[T Float]() bool    { return bitWidth[T]() == 32 }

func epsilon[T Float]() T {
	return fromF64[T](map[bool]float64{true: 0x1p-23, false: 0x1p-52}[is32[T]()])
}

func minPositive[T Float]() T {
	return fromF64[T](map[bool]float64{true: 0x1p-126, false: 0x1p-1022}[is32[T]()])
}
func fromF64[T Float](v float64) T { return T(v) }
func toF64[T Float](x T) float64   { return float64(x) }
func bits[T Float](x T) uint64 {
	if is32[T]() {
		return uint64(math.Float32bits(float32(x)))
	}
	return math.Float64bits(float64(x))
}

func fromBits[T Float](b uint64) T {
	if is32[T]() {
		return T(math.Float32frombits(uint32(b & 0xffffffff)))
	}
	return T(math.Float64frombits(b))
}
func abs[T Float](x T) T               { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T              { return T(math.Sqrt(float64(x))) }
func frexp[T Float](x T) (T, int)      { m, e := math.Frexp(float64(x)); return T(m), e }
func ldexp[T Float](x T, e int) T      { return T(math.Ldexp(float64(x), e)) }
func isFinite[T Float](x T) bool       { return !isNan(x) && !math.IsInf(float64(x), 0) }
func isNan[T Float](x T) bool          { return math.IsNaN(float64(x)) }
func isSignNegative[T Float](x T) bool { return math.Signbit(float64(x)) }
