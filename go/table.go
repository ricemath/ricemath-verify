package verify

import (
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"unicode/utf8"
)

// Table holds checked tab-separated text. Counts are unitless; ParseTable reports format errors.
// T identifies the consumer's float width; fields remain text without numeric conversion.
type Table[T Float] struct {
	text, columns            string
	columnLine, width, count int
}

// Records iterates validated records in physical line order, skipping comments; it cannot fail.
type Records[T Float] struct {
	remaining string
	line      int
}

// Record holds tab-separated fields and a physical line number, starting at 1; accessors cannot fail.
type Record[T Float] struct {
	line int
	text string
}

func tableLine(text string) (line, rest string, ok bool) {
	if text == "" {
		return "", "", false
	}
	line, rest, _ = strings.Cut(text, "\n")
	return strings.TrimSuffix(line, "\r"), rest, true
}

// ParseTable checks every line, removing one trailing CR per line. Initial # lines
// are headers; the next line has unique nonempty columns. Later # lines are skipped.
// Records must be nonempty with the column field count; fields may be empty.
// Counts have no unit. FormatError identifies the first bad physical line, or the
// next line when columns are missing. Input must be UTF-8, as for Rust strings.
func ParseTable[T Float](text string) (Table[T], error) {
	var table Table[T]
	rest := text
	for {
		line, next, ok := tableLine(rest)
		if !ok {
			return table, &FormatError{Line: table.columnLine + 1, Reason: "missing column line"}
		}
		table.columnLine++
		rest = next
		if !strings.HasPrefix(line, "#") {
			table.columns = line
			break
		}
	}
	names := strings.Split(table.columns, "\t")
	seen := make(map[string]bool, len(names))
	for _, name := range names {
		if name == "" || seen[name] {
			return Table[T]{}, &FormatError{Line: table.columnLine, Reason: "empty or repeated column name"}
		}
		seen[name] = true
	}
	table.width = len(names)
	lineNumber := table.columnLine
	for {
		line, next, ok := tableLine(rest)
		if !ok {
			break
		}
		rest = next
		lineNumber++
		if strings.HasPrefix(line, "#") {
			continue
		}
		if line == "" || strings.Count(line, "\t")+1 != table.width {
			return Table[T]{}, &FormatError{Line: lineNumber, Reason: "empty record or wrong field count"}
		}
		table.count++
	}
	table.text = text
	return table, nil
}

// HeaderLines counts initial # lines; the unit is lines, with no errors on a validated table.
func (t Table[T]) HeaderLines() int { return t.columnLine - 1 }

// Header returns initial # lines with one trailing CR removed; no errors or numeric unit.
func (t Table[T]) Header() []string {
	header := make([]string, 0, t.HeaderLines())
	rest := t.text
	for range t.HeaderLines() {
		line, next, _ := tableLine(rest)
		header = append(header, line)
		rest = next
	}
	return header
}

// ColumnCount counts tab-separated names; the unit is columns, with no errors.
func (t Table[T]) ColumnCount() int { return t.width }

// Column returns the zero-based exact name index and true, or false if absent; no errors.
func (t Table[T]) Column(name string) (int, bool) {
	for i, column := range strings.Split(t.columns, "\t") {
		if column == name {
			return i, true
		}
	}
	return 0, false
}

// ColumnName returns the name at a zero-based index, or false beyond the columns; no errors.
func (t Table[T]) ColumnName(index int) (string, bool) { return tableField(t.columns, index) }

// RecordCount counts noncomment records; the unit is records, with no errors.
func (t Table[T]) RecordCount() int { return t.count }

// Records returns an independent iterator over checked records; no errors or numeric unit.
func (t Table[T]) Records() Records[T] {
	rest := t.text
	for range t.columnLine {
		_, rest, _ = tableLine(rest)
	}
	return Records[T]{remaining: rest, line: t.columnLine}
}

// Next returns the next record and true, or false at exhaustion; physical line units, no errors.
func (r *Records[T]) Next() (Record[T], bool) {
	for {
		line, rest, ok := tableLine(r.remaining)
		if !ok {
			return Record[T]{}, false
		}
		r.remaining = rest
		r.line++
		if !strings.HasPrefix(line, "#") {
			return Record[T]{line: r.line, text: line}, true
		}
	}
}

// Line returns the physical line number, starting at 1 and counting comments; no errors.
func (r Record[T]) Line() int { return r.line }

func tableField(text string, index int) (string, bool) {
	if index < 0 {
		return "", false
	}
	for i, field := range strings.Split(text, "\t") {
		if i == index {
			return field, true
		}
	}
	return "", false
}

// Field returns a possibly empty field at a zero-based index, or false outside it; no errors or numeric unit.
func (r Record[T]) Field(index int) (string, bool) { return tableField(r.text, index) }

// Get returns the field named by table, or false for missing names; no errors or numeric unit.
func (r Record[T]) Get(table Table[T], name string) (string, bool) {
	index, ok := table.Column(name)
	if !ok {
		return "", false
	}
	return r.Field(index)
}

// ReadFile reads the whole file as UTF-8 text without parsing. Length is in bytes.
// IoError reports "the file is not UTF-8" for invalid encoding, otherwise
// "the file could not be read" for read failures, including missing files and directories.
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
