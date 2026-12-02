// Package fixture reads the generated TSV fixtures shared by the language ports.
package fixture

import (
	"errors"
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table holds the header and rows of a fixture file.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and requires each row to match the header width.
func Read(path string) (*Table, error) {
	//nolint:gosec // Fixture paths are supplied by tests, not external requests.
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	for i, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		if table.Columns == nil {
			if line == "" {
				return nil, errors.New("missing fixture header")
			}
			table.Columns = strings.Split(line, "\t")
			continue
		}
		row := strings.Split(line, "\t")
		if len(row) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: expected %d fields, got %d", i+1, len(table.Columns), len(row))
		}
		table.Rows = append(table.Rows, row)
	}
	if table.Columns == nil {
		return nil, errors.New("missing fixture header")
	}
	return table, nil
}

// Col returns the index of name, or -1 if it is absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float decodes a decimal or special value; a dash marks an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats decodes a separated list, with a dash representing an empty list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, item := range fields {
		value, ok, err := Float(item)
		if err != nil {
			return nil, fmt.Errorf("fixture list item %d: %w", i+1, err)
		}
		if !ok {
			return nil, fmt.Errorf("fixture list item %d: missing value", i+1)
		}
		values[i] = value
	}
	return values, nil
}
