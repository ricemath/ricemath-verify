package verify

import (
	"errors"
	"fmt"
	"io"
	"strings"
	"testing"
)

func reportText[T Float](title string, s *Score[T]) string {
	var w strings.Builder
	demand(WriteMarkdown(&w, title, s) == nil, "markdown writer failed")
	return w.String()
}

func reportReplay[T Float](t *testing.T) {
	t.Helper()
	r := replayExact(t, "write_markdown", typeName[T](), func(text string) (string, error) {
		title, rest, _ := strings.Cut(unescape(text), "|")
		s, _ := decodeScore[T](rest, true)
		text := reportText(title, s)
		assertTest(t, text == reportText(title, s), "repeatability")
		for _, line := range strings.Split(text, "\n") {
			if a, index, ok := s.MaxAbs(); ok && strings.HasPrefix(line, "| largest absolute error | ") {
				number, suffix, _ := strings.Cut(strings.TrimPrefix(line, "| largest absolute error | "), " (case ")
				assertTest(t, bits(must(ParseF64(number))) == bits(float64(a)) && suffix == fmt.Sprintf("%d) |", index), line)
			}
		}
		return text, nil
	})
	t.Logf("write_markdown %s: %+v", typeName[T](), r)
	assertTest(t, r.Rows == 8 && r.ErrorRows == 0 && r.XRows == 0, r)
}

// Given exact.tsv reports, when WriteMarkdown runs, then all 16 reports match byte for byte.
func TestWriteMarkdownReplaysEveryRow(t *testing.T) {
	reportReplay[float32](t)
	reportReplay[float64](t)
}

// Given an empty score, when rendered, then counts are zero and maxima absent.
func TestWriteMarkdownEmptyScoreHasZeroCountsAndNoMaxima(t *testing.T) {
	s := must(NewScore([]Tolerance[float32]{NewUlps[float32](0)}, must(NewHistogram[float32](NewLinearAxis(0, 1), 1, 3))))
	text := reportText("empty", s)
	assertTest(t, strings.Count(text, "\n") == 17, text)
	for _, measure := range []string{"cases", "tier 1: 0 ULP", "failed", "class mismatch", "no verdict"} {
		assertTest(t, strings.Contains(text, fmt.Sprintf("| %s | 0 |\n", measure)), text)
	}
	for _, line := range []string{"| largest ULP distance | - |\n", "| largest absolute error | - |\n", "| 0 | 0 | 0 | 0 |\n"} {
		assertTest(t, strings.Contains(text, line), text)
	}
	assertTest(t, strings.HasSuffix(text, "outside the input range: under 0, over 0, NaN 0\n"), text)
}

type markdownLimited struct {
	remaining int
	refused   bool
	short     bool
}

func (w *markdownLimited) Write(p []byte) (int, error) {
	demand(!w.refused, "writer called after first error")
	if len(p) > w.remaining {
		w.refused = true
		if w.short {
			return w.remaining, nil
		}
		return 0, io.ErrClosedPipe
	}
	w.remaining -= len(p)
	return len(p), nil
}

// Given each output boundary, when a writer fails or short-writes, then rendering stops immediately.
func TestWriteMarkdownWriterErrorsStopAtEveryOutputBoundary(t *testing.T) {
	s := must(NewScore([]Tolerance[float64]{must(NewAbsRel(0.25, 0.5)), NewUlps[float64](2)}, must(NewHistogram[float64](NewLinearAxis(0, 1), 2, 3))))
	s.Add(7, 0.5, 1, 1.5)
	length := len(reportText("limits", s))
	for _, short := range []bool{false, true} {
		for remaining := 0; remaining <= length; remaining++ {
			w := &markdownLimited{remaining: remaining, short: short}
			err := WriteMarkdown(w, "limits", s)
			if remaining == length {
				assertTest(t, err == nil, err)
			} else {
				want := io.ErrClosedPipe
				if short {
					want = io.ErrShortWrite
				}
				assertTest(t, errors.Is(err, want), remaining, err)
			}
		}
	}
}

// Given arbitrary title text, when rendered, then the title is written verbatim.
func TestWriteMarkdownTitleIsWrittenVerbatim(t *testing.T) {
	for _, title := range []string{"", "a|b", "μ\nsecond line", " tabs\tand spaces "} {
		assertTest(t, strings.HasPrefix(reportText(title, emptyScore[float64]()), "## "+title+"\n\n"), title)
	}
}
