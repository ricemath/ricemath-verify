package verify

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-verify-rust/go/internal/fixture"
)

// Given the module, when its metadata is read, then it matches the Rust release and has no dependencies.
func TestModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version mismatch")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-verify-rust/go\n\ngo 1.24\n" {
		t.Fatal("module metadata mismatch")
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("unexpected go.sum: %v", err)
	}
}

func checkError[T error](t *testing.T, value T, sentinel error, text string) {
	t.Helper()
	wrapped := fmt.Errorf("wrapped: %w", value)
	if value.Error() != text {
		t.Fatalf("text = %q", value.Error())
	}
	for _, other := range []error{ErrInvalidInput, ErrNoValue, ErrFormat, ErrIo, errors.New("other")} {
		if errors.Is(wrapped, other) != errors.Is(other, sentinel) {
			t.Fatalf("Is(%v, %v)", wrapped, other)
		}
	}
	var got T
	if !errors.As(wrapped, &got) || !reflect.DeepEqual(got, value) {
		t.Fatalf("As lost fields: %v", got)
	}
}

// Given each wrapped error, when Is and As run, then only its sentinel matches and all fields survive.
func TestErrors(t *testing.T) {
	checkError(t, &InvalidInputError{Name: "x", Reason: "r"}, ErrInvalidInput, "invalid input x: r")
	checkError(t, &NoValueError{Reason: "r"}, ErrNoValue, "no value: r")
	checkError(t, &FormatError{Line: 2, Reason: "r"}, ErrFormat, "format error on line 2: r")
	checkError(t, &IoError{Reason: "r"}, ErrIo, "input or output error: r")
}

// Given the generated fixtures, when read, then every row and header is preserved.
func TestFixtures(t *testing.T) {
	for _, tc := range []struct {
		name, header string
		rows         int
	}{
		{"exact.tsv", "function\ttype\targs\terror\tvalue\tx", 6831},
		{"fft.tsv", "transform\tcase\tn\tedge\tinput\to", 213},
		{"values.tsv", "function\ttype\targs\terror\to\tk\tx", 608},
	} {
		t.Run(tc.name, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + tc.name)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != tc.rows || strings.Join(table.Columns, "\t") != tc.header {
				t.Fatalf("unexpected table: %d rows, %v", len(table.Rows), table.Columns)
			}
			for i, name := range table.Columns {
				if table.Col(name) != i {
					t.Fatalf("column %s", name)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("missing column found")
			}
		})
	}
}

// Given malformed or absent input, when read, then the reader returns an error.
func TestFixtureReadEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, text := range []string{"a\tb\nmissing\n", "a\tb\nextra\tfield\there\n", "", "# comment\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted %q", text)
		}
	}
	if _, err := fixture.Read(path + ".absent"); err == nil {
		t.Fatal("missing file accepted")
	}
	if err := os.WriteFile(path, []byte("# comment\r\na\tb\r\n# comment\r\nx\t\r\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || len(table.Rows) != 1 || table.Rows[0][1] != "" {
		t.Fatalf("CRLF or empty field: %v, %v", table, err)
	}
}

// Given decimal fields and special tokens, when decoded, then missing values and parse errors remain distinct.
func TestFixtureNumbers(t *testing.T) {
	for _, tc := range []struct {
		text string
		want float64
	}{{"1.25", 1.25}, {"-0", math.Copysign(0, -1)}, {"inf", math.Inf(1)}, {"-inf", math.Inf(-1)}, {"nan", math.NaN()}} {
		got, ok, err := fixture.Float(tc.text)
		if err != nil || !ok || !(math.IsNaN(got) && math.IsNaN(tc.want) || math.Float64bits(got) == math.Float64bits(tc.want)) {
			t.Fatalf("Float(%q) = %v, %v, %v", tc.text, got, ok, err)
		}
	}
	if _, ok, err := fixture.Float("-"); err != nil || ok {
		t.Fatal("missing value")
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("invalid float accepted")
	}
	for _, sep := range []string{",", ";"} {
		got, err := fixture.Floats("1"+sep+"-2", sep)
		if err != nil || !reflect.DeepEqual(got, []float64{1, -2}) {
			t.Fatalf("Floats: %v, %v", got, err)
		}
	}
	if got, err := fixture.Floats("-", ","); err != nil || len(got) != 0 {
		t.Fatal("missing list")
	}
	for _, text := range []string{"bad", "1,-", "1,", ""} {
		if _, err := fixture.Floats(text, ","); err == nil {
			t.Fatalf("accepted list %q", text)
		}
	}
}
