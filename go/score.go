package verify

import (
	"fmt"
	"io"
	"math"
	"slices"
)

// GrowthFit fits log2(error)=p*log2(size)+c by centered least squares in float64,
// returning dimensionless p and c rounded to T. InvalidInputError checks sizes
// (at least two finite positive values), errors (same length, finite positive),
// then sizes not all equal. NoValueError means either rounded result is nonfinite.
func GrowthFit[T Float](sizes, errors []T) (T, T, error) {
	if len(sizes) < 2 || !growthPositive(sizes) {
		return 0, 0, &InvalidInputError{Name: "sizes", Reason: "need at least two finite positive sizes"}
	}
	if len(errors) != len(sizes) || !growthPositive(errors) {
		return 0, 0, &InvalidInputError{Name: "errors", Reason: "need one finite positive error per size"}
	}
	if growthAllEqual(sizes) {
		return 0, 0, &InvalidInputError{Name: "sizes", Reason: "must not all be equal"}
	}
	var us, ws, count float64
	for i, n := range sizes {
		us += growthLog2(float64(n))
		ws += growthLog2(float64(errors[i]))
		count++
	}
	ubar, wbar := us/count, ws/count
	var numerator, denominator float64
	for i, n := range sizes {
		u := growthLog2(float64(n)) - ubar
		w := growthLog2(float64(errors[i])) - wbar
		numerator += float64(u * w)
		denominator += float64(u * u)
	}
	p := numerator / denominator
	slope, err := finiteValue(T(p))
	if err != nil {
		return 0, 0, err
	}
	intercept, err := finiteValue(T(wbar - float64(p*ubar)))
	if err != nil {
		return 0, 0, err
	}
	return slope, intercept, nil
}

func growthPositive[T Float](values []T) bool {
	for _, v := range values {
		if !isFinite(v) || v <= 0 {
			return false
		}
	}
	return true
}

func growthAllEqual[T Float](values []T) bool {
	for _, v := range values {
		if v != values[0] {
			return false
		}
	}
	return true
}

func growthLog2(x float64) float64 {
	// Normalize subnormals before the platform logarithm, preserving the exponent.
	if x < 0x1p-1022 {
		return math.Log2(x*0x1p52) - 52
	}
	return math.Log2(x)
}

// Score counts first-passing tolerance tiers and ULP-error histogram cells.
// Counts saturate at MaxUint64 cases; maxima retain the first case index on ties.
// Absolute error has input units; ULP distance counts representable steps.
// NewScore validates tiers; Add accepts every input without errors.
type Score[T Float] struct {
	tiers                                    []Tolerance[T]
	histogram                                Histogram[T]
	cases, failed, classMismatches, unscored uint64
	passed                                   []uint64
	maxUlps                                  uint64
	maxUlpsIndex                             uint64
	maxUlpsSet                               bool
	maxAbs                                   T
	maxAbsIndex                              uint64
	maxAbsSet                                bool
}

func cloneScoreHistogram[T Float](h *Histogram[T]) Histogram[T] {
	cloned := *h
	cloned.cells = slices.Clone(h.cells)
	return cloned
}

// NewScore starts zero score counts, preserving existing histogram case counts.
// Tiers and histogram are copied. InvalidInputError names tiers for an empty
// list, invalid AbsRel bounds, or an unknown kind; nil histogram names histogram.
func NewScore[T Float](tiers []Tolerance[T], histogram *Histogram[T]) (*Score[T], error) {
	if len(tiers) == 0 {
		return nil, &InvalidInputError{Name: "tiers", Reason: "must not be empty"}
	}
	for _, tier := range tiers {
		switch tier.Kind {
		case ToleranceAbsRel:
			if _, err := NewAbsRel(tier.Abs, tier.Rel); err != nil {
				return nil, &InvalidInputError{Name: "tiers", Reason: "bounds must be finite and not below 0"}
			}
		case ToleranceUlps:
		default:
			return nil, &InvalidInputError{Name: "tiers", Reason: "unknown kind"}
		}
	}
	if histogram == nil {
		return nil, &InvalidInputError{Name: "histogram", Reason: "must not be nil"}
	}
	return &Score[T]{tiers: slices.Clone(tiers), histogram: cloneScoreHistogram(histogram), passed: make([]uint64, len(tiers))}, nil
}

