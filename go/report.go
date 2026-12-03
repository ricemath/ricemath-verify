package verify

import (
	"fmt"
	"io"
)

// markdownWriter preserves the first error and never calls the writer afterward.
type markdownWriter struct {
	w   io.Writer
	err error
}

func (w *markdownWriter) text(format string, args ...any) {
	if w.err != nil {
		return
	}
	s := fmt.Sprintf(format, args...)
	var n int
	n, w.err = io.WriteString(w.w, s)
	if w.err == nil && n != len(s) {
		w.err = io.ErrShortWrite
	}
}

func (w *markdownWriter) number(x float64) {
	if w.err == nil {
		w.err = WriteReprF64(w, x)
	}
}

func (w *markdownWriter) Write(p []byte) (int, error) {
	if w.err != nil {
		return 0, w.err
	}
	n, err := w.w.Write(p)
	if err == nil && n != len(p) {
		err = io.ErrShortWrite
	}
	w.err = err
	return n, err
}

// WriteMarkdown writes the fixed score table and input/ULP heatmap, in case counts,
// ULP steps and absolute input units. Floats use Python repr; titles are verbatim.
// Every title and constructed score is accepted. It returns the first writer
// error (io.ErrShortWrite for an incomplete write) and stops writing immediately.
func WriteMarkdown[T Float](w io.Writer, title string, score *Score[T]) error {
	out := &markdownWriter{w: w}
	out.text("## %s\n\n| measure | value |\n|---|---|\n", title)
	out.text("| cases | %d |\n", score.Cases())
	for t, tier := range score.tiers {
		out.text("| tier %d: ", t+1)
		if tier.Kind == ToleranceAbsRel {
			out.text("abs ")
			out.number(float64(tier.Abs))
			out.text(" + rel ")
			out.number(float64(tier.Rel))
		} else {
			out.text("%d ULP", tier.Ulps)
		}
		out.text(" | %d |\n", score.Passed(t))
	}
	out.text("| failed | %d |\n", score.Failed())
	out.text("| class mismatch | %d |\n", score.ClassMismatches())
	out.text("| no verdict | %d |\n", score.Unscored())
	if d, i, ok := score.MaxUlps(); ok {
		out.text("| largest ULP distance | %d (case %d) |\n", d, i)
	} else {
		out.text("| largest ULP distance | - |\n")
	}
	out.text("| largest absolute error | ")
	if a, i, ok := score.MaxAbs(); ok {
		out.number(float64(a))
		out.text(" (case %d) |\n", i)
	} else {
		out.text("- |\n")
	}
	writeMarkdownHeatmap(out, &score.histogram)
	return out.err
}

func writeMarkdownHeatmap[T Float](out *markdownWriter, h *Histogram[T]) {
	out.text("\n| input bin |")
	for j := range h.yBins {
		out.text(" e%d |", j)
	}
	out.text("\n|---|")
	for range h.yBins {
		out.text("---|")
	}
	out.text("\n")
	for i := range h.xBins {
		out.text("| %d |", i)
		for j := range h.yBins {
			out.text(" %d |", h.Cell(i, j))
		}
		out.text("\n")
	}
	out.text("\noutside the input range: under %d, over %d, NaN %d\n", h.Under(), h.Over(), h.Nan())
}
