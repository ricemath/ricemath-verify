package verify

import (
	"errors"
	"fmt"
	"path/filepath"
	"strings"
	"testing"
)

// Given exact.tsv, when ParseTable and ReadFile replay it, then all 24 rows match Rust results and errors.
func TestParseTableAndReadFileReplaysEveryRow(t *testing.T) {
	r := replayExact(t, "parse_table", "-", func(s string) (string, error) {
		table, err := ParseTable[float64](unescape(s))
		if err != nil {
			return "", err
		}
		records := table.Records()
		lines, first := "-", "-"
		if record, ok := records.Next(); ok {
			last := record
			for next, ok := records.Next(); ok; next, ok = records.Next() {
				last = next
			}
			lines, first = fmt.Sprintf("%d,%d", record.Line(), last.Line()), strings.ReplaceAll(record.text, "\t", "|")
		}
		return fmt.Sprintf("columns=%d;header=%d;records=%d;lines=%s;first=%s", table.ColumnCount(), table.HeaderLines(), table.RecordCount(), lines, first), nil
	})
	t.Logf("parse_table: %+v", r)
	assertTest(t, r.Rows == 20 && r.ErrorRows == 11, r)
	root := filepath.Dir(repoPath(t, "Cargo.toml"))
	r = replayExact(t, "read_file", "-", func(s string) (string, error) {
		text, err := ReadFile(filepath.Join(root, filepath.FromSlash(s)))
		return fmt.Sprintf("bytes=%d;lines=%d", len(text), strings.Count(text, "\n")), err
	})
	t.Logf("read_file: %+v", r)
	assertTest(t, r.Rows == 4 && r.ErrorRows == 2, r)
}

// Given malformed text, when parsed, then errors.As preserves physical line numbers.
func TestParseTableFormatErrors(t *testing.T) {
	for text, line := range map[string]int{"": 1, "# header\n": 2, "a\ta": 1, "a\t": 1, "# h\na\tb\n1\t2\n# c\n3\t4\t5": 5} {
		_, err := ParseTable[float64](text)
		var format *FormatError
		assertTest(t, errors.As(err, &format) && format.Line == line, err)
	}
}
