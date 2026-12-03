package verify

import (
	"go/ast"
	"go/doc"
	"go/parser"
	gotoken "go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(filepath.Dir(path)), filepath.Base(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// Given marked examples, when the guide is checked, then its code and output match line by line.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := docsRead(t, "../docs/go.md")
	source := docsRead(t, "example_test.go")
	docsCheckRunnableExamples(t, source)
	codes := regexp.MustCompile("(?s)```go\n(.*?)\n```").FindAllStringSubmatch(doc, -1)
	marked := regexp.MustCompile(`(?s)// docs:start\n(.*?)\n[\t ]*// docs:end(.*?)// Output:\n((?:[\t ]*//[^\n]*\n)+)`).FindAllStringSubmatch(source, -1)
	if len(marked) != 2 {
		t.Fatalf("want two marked examples, got %d", len(marked))
	}
	var outputs []string
	for _, example := range marked {
		var lines []string
		for _, line := range strings.Split(example[1], "\n") {
			lines = append(lines, strings.TrimPrefix(line, "\t"))
		}
		code := strings.Join(lines, "\n")
		found := false
		for _, block := range codes {
			if block[1] == code {
				found = true
			}
		}
		if !found {
			t.Errorf("docs/go.md: missing Go block:\n%s", code)
		}
		for _, line := range strings.Split(strings.TrimSuffix(example[3], "\n"), "\n") {
			outputs = append(outputs, strings.TrimPrefix(strings.TrimSpace(line), "// "))
		}
	}
	_, tail, ok := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n")
	if !ok {
		t.Fatal("docs/go.md: missing expected output marker")
	}
	output := regexp.MustCompile("(?s)^```text\n(.*?)\n```").FindStringSubmatch(tail)
	if output == nil {
		t.Fatal("docs/go.md: missing text block after expected output marker")
	}
	docsCompareOutput(t, doc, output[1], strings.Join(outputs, "\n"))
}

func docsCompareOutput(t *testing.T, doc, got, want string) {
	t.Helper()
	actual, expected := strings.Split(got, "\n"), strings.Split(want, "\n")
	start := strings.Index(doc, "<!-- expected output of go/example_test.go -->")
	base := strings.Count(doc[:start], "\n") + 3
	for i := 0; i < max(len(actual), len(expected)); i++ {
		a, e := "<missing>", "<missing>"
		if i < len(actual) {
			a = actual[i]
		}
		if i < len(expected) {
			e = expected[i]
		}
		if a != e {
			t.Errorf("docs/go.md:%d: output line %d: got %q, want %q", base+i, i+1, a, e)
		}
	}
}

// Given the existing Rust-to-Go map, when documentation is checked, then all 36 function names occur.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := docsRead(t, "../docs/go.md")
	file, err := parser.ParseFile(gotoken.NewFileSet(), "vector_test.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			assignment, ok := node.(*ast.AssignStmt)
			if !ok || len(assignment.Lhs) != 1 {
				return true
			}
			name, ok := assignment.Lhs[0].(*ast.Ident)
			if !ok || name.Name != "ports" {
				return true
			}
			ports, ok := assignment.Rhs[0].(*ast.CompositeLit)
			if !ok {
				t.Fatal("ports is not a map literal")
			}
			for _, item := range ports.Elts {
				pair, ok := item.(*ast.KeyValueExpr)
				if !ok {
					t.Fatal("ports entry is not a key/value pair")
				}
				value := pair.Value
				if generic, ok := value.(*ast.IndexExpr); ok {
					value = generic.X
				}
				function, ok := value.(*ast.Ident)
				if !ok {
					t.Fatal("ports entry is not a function name")
				}
				count++
				if !strings.Contains(doc, "`"+function.Name+"`") {
					t.Errorf("docs/go.md: missing function %s", function.Name)
				}
			}
			return false
		})
	}
	if count != 36 {
		t.Fatalf("want 36 mapped functions, got %d", count)
	}
}

func docsCheckRunnableExamples(t *testing.T, source string) {
	t.Helper()
	file, err := parser.ParseFile(gotoken.NewFileSet(), "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	examples := doc.Examples(file)
	if len(examples) != 5 {
		t.Fatalf("want five examples, got %d", len(examples))
	}
	for _, example := range examples {
		if example.Output == "" {
			t.Errorf("Example%s: missing runnable Output block", example.Name)
		}
	}
}