// Add counts one case, class mismatch, first passing tier (or failure/unscored),
// largest ULP distance and absolute error, then histogram cell. Every input is
// accepted; counts saturate, equal errors keep their first index. No errors.
func (s *Score[T]) Add(index uint64, input float64, expected, got T) {
	s.cases = histogramSaturatingAdd(s.cases, 1)
	if !ClassMatch(expected, got) {
		s.classMismatches = histogramSaturatingAdd(s.classMismatches, 1)
	}
	tier, pass, err := FirstPassing(s.tiers, expected, got)
	switch {
	case err != nil:
		s.unscored = histogramSaturatingAdd(s.unscored, 1)
	case pass:
		s.passed[tier] = histogramSaturatingAdd(s.passed[tier], 1)
	default:
		s.failed = histogramSaturatingAdd(s.failed, 1)
	}
	d, ok := UlpDistance(expected, got)
	var distance *uint64
	if ok {
		distance = &d
		if !s.maxUlpsSet || d > s.maxUlps {
			s.maxUlps, s.maxUlpsIndex, s.maxUlpsSet = d, index, true
		}
	}
	if a, err := AbsError(expected, got); err == nil && (!s.maxAbsSet || a > s.maxAbs) {
		s.maxAbs, s.maxAbsIndex, s.maxAbsSet = a, index, true
	}
	s.histogram.Add(input, distance)
}

// Cases returns added cases, saturated at MaxUint64; no errors.
func (s *Score[T]) Cases() uint64 { return s.cases }

// Passed returns cases whose first passing tier equals tier, or zero outside the list; no errors.
func (s *Score[T]) Passed(tier int) uint64 {
	if tier < 0 || tier >= len(s.passed) {
		return 0
	}
	return s.passed[tier]
}

// Failed returns cases passing no tier, saturated at MaxUint64; no errors.
func (s *Score[T]) Failed() uint64 { return s.failed }

// ClassMismatches returns cases failing ClassMatch, saturated at MaxUint64; no errors.
func (s *Score[T]) ClassMismatches() uint64 { return s.classMismatches }

// Unscored returns cases whose tolerance check errors, saturated at MaxUint64; no errors.
func (s *Score[T]) Unscored() uint64 { return s.unscored }

// MaxUlps returns the largest distance in ULP steps, its first index, and whether set; no errors.
func (s *Score[T]) MaxUlps() (uint64, uint64, bool) { return s.maxUlps, s.maxUlpsIndex, s.maxUlpsSet }

// MaxAbs returns the largest absolute error in input units, its first index, and whether set; no errors.
func (s *Score[T]) MaxAbs() (T, uint64, bool) { return s.maxAbs, s.maxAbsIndex, s.maxAbsSet }

// Tiers returns a copy of the ordered bounds (absolute input units, relative unitless, ULP steps); no errors.
func (s *Score[T]) Tiers() []Tolerance[T] { return slices.Clone(s.tiers) }

// Histogram returns a copy of the ULP-error versus input histogram, in cases; no errors.
func (s *Score[T]) Histogram() *Histogram[T] { h := cloneScoreHistogram(&s.histogram); return &h }

type scoreSummaryWriter struct {
	w   io.Writer
	err error
}

func (w *scoreSummaryWriter) print(format string, args ...any) {
	if w.err == nil {
		_, w.err = fmt.Fprintf(w.w, format, args...)
	}
}

// WriteSummary writes one line without newline: case/tier counts, maxima with
// first indices (absolute error as T bits), and nonzero histogram cells in input
// then error order. Unset maxima or empty cells use a dash. Returns writer errors.
func WriteSummary[T Float](w io.Writer, score *Score[T]) error {
	out := scoreSummaryWriter{w: w}
	out.print("cases=%d;passed=", score.cases)
	separator := ""
	for _, count := range score.passed {
		out.print("%s%d", separator, count)
		separator = ","
	}
	out.print(";failed=%d;class=%d;unscored=%d;max_ulps=", score.failed, score.classMismatches, score.unscored)
	if score.maxUlpsSet {
		out.print("%d@%d", score.maxUlps, score.maxUlpsIndex)
	} else {
		out.print("-")
	}
	out.print(";max_abs=")
	if score.maxAbsSet {
		out.print("0x%0*x@%d", bitWidth[T]()/4, bits(score.maxAbs), score.maxAbsIndex)
	} else {
		out.print("-")
	}
	out.print(";cells=")
	h := &score.histogram
	separator = ""
	for i := range h.xBins {
		for j := range h.yBins {
			if count := h.Cell(i, j); count > 0 {
				out.print("%s%d:%d:%d", separator, i, j, count)
				separator = ","
			}
		}
	}
	if separator == "" {
		out.print("-")
	}
	out.print(";under=%d;over=%d;nan=%d", h.Under(), h.Over(), h.Nan())
	return out.err
}
