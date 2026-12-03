package verify

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"reflect"
	"strconv"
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
			fields := make([]string, table.ColumnCount())
			for i := range fields {
				fields[i], _ = record.Field(i)
			}
			lines, first = fmt.Sprintf("%d,%d", record.Line(), last.Line()), strings.Join(fields, "|")
		}
		return fmt.Sprintf("columns=%d;header=%d;records=%d;lines=%s;first=%s", table.ColumnCount(), table.HeaderLines(), table.RecordCount(), lines, first), nil
	})
	t.Logf("parse_table: %+v", r)
	assertTest(t, r.Rows == 20 && r.ErrorRows == 11, r)
	r = replayExact(t, "read_file", "-", func(s string) (string, error) {
		text, err := ReadFile(repoPath(s))
		return fmt.Sprintf("bytes=%d;lines=%d", len(text), strings.Count(text, "\n")), err
	})
	t.Logf("read_file: %+v", r)
	assertTest(t, r.Rows == 4 && r.ErrorRows == 2, r)
}

// Given fixture manifests, when Records traverses each table, then counts, columns and physical lines agree.
func TestRecordsMatchManifestColumnsAndHelperCount(t *testing.T) {
	manifest := must(ReadFile(repoPath("tests/fixtures/MANIFEST")))
	tables := 0
	for _, line := range strings.Split(manifest, "\n") {
		f := strings.Fields(line)
		if strings.HasPrefix(line, "#") || len(f) < 3 || !strings.HasPrefix(f[2], "tests/fixtures/") {
			continue
		}
		table := must(ParseTable[float32](must(ReadFile(repoPath(f[2])))))
		assertTest(t, table.RecordCount() == must(strconv.Atoi(f[1])), f)
		records, count, previous := table.Records(), 0, 0
		for record, ok := records.Next(); ok; record, ok = records.Next() {
			count++
			assertTest(t, record.Line() > previous, record)
			previous = record.Line()
			for i := 0; i < table.ColumnCount(); i++ {
				name, ok := table.ColumnName(i)
				col, found := table.Column(name)
				value, present := record.Field(i)
				got, exists := record.Get(table, name)
				assertTest(t, ok && found && col == i && present && exists && value == got, record, i)
			}
			_, ok = record.Field(table.ColumnCount())
			_, absent := record.Get(table, "absent")
			assertTest(t, !ok && !absent, record)
		}
		_, ok := table.ColumnName(table.ColumnCount())
		assertTest(t, !ok && count == table.RecordCount(), count)
		if strings.HasSuffix(f[2], "exact.tsv") {
			assertTest(t, count == len(exactRows()), count)
		}
		tables++
	}
	assertTest(t, tables == 3, tables)
}

// Given mixed line endings and malformed records, when parsed, then one CR is removed and error lines stay physical.
func TestParseTableLineEndingsAndFormatErrorsPreservePhysicalLines(t *testing.T) {
	text := "# header\nleft\tright\nalpha\t\n# comment\n\tbeta\n"
	lf := must(ParseTable[float64](text))
	crlf := must(ParseTable[float64](strings.ReplaceAll(text, "\n", "\r\n")))
	assertTest(t, reflect.DeepEqual(lf.Header(), crlf.Header()) && len(lf.Header()) == lf.HeaderLines(), lf)
	a, b := lf.Records(), crlf.Records()
	clone := a
	for record, ok := a.Next(); ok; record, ok = a.Next() {
		other, found := b.Next()
		assertTest(t, found && record == other, record, other)
	}
	_, ok := clone.Next()
	assertTest(t, ok, "iterator copy")
	table := must(ParseTable[float64]("#\r\r\n名\t値\r\n雪\t\r\r\n"))
	records := table.Records()
	record, ok := records.Next()
	value, found := record.Get(table, "名")
	field, exists := record.Field(1)
	assertTest(t, ok && found && exists && value == "雪" && field == "\r" && table.Header()[0] == "#\r", table)
	for _, tc := range []struct {
		text   string
		line   int
		reason string
	}{
		{"", 1, "missing column line"},
		{"# header\n", 2, "missing column line"},
		{"a\ta", 1, "empty or repeated column name"},
		{"a\t", 1, "empty or repeated column name"},
		{"# header\na\tb\n1\t2\n# comment\n3\t4\t5", 5, "empty record or wrong field count"},
	} {
		_, err := ParseTable[float64](tc.text)
		var format *FormatError
		assertTest(t, errors.As(err, &format) && format.Line == tc.line && format.Reason == tc.reason, err)
	}
	_, ok = record.Field(-1)
	_, found = table.ColumnName(-1)
	assertTest(t, !ok && !found, "negative indices")
}

// Given unreadable paths or invalid UTF-8, when ReadFile runs, then errors.As returns the Rust Io reason.
func TestReadFileErrors(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "invalid")
	assertTest(t, os.WriteFile(path, []byte{0xff}, 0o600) == nil, path)
	for _, tc := range []struct{ path, reason string }{
		{path, "the file is not UTF-8"},
		{dir, "the file could not be read"},
		{filepath.Join(dir, "missing"), "the file could not be read"},
	} {
		_, err := ReadFile(tc.path)
		var ioerr *IoError
		assertTest(t, errors.As(err, &ioerr) && ioerr.Reason == tc.reason, err)
	}
}

// Given paths containing parent components, when ReadFile runs, then filesystem resolution is preserved without lexical cleaning.
func TestReadFilePreservesPathResolution(t *testing.T) {
	dir := t.TempDir()
	assertTest(t, os.WriteFile(filepath.Join(dir, "value"), []byte("root"), 0o600) == nil, dir)
	_, err := ReadFile(dir + "/missing/../value")
	assertTest(t, errors.Is(err, ErrIo), "missing directory must not be cleaned away", err)
	t.Run("symlink", func(t *testing.T) {
		nested := filepath.Join(dir, "nested")
		assertTest(t, os.MkdirAll(filepath.Join(nested, "child"), 0o700) == nil, nested)
		assertTest(t, os.WriteFile(filepath.Join(nested, "value"), []byte("nested"), 0o600) == nil, nested)
		if err := os.Symlink(filepath.Join(nested, "child"), filepath.Join(dir, "link")); err != nil {
			t.Skipf("symlinks unavailable: %v", err)
		}
		value, err := ReadFile(dir + "/link/../value")
		assertTest(t, err == nil && value == "nested", value, err)
	})
}
