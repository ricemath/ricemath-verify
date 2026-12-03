package verify

import (
	"math"
	"math/big"
	mathbits "math/bits"
)

// AxisKind selects equal-width input or log10 bins; dimensionless, with no errors.
type AxisKind uint8

const (
	// AxisLinear uses t=(x-lo)/(hi-lo); dimensionless, validated by NewXBin.
	AxisLinear AxisKind = iota
	// AxisLog10 uses t=(log10(x)-log10(lo))/(log10(hi)-log10(lo)); dimensionless, validated by NewXBin.
	AxisLog10
)

// Axis holds inclusive bounds in input units. NewXBin checks finite lo, hi and increasing bounds.
type Axis struct {
	Kind   AxisKind
	Lo, Hi float64
}

// NewLinearAxis stores bounds for equal-width bins, in input units; validation is deferred to NewXBin.
func NewLinearAxis(lo, hi float64) Axis { return Axis{Kind: AxisLinear, Lo: lo, Hi: hi} }

// NewLog10Axis stores bounds for equal log10-width bins, in input units; validation is deferred to NewXBin.
func NewLog10Axis(lo, hi float64) Axis { return Axis{Kind: AxisLog10, Lo: lo, Hi: hi} }

// XBinKind identifies an input bin or an outside class; dimensionless, with no errors.
type XBinKind uint8

const (
	// XBinBin identifies a zero-based input bin; dimensionless, with no errors.
	XBinBin XBinKind = iota
	// XBinUnder identifies x<lo; dimensionless, with no errors.
	XBinUnder
	// XBinOver identifies x>hi; dimensionless, with no errors.
	XBinOver
	// XBinNan identifies NaN input; dimensionless, with no errors.
	XBinNan
)

// XBin holds a dimensionless bin index when Kind is XBinBin; other kinds ignore Index. No errors.
type XBin struct {
	Kind  XBinKind
	Index int
}

// NewXBinBin stores a zero-based bin index, dimensionless, without validation or errors.
func NewXBinBin(index int) XBin { return XBin{Kind: XBinBin, Index: index} }

// NewXBinUnder represents x<lo, dimensionless, without errors.
func NewXBinUnder() XBin { return XBin{Kind: XBinUnder} }

// NewXBinOver represents x>hi, dimensionless, without errors.
func NewXBinOver() XBin { return XBin{Kind: XBinOver} }

// NewXBinNan represents a NaN input, dimensionless, without errors.
func NewXBinNan() XBin { return XBin{Kind: XBinNan} }

func histogramEnds(a Axis) error {
	if !isFinite(a.Lo) {
		return &InvalidInputError{Name: "lo", Reason: "must be finite"}
	}
	if a.Kind == AxisLog10 && a.Lo <= 0 {
		return &InvalidInputError{Name: "lo", Reason: "must be greater than 0"}
	}
	if !isFinite(a.Hi) {
		return &InvalidInputError{Name: "hi", Reason: "must be finite"}
	}
	if a.Hi <= a.Lo {
		return &InvalidInputError{Name: "hi", Reason: "must be greater than lo"}
	}
	if a.Kind == AxisLinear && !isFinite(a.Hi-a.Lo) {
		return &InvalidInputError{Name: "hi", Reason: "hi - lo must be finite"}
	}
	if a.Kind != AxisLinear && a.Kind != AxisLog10 {
		return &InvalidInputError{Name: "axis", Reason: "unknown kind"}
	}
	return nil
}

func histogramXCount(bins int) error {
	if bins < 1 || bins > 65536 {
		return &InvalidInputError{Name: "bins", Reason: "must be from 1 to 65536"}
	}
	return nil
}

// Normalize subnormals before the platform logarithm, preserving their exponent.
func histogramLog10(x float64) float64 {
	if x < 0x1p-1022 {
		return math.Log10(x*0x1p52) - float64(52*math.Log10(2))
	}
	return math.Log10(x)
}

// NewXBin returns floor(t*bins), clamped to [0,bins-1], or an outside class; the index is dimensionless.
// It checks axis lo, hi, then 1<=bins<=65536, returning InvalidInputError with the first input name.
// Linear t=(x-lo)/(hi-lo); log10 t=(log10(x)-log10(lo))/(log10(hi)-log10(lo)). The upper end is the last bin.
func NewXBin(axis Axis, bins int, x float64) (XBin, error) {
	if err := histogramEnds(axis); err != nil {
		return XBin{}, err
	}
	if err := histogramXCount(bins); err != nil {
		return XBin{}, err
	}
	if math.IsNaN(x) {
		return NewXBinNan(), nil
	}
	if x < axis.Lo {
		return NewXBinUnder(), nil
	}
	if x > axis.Hi {
		return NewXBinOver(), nil
	}
	t := 1.0
	if x < axis.Hi {
		if axis.Kind == AxisLinear {
			t = (x - axis.Lo) / (axis.Hi - axis.Lo)
		} else {
			start := histogramLog10(axis.Lo)
			t = (histogramLog10(x) - start) / (histogramLog10(axis.Hi) - start)
		}
	}
	i := math.Floor(t * float64(bins))
	// Rust max ignores a NaN operand; Go math.Max propagates it.
	if math.IsNaN(i) || i < 0 {
		i = 0
	}
	i = math.Min(i, float64(bins-1))
	return NewXBinBin(int(i)), nil
}

