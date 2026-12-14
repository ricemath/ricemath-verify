package verify

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

const pagesModule = "github.com/ricemath/ricemath-verify-rust/go"

// pagesImports and pagesGuard let each snippet use any of these packages without an unused-import fault.
const pagesImports = "import (\n\t\"bytes\"\n\t\"errors\"\n\t\"fmt\"\n\t\"io\"\n\t\"log\"\n\t\"math\"\n\t\"os\"\n\n\tverify \"" + pagesModule + "\"\n)\n"

const pagesGuard = "var (\n\t_ = bytes.NewBuffer\n\t_ = errors.New\n\t_ = io.Discard\n\t_ = math.Pi\n\t_ = os.Exit\n\t_ = log.Println\n)\n"

type pagesExample struct{ code, want string }

// pagesRun builds a module outside the tree that replaces the package with this checkout, then runs it.
func pagesRun(t *testing.T, source string) string {
	t.Helper()
	here, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	mod := "module example\n\ngo 1.24\n\nrequire " + pagesModule + " v0.0.0\n\nreplace " + pagesModule + " => " + here + "\n"
	for name, text := range map[string]string{"go.mod": mod, "main.go": source} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOTOOLCHAIN=local", "GOPROXY=off", "GOWORK=off", "GOFLAGS=-mod=mod")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\nsource:\n%s", err, out, source)
	}
	return string(out)
}

// Given the examples of go/README.md, when each one runs, then its output equals the text block after it.
func TestPageGoExamplesMatchTheirOutput(t *testing.T) {
	page := docsRead(t, "README.md")
	pairs := regexp.MustCompile("(?s)```go\n(.*?)\n```\n\nOutput:\n\n```text\n(.*?)```").FindAllStringSubmatch(page, -1)
	if len(pairs) < 40 {
		t.Fatalf("want at least 40 examples with an output block, got %d", len(pairs))
	}
	var snippets []pagesExample
	for _, pair := range pairs {
		example := pagesExample{code: pair[1], want: pair[2]}
		if strings.HasPrefix(example.code, "package main") {
			got := pagesRun(t, example.code+"\n")
			if strings.TrimRight(got, "\n") != strings.TrimRight(example.want, "\n") {
				t.Errorf("program output differs:\ngot:\n%s\nwant:\n%s", got, example.want)
			}
			continue
		}
		snippets = append(snippets, example)
	}
	source := "package main\n\n" + pagesImports + pagesGuard
	calls := make([]string, 0, len(snippets))
	for i, example := range snippets {
		body := "\t" + strings.ReplaceAll(example.code, "\n", "\n\t")
		source += fmt.Sprintf("\nfunc example%d() {\n%s\n}\n", i, body)
		calls = append(calls, fmt.Sprintf("\tfmt.Println(\"=== %d\")\n\texample%d()", i, i))
	}
	source += "\nfunc main() {\n" + strings.Join(calls, "\n") + "\n}\n"
	parts := regexp.MustCompile(`(?m)^=== \d+\n`).Split(pagesRun(t, source), -1)[1:]
	if len(parts) != len(snippets) {
		t.Fatalf("want %d outputs, got %d", len(snippets), len(parts))
	}
	for i, example := range snippets {
		if strings.TrimRight(parts[i], "\n") != strings.TrimRight(example.want, "\n") {
			t.Errorf("example %d differs:\n%s\ngot:\n%s\nwant:\n%s", i, example.code, parts[i], example.want)
		}
	}
}

// Given go/README.md, when it is read, then each function of the Go map has its own section.
func TestPageGoHasASectionForEveryFunction(t *testing.T) {
	page := docsRead(t, "README.md")
	doc := docsRead(t, "../docs/go.md")
	for _, row := range regexp.MustCompile("(?m)^\\| `[a-z0-9_]+` \\| `([A-Za-z0-9]+)` \\|").FindAllStringSubmatch(doc, -1) {
		if !strings.Contains(page, "\n### `"+row[1]+"`\n") {
			t.Errorf("go/README.md: no section for %s", row[1])
		}
	}
}
