package verify

import (
	"errors"
	"fmt"
)

// Sentinels identify error categories through errors.Is.
var (
	ErrInvalidInput = errors.New("invalid input")
	ErrNoValue      = errors.New("no value")
	ErrFormat       = errors.New("format error")
	ErrIo           = errors.New("input or output error")
)

// InvalidInputError identifies an invalid argument.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string {
	return fmt.Sprintf("invalid input %s: %s", e.Name, e.Reason)
}

// Is reports whether target is ErrInvalidInput.
func (*InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes a result that is not finite in its type.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (*NoValueError) Is(target error) bool { return target == ErrNoValue }

// FormatError identifies malformed fixture text, with one-based line numbers.
type FormatError struct {
	Line   int
	Reason string
}

func (e *FormatError) Error() string {
	return fmt.Sprintf("format error on line %d: %s", e.Line, e.Reason)
}

// Is reports whether target is ErrFormat.
func (*FormatError) Is(target error) bool { return target == ErrFormat }

// IoError describes a file input or output failure.
type IoError struct{ Reason string }

func (e *IoError) Error() string { return "input or output error: " + e.Reason }

// Is reports whether target is ErrIo.
func (*IoError) Is(target error) bool { return target == ErrIo }
