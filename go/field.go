package verify

import (
	"errors"
	"io"
	"math"
	"regexp"
	"strconv"
	"strings"
)

var (
	decimalText = regexp.MustCompile(`^[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?$`)
	inputName   = regexp.MustCompile(`^[A-Za-z0-9_]+$`)
	lineNumber  = regexp.MustCompile(`^[1-9][0-9]*$`)
)

// ParseF64 decodes a decimal directly to f64, rounding ties to even, in input units.
// Signed case-insensitive nan, inf and infinity are accepted; overflow gives infinity.
// InvalidInputError names text for any other grammar.
func ParseF64(text string) (float64, error) { return parseNumber(text, 64) }

// ParseF32 decodes a decimal directly to f32, rounding ties to even, in input units.
// Signed case-insensitive nan, inf and infinity are accepted; overflow gives infinity.
// InvalidInputError names text for any other grammar.
func ParseF32(text string) (float32, error) { v, e := parseNumber(text, 32); return float32(v), e }

func parseNumber(text string, width int) (float64, error) {
	lower := strings.ToLower(text)
	word := strings.TrimPrefix(strings.TrimPrefix(lower, "+"), "-")
	if word == "nan" && (lower == word || lower == "+"+word || lower == "-"+word) {
		return math.NaN(), nil
	}
	if word == "inf" || word == "infinity" {
		if strings.HasPrefix(lower, "-") {
			return math.Inf(-1), nil
		}
		if lower == word || lower == "+"+word {
			return math.Inf(1), nil
		}
	}
	if decimalText.MatchString(text) {
		v, e := strconv.ParseFloat(text, width)
		if e == nil || errors.Is(e, strconv.ErrRange) {
			return v, nil
		}
	}
	return 0, &InvalidInputError{Name: "text", Reason: "invalid f" + strconv.Itoa(width) + " text"}
}

// ExpectKind identifies a unitless expected value or error; it has no errors.
type ExpectKind int

// Expect variants correspond to the five Rust fixture expectation variants.
const (
	ExpectValue        ExpectKind = iota // ExpectValue requests an ordinary value.
	ExpectNoValue                        // ExpectNoValue requests a nonfinite result error.
	ExpectInvalidInput                   // ExpectInvalidInput requests an invalid named input.
	ExpectFormat                         // ExpectFormat requests a format error on Line.
	ExpectIo                             // ExpectIo requests an input/output error.
)

// Expect records a unitless expected outcome; Name and Line belong to their variants.
// Construction cannot error.
type Expect struct {
	Kind ExpectKind
	Name string
	Line uint
}

// NewExpectValue constructs the ordinary value variant, with no unit or errors.
func NewExpectValue() Expect { return Expect{Kind: ExpectValue} }

// NewExpectNoValue constructs the no-value variant, with no unit or errors.
func NewExpectNoValue() Expect { return Expect{Kind: ExpectNoValue} }

// NewExpectInvalidInput constructs a named-input variant, with no unit or errors.
func NewExpectInvalidInput(name string) Expect { return Expect{Kind: ExpectInvalidInput, Name: name} }

// NewExpectFormat constructs a line-number variant, with no unit or errors.
func NewExpectFormat(line uint) Expect { return Expect{Kind: ExpectFormat, Line: line} }

// NewExpectIo constructs an input/output variant, with no unit or errors.
func NewExpectIo() Expect { return Expect{Kind: ExpectIo} }

// ParseExpect maps exact fixture tokens to unitless expectation variants.
// InvalidInputError names text for an unknown token, invalid ASCII name or line.
func ParseExpect(text string) (Expect, error) {
	switch text {
	case "-":
		return NewExpectValue(), nil
	case "NoValue":
		return NewExpectNoValue(), nil
	case "Io":
		return NewExpectIo(), nil
	}
	if name, ok := strings.CutPrefix(text, "InvalidInput:"); ok && inputName.MatchString(name) {
		return NewExpectInvalidInput(name), nil
	}
	if line, ok := strings.CutPrefix(text, "Format:"); ok && lineNumber.MatchString(line) {
		v, e := strconv.ParseUint(line, 10, strconv.IntSize)
		if e == nil {
			return NewExpectFormat(uint(v)), nil
		}
	}
	return Expect{}, &InvalidInputError{Name: "text", Reason: "invalid expectation token"}
}

// List iterates nonempty text items verbatim, with no numeric unit or iteration errors.
// A copy retains an independent iteration position.
type List struct {
	text      string
	separator string
	done      bool
}

// NewList splits text at separator; the exact text "-" gives an empty iterator.
// InvalidInputError checks separator (comma or semicolon), then text (no empty items).
// Items have no numeric unit.
func NewList(text string, separator rune) (List, error) {
	if separator != ',' && separator != ';' {
		return List{}, &InvalidInputError{Name: "separator", Reason: "must be comma or semicolon"}
	}
	if text == "-" {
		return List{done: true}, nil
	}
	sep := string(separator)
	if text == "" || strings.HasPrefix(text, sep) || strings.HasSuffix(text, sep) || strings.Contains(text, sep+sep) {
		return List{}, &InvalidInputError{Name: "text", Reason: "list items must not be empty"}
	}
	return List{text: text, separator: sep}, nil
}

// Next returns the next verbatim item and true, or empty text and false at exhaustion.
// It has no numeric unit and cannot error.
func (l *List) Next() (string, bool) {
	if l.done || l.separator == "" {
		return "", false
	}
	item, rest, found := strings.Cut(l.text, l.separator)
	l.text = rest
	l.done = !found
	return item, true
}

// WriteReprF64 writes shortest round-trip digits in Python repr layout, in input units.
// Fixed notation uses -4 < decimal point position <= 16, adding .0 for integers.
// Signed zeros and infinities retain their sign; NaNs become nan. Writer errors propagate.
func WriteReprF64(w io.Writer, x float64) error { return writeRepr(w, x, 64) }

// WriteReprF32 writes shortest f32 round-trip digits in Python repr layout, in input units.
// Fixed notation uses -4 < decimal point position <= 16, adding .0 for integers.
// Signed zeros and infinities retain their sign; NaNs become nan. Writer errors propagate.
func WriteReprF32(w io.Writer, x float32) error { return writeRepr(w, float64(x), 32) }

func writeRepr(w io.Writer, x float64, width int) error {
	text := "nan"
	switch {
	case math.IsNaN(x):
	case math.IsInf(x, 1):
		text = "inf"
	case math.IsInf(x, -1):
		text = "-inf"
	default:
		text = strconv.FormatFloat(x, 'e', -1, width)
		_, exponent, _ := strings.Cut(text, "e")
		e, err := strconv.Atoi(exponent)
		if err != nil {
			return err
		}
		if e >= -4 && e < 16 {
			text = strconv.FormatFloat(x, 'f', -1, width)
			if !strings.Contains(text, ".") {
				text += ".0"
			}
		}
	}
	n, err := io.WriteString(w, text)
	if err == nil && n != len(text) {
		return io.ErrShortWrite
	}
	return err
}
