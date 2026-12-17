package verify

import (
	"go/ast"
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
	doc := string(must(fs.ReadFile(repoDir(t, "docs"), "go.md")))
	source := docsRead(t, "example_test.go")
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
	doc := string(repoFile(t, "docs/go.md"))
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
				if generic, isGeneric := value.(*ast.IndexExpr); isGeneric {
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

// docsHeadings lists the second-level headings of go/README.md that the page standard fixes, in order.
var docsHeadings = []string{"Install", "Quick start", "Functions", "demo", "Errors", "Number types", "Accuracy", "Release notes", "Help", "Technical notes"}

// Given the long page, when its headings are read, then they are the present ones in the present order, and the install section is current.
func TestDocsReadmeHeadingsAndInstall(t *testing.T) {
	page := docsRead(t, "README.md")
	got := make([]string, 0, len(docsHeadings))
	for _, m := range regexp.MustCompile(`(?m)^## (.+)$`).FindAllStringSubmatch(page, -1) {
		got = append(got, m[1])
	}
	if strings.Join(got, "|") != strings.Join(docsHeadings, "|") {
		t.Fatalf("go/README.md headings: got %q, want %q", got, docsHeadings)
	}
	_, rest, _ := strings.Cut(page, "\n## Install\n")
	install, _, _ := strings.Cut(rest, "\n## ")
	if !strings.Contains(install, "go get ricemath.com/verify@latest") {
		t.Error("go/README.md install section lacks go get ricemath.com/verify@latest")
	}
	if strings.Contains(install, "replace") {
		t.Error("go/README.md install section has a replace line")
	}
}

// docsFirstMarked returns the first docs:start part of example_test.go and its Output lines.
func docsFirstMarked(t *testing.T) (code, output string) {
	t.Helper()
	source := docsRead(t, "example_test.go")
	m := regexp.MustCompile(`(?s)// docs:start\n(.*?)\n[\t ]*// docs:end(.*?)// Output:\n((?:[\t ]*//[^\n]*\n)+)`).FindStringSubmatch(source)
	if m == nil {
		t.Fatal("example_test.go has no marked example")
	}
	lines, outs := make([]string, 0, 8), make([]string, 0, 8)
	for _, line := range strings.Split(m[1], "\n") {
		lines = append(lines, strings.TrimPrefix(line, "\t"))
	}
	for _, line := range strings.Split(strings.TrimSuffix(m[3], "\n"), "\n") {
		outs = append(outs, strings.TrimPrefix(strings.TrimSpace(line), "// "))
	}
	return strings.Join(lines, "\n"), strings.Join(outs, "\n")
}

// Given the first marked example, when the long page is read, then a go block holds its code and the output block after it matches.
func TestDocsReadmeHoldsTheFirstExample(t *testing.T) {
	code, want := docsFirstMarked(t)
	page := docsRead(t, "README.md")
	pairs := regexp.MustCompile("(?s)```go\n(.*?)\n```\n\nOutput:\n\n```text\n(.*?)```").FindAllStringSubmatch(page, -1)
	for _, pair := range pairs {
		block := pair[1]
		if _, body, ok := strings.Cut(block, "func main() {\n"); ok {
			block = strings.TrimSuffix(body, "\n}")
			var lines []string
			for _, line := range strings.Split(block, "\n") {
				lines = append(lines, strings.TrimPrefix(line, "\t"))
			}
			block = strings.Join(lines, "\n")
		}
		if block != code {
			continue
		}
		if line := docsDiffLine(strings.TrimRight(pair[2], "\n"), want); line != 0 {
			t.Errorf("go/README.md output differs from the example at line %d", line)
		}
		return
	}
	t.Fatalf("go/README.md has no go block with the first marked example:\n%s", code)
}

// docsDiffLine returns the 1-based number of the first line that differs, or 0 when the texts are equal.
func docsDiffLine(got, want string) int {
	actual, expected := strings.Split(got, "\n"), strings.Split(want, "\n")
	for i := 0; i < max(len(actual), len(expected)); i++ {
		if i >= len(actual) || i >= len(expected) || actual[i] != expected[i] {
			return i + 1
		}
	}
	return 0
}

// Given a page whose output differs, when the lines are compared, then the failure names the line.
func TestDocsDiffLineNamesTheLine(t *testing.T) {
	if got := docsDiffLine("a\nb", "a\nc"); got != 2 {
		t.Fatalf("want line 2, got %d", got)
	}
	if got := docsDiffLine("a", "a"); got != 0 {
		t.Fatalf("want 0 for equal text, got %d", got)
	}
}

// Given the three pages, when their links are read, then each is a relative file of go/ or starts with https://.
func TestDocsLinksAreRelativeOrHTTPS(t *testing.T) {
	fence := regexp.MustCompile("(?s)```.*?```")
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		text := fence.ReplaceAllString(docsRead(t, name), "")
		for _, m := range link.FindAllStringSubmatch(text, -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			file, _, _ := strings.Cut(target, "#")
			if strings.Contains(file, "://") || strings.HasPrefix(file, "/") || strings.HasPrefix(file, "..") {
				t.Errorf("go/%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			if _, err := os.Stat(file); err != nil {
				t.Errorf("go/%s: link %q names no file in go/", name, target)
			}
		}
	}
}

// Given the changelog, when its top version is read, then it equals Version and the tag form is named.
func TestDocsChangelogTopVersion(t *testing.T) {
	text := docsRead(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(m) < 2 || m[1] != Version {
		t.Fatalf("go/CHANGELOG.md top version: got %v, want %s", m, Version)
	}
	if !strings.Contains(text, "go/v"+Version) {
		t.Errorf("go/CHANGELOG.md lacks the tag go/v%s", Version)
	}
}

// Given the files of go/, when they are read, then none has a replace line for the module or the old path.
func TestDocsNoReplaceLine(t *testing.T) {
	banned := []string{"replace " + "ricemath.com/verify", "github.com/ricemath/" + "ricemath-verify-rust/go"}
	for _, pattern := range []string{"*.md", "*.go", "go.mod"} {
		names, err := filepath.Glob(pattern)
		if err != nil {
			t.Fatal(err)
		}
		for _, name := range names {
			text := docsRead(t, name)
			for _, b := range banned {
				if strings.Contains(text, b) {
					t.Errorf("go/%s names %q", name, b)
				}
			}
		}
	}
}