// ErrorBin returns min(bit_length(*ulps),bins-2), or bins-1 for nil (no finite ULP distance).
// The index is dimensionless. InvalidInputError names bins unless 3<=bins<=66.
func ErrorBin(bins int, ulps *uint64) (int, error) {
	if bins < 3 || bins > 66 {
		return 0, &InvalidInputError{Name: "bins", Reason: "must be from 3 to 66"}
	}
	if ulps == nil {
		return bins - 1, nil
	}
	return min(mathbits.Len64(*ulps), bins-2), nil
}

// Histogram counts cases by input and ULP-error bin, saturating each count at MaxUint64.
// T selects the scored float type; input axes remain float64. Construct with NewHistogram for validated dimensions.
type Histogram[T Float] struct {
	axis             Axis
	cells            []uint64
	xBins, yBins     int
	under, over, nan uint64
}

// NewHistogram returns zero counts on axis, with xBins*yBins cells, in cases.
// InvalidInputError checks lo, hi, then xBins (1..65536) and yBins (3..66), both named bins.
func NewHistogram[T Float](axis Axis, xBins, yBins int) (*Histogram[T], error) {
	if err := histogramEnds(axis); err != nil {
		return nil, err
	}
	if err := histogramXCount(xBins); err != nil {
		return nil, err
	}
	if _, err := ErrorBin(yBins, nil); err != nil {
		return nil, err
	}
	return &Histogram[T]{axis: axis, cells: make([]uint64, xBins*yBins), xBins: xBins, yBins: yBins}, nil
}

func histogramSaturatingAdd(a, b uint64) uint64 {
	if b > math.MaxUint64-a {
		return math.MaxUint64
	}
	return a + b
}

// Add increments the selected cell or outside count by one case, saturating at MaxUint64; no errors.
// A nil ulps means no finite ULP distance. A zero-value histogram ignores additions, like an invalid Rust bin lookup.
func (h *Histogram[T]) Add(x float64, ulps *uint64) {
	b, err := NewXBin(h.axis, h.xBins, x)
	if err != nil {
		return
	}
	var count *uint64
	switch b.Kind {
	case XBinBin:
		j, err := ErrorBin(h.yBins, ulps)
		if err != nil {
			return
		}
		count = &h.cells[b.Index*h.yBins+j]
	case XBinUnder:
		count = &h.under
	case XBinOver:
		count = &h.over
	case XBinNan:
		count = &h.nan
	}
	if count != nil {
		*count = histogramSaturatingAdd(*count, 1)
	}
}

// Axis returns the inclusive input range and scale, in input units; no errors.
func (h *Histogram[T]) Axis() Axis { return h.axis }

// Cell returns cases at zero-based (i,j), or zero outside the grid; no errors.
func (h *Histogram[T]) Cell(i, j int) uint64 {
	if i < 0 || j < 0 || i >= h.xBins || j >= h.yBins {
		return 0
	}
	return h.cells[i*h.yBins+j]
}

// Under returns the count of x<lo, in cases; no errors.
func (h *Histogram[T]) Under() uint64 { return h.under }

// Over returns the count of x>hi, in cases; no errors.
func (h *Histogram[T]) Over() uint64 { return h.over }

// Nan returns the count of NaN inputs, in cases; no errors.
func (h *Histogram[T]) Nan() uint64 { return h.nan }

// MergeHistograms adds from into into, saturating each count at MaxUint64 cases.
// InvalidInputError names from for unequal axes or dimensions, before any mutation.
func MergeHistograms[T Float](into, from *Histogram[T]) error {
	if into.axis != from.axis {
		return &InvalidInputError{Name: "from", Reason: "must have the same axis"}
	}
	if into.xBins != from.xBins || into.yBins != from.yBins {
		return &InvalidInputError{Name: "from", Reason: "must have the same dimensions"}
	}
	for i, b := range from.cells {
		into.cells[i] = histogramSaturatingAdd(into.cells[i], b)
	}
	into.under = histogramSaturatingAdd(into.under, from.under)
	into.over = histogramSaturatingAdd(into.over, from.over)
	into.nan = histogramSaturatingAdd(into.nan, from.nan)
	return nil
}

// HistogramTotal returns min(sum(cells)+under+over+nan,MaxUint64), in cases; no errors.
func HistogramTotal[T Float](h *Histogram[T]) uint64 {
	n := histogramSaturatingAdd(histogramSaturatingAdd(h.under, h.over), h.nan)
	for _, v := range h.cells {
		n = histogramSaturatingAdd(n, v)
	}
	return n
}

// ErrorQuantile returns the first dimensionless error bin reaching max(1,ceil(num*n/den)) cases inside the axis.
// The bool is false for an empty grid; outside counts are excluded. InvalidInputError checks den!=0, then num<=den.
func ErrorQuantile[T Float](h *Histogram[T], num, den uint64) (int, bool, error) {
	if den == 0 {
		return 0, false, &InvalidInputError{Name: "den", Reason: "must be nonzero"}
	}
	if num > den {
		return 0, false, &InvalidInputError{Name: "num", Reason: "must not exceed den"}
	}
	var n, v, rank, divisor, cumulative big.Int
	for _, count := range h.cells {
		n.Add(&n, v.SetUint64(count))
	}
	// Exact integer arithmetic also handles totals above MaxUint64 and num near MaxUint64.
	divisor.SetUint64(den)
	rank.Mul(&n, v.SetUint64(num))
	rank.Add(&rank, v.SetUint64(den-1))
	rank.Quo(&rank, &divisor)
	if rank.Sign() == 0 {
		rank.SetUint64(1)
	}
	for j := range h.yBins {
		for i := range h.xBins {
			cumulative.Add(&cumulative, v.SetUint64(h.Cell(i, j)))
		}
		if cumulative.Cmp(&rank) >= 0 {
			return j, true, nil
		}
	}
	return 0, false, nil
}
