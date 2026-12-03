package verify

import (
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"unicode/utf8"
)

// Table holds checked TSV text; counts are unitless. ParseTable reports format errors.
type Table[T Float] struct {
	header, columns []string
	records         []Record[T]
}

// Records iterates checked records in physical line order without errors.
type Records[T Float] struct{ remaining []Record[T] }

// Record holds text and its one-based physical line number; accessors cannot fail.
type Record[T Float] struct {
	line int
	text string
}

// ParseTable checks unique nonempty columns and equal record widths, skipping # comments.
// One trailing CR is removed per line. FormatError names the first bad physical line.
func ParseTable[T Float](text string) (Table[T], error) {
	var t Table[T]
	for i, raw := range strings.SplitAfter(text, "\n") {
		if raw == "" {
			continue
		}
		line := strings.TrimSuffix(strings.TrimSuffix(raw, "\n"), "\r")
		if strings.HasPrefix(line, "#") {
			if t.columns == nil {
				t.header = append(t.header, line)
			}
			continue
		}
		if t.columns == nil {
			t.columns = strings.Split(line, "\t")
			for j, name := range t.columns {
				if name == "" || slices.Contains(t.columns[:j], name) {
					return Table[T]{}, &FormatError{Line: i + 1, Reason: "empty or repeated column name"}
				}
			}
		} else {
			if line == "" || strings.Count(line, "\t")+1 != len(t.columns) {
				return Table[T]{}, &FormatError{Line: i + 1, Reason: "empty record or wrong field count"}
			}
			t.records = append(t.records, Record[T]{line: i + 1, text: line})
		}
	}
	if t.columns == nil {
		return t, &FormatError{Line: len(t.header) + 1, Reason: "missing column line"}
	}
	return t, nil
}

// HeaderLines counts initial # lines, in lines, without errors.
func (t Table[T]) HeaderLines() int { return len(t.header) }

// Header returns initial # lines with one trailing CR removed; no errors or numeric unit.
func (t Table[T]) Header() []string { return slices.Clone(t.header) }

// ColumnCount counts column names, in columns, without errors.
func (t Table[T]) ColumnCount() int { return len(t.columns) }

// Column returns the zero-based name index and true, or false if absent; no errors.
func (t Table[T]) Column(name string) (int, bool) {
	i := slices.Index(t.columns, name)
	if i < 0 {
		return 0, false
	}
	return i, true
}

// ColumnName returns the zero-based column name or false outside it; no errors or numeric unit.
func (t Table[T]) ColumnName(i int) (string, bool) { return tableField(t.columns, i) }

// RecordCount counts records excluding comments, in records, without errors.
func (t Table[T]) RecordCount() int { return len(t.records) }

// Records returns an independent iterator; no errors or numeric unit.
func (t Table[T]) Records() Records[T] { return Records[T]{remaining: t.records} }

// Next returns the next record or false at exhaustion; no errors or numeric unit.
func (r *Records[T]) Next() (Record[T], bool) {
	if len(r.remaining) == 0 {
		return Record[T]{}, false
	}
	first := r.remaining[0]
	r.remaining = r.remaining[1:]
	return first, true
}

// Line returns the one-based physical line number, in lines, without errors.
func (r Record[T]) Line() int { return r.line }

func tableField(fields []string, i int) (string, bool) {
	if i < 0 || i >= len(fields) {
		return "", false
	}
	return fields[i], true
}

// Field returns the zero-based field or false outside it; no errors or numeric unit.
func (r Record[T]) Field(i int) (string, bool) { return tableField(strings.Split(r.text, "\t"), i) }

// Get returns the named field or false if absent; no errors or numeric unit.
func (r Record[T]) Get(t Table[T], name string) (string, bool) {
	i, ok := t.Column(name)
	if !ok {
		return "", false
	}
	return r.Field(i)
}

// ReadFile reads UTF-8 text, in bytes. IoError reports unreadable files or invalid UTF-8.
func ReadFile(path string) (string, error) {
	directory, name := filepath.Split(path)
	if directory == "" {
		directory = "."
	}
	data, err := fs.ReadFile(os.DirFS(directory), name)
	if err != nil {
		return "", &IoError{Reason: "the file could not be read"}
	}
	if !utf8.Valid(data) {
		return "", &IoError{Reason: "the file is not UTF-8"}
	}
	return string(data), nil
}
