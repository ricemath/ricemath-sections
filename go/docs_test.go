package sections

import (
	"go/ast"
	"go/doc"
	"go/parser"
	"go/token"
	"os"
	"strings"
	"testing"
)

func readDocFile(t *testing.T, path string) string {
	t.Helper()
	b, err := os.ReadFile(path) //nolint:gosec // Callers supply only fixed repository test paths.
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

func parseGoDoc(t *testing.T, path, source string) (*token.FileSet, *ast.File) {
	t.Helper()
	fs := token.NewFileSet()
	f, err := parser.ParseFile(fs, path, source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	return fs, f
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	guide := string(repoFile(t, "docs/go.md"))
	source := readDocFile(t, "example_test.go")
	fs, file := parseGoDoc(t, "example_test.go", source)
	var want strings.Builder
	count := 0
	for _, example := range doc.Examples(file) {
		if example.Name != "Composite" && example.Name != "_errors" {
			continue
		}
		count++
		body := source[fs.Position(example.Code.Pos()).Offset:fs.Position(example.Code.End()).Offset]
		_, marked, ok := strings.Cut(body, "// docs:start\n")
		code, _, ended := strings.Cut(marked, "\t// docs:end")
		if !ok || !ended {
			t.Fatalf("Example%s: missing docs markers", example.Name)
		}
		lines := strings.Split(strings.TrimSuffix(code, "\n"), "\n")
		for i := range lines {
			lines[i] = strings.TrimPrefix(lines[i], "\t")
		}
		if !strings.Contains(guide, "```go\n"+strings.Join(lines, "\n")+"\n```") {
			t.Errorf("Example%s: marked code missing from a Go block in docs/go.md", example.Name)
		}
		want.WriteString(example.Output)
	}
	if count != 2 {
		t.Fatalf("found %d marked examples, want 2", count)
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	_, output, ok := strings.Cut(guide, marker)
	got, _, ended := strings.Cut(output, "```")
	if !ok || !ended {
		t.Fatal("docs/go.md: missing expected output block")
	}
	actual, expected := strings.Split(got, "\n"), strings.Split(want.String(), "\n")
	line := strings.Count(guide[:len(guide)-len(output)], "\n") + 1
	for i := 0; i < max(len(actual), len(expected)); i++ {
		var a, e string
		if i < len(actual) {
			a = actual[i]
		}
		if i < len(expected) {
			e = expected[i]
		}
		if a != e || i >= min(len(actual), len(expected)) {
			t.Errorf("docs/go.md:%d: output line %d = %q, want %q", line+i, i+1, a, e)
		}
	}
}

func TestDocsGoNamesEveryItem(t *testing.T) {
	guide := string(repoFile(t, "docs/go.md"))
	_, file := parseGoDoc(t, "torsion_test.go", readDocFile(t, "torsion_test.go"))
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustItemHasAGoForm" {
			continue
		}
		for _, stmt := range fn.Body.List {
			assign, ok := stmt.(*ast.AssignStmt)
			if !ok || len(assign.Lhs) != 1 {
				continue
			}
			name, ok := assign.Lhs[0].(*ast.Ident)
			if !ok || name.Name != "forms" {
				continue
			}
			// Parse the existing coverage map instead of maintaining a second list.
			forms, ok := assign.Rhs[0].(*ast.CompositeLit)
			if !ok {
				t.Fatal("torsion_test.go: forms is not a composite literal")
			}
			for _, element := range forms.Elts {
				pair, ok := element.(*ast.KeyValueExpr)
				if !ok {
					t.Fatal("torsion_test.go: a forms element is not a key: value pair")
				}
				value := pair.Value
				if generic, isGeneric := value.(*ast.IndexExpr); isGeneric {
					value = generic.X
				}
				form, ok := value.(*ast.Ident)
				if !ok {
					t.Fatal("torsion_test.go: a forms value is not a name")
				}
				count++
				if !strings.Contains(guide, "`"+form.Name+"`") {
					t.Errorf("docs/go.md: missing Go form %s", form.Name)
				}
			}
		}
	}
	if count == 0 {
		t.Fatal("no forms found in TestEveryRustItemHasAGoForm")
	}
}

func TestDocsReadmeSections(t *testing.T) {
	readme := readDocFile(t, "README.md")
	heads := []string{
		"# sections",
		"[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sections.svg)](https://pkg.go.dev/ricemath.com/sections)",
		"## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes",
	}
	pos := 0
	for _, h := range heads {
		i := strings.Index(readme[pos:], h)
		if i < 0 {
			t.Fatalf("README.md: %q missing or out of order", h)
		}
		pos += i + len(h)
	}
}

func TestDocsReadmeExample(t *testing.T) {
	readme := readDocFile(t, "README.md")
	source := readDocFile(t, "example_test.go")
	_, marked, _ := strings.Cut(source, "// docs:start\n")
	code, _, ok := strings.Cut(marked, "\t// docs:end")
	if !ok {
		t.Fatal("example_test.go: no marked part")
	}
	_, block, ok := strings.Cut(readme, "```go\n")
	block, _, ended := strings.Cut(block, "```")
	if !ok || !ended {
		t.Fatal("README.md: no go block")
	}
	_, body, _ := strings.Cut(block, "func main() {\n")
	body = strings.TrimSuffix(body, "}\n")
	if body != code {
		t.Error("README.md: go block differs from the first marked part of example_test.go")
	}
	_, out, ok := strings.Cut(readme, "```text\n")
	got, _, ended := strings.Cut(out, "```")
	if !ok || !ended {
		t.Fatal("README.md: no text block")
	}
	_, outMarked, _ := strings.Cut(marked, "\t// Output:\n")
	var want strings.Builder
	for _, l := range strings.Split(outMarked, "\n") {
		rest, found := strings.CutPrefix(l, "\t// ")
		if !found {
			break
		}
		want.WriteString(rest + "\n")
	}
	actual, expected := strings.Split(got, "\n"), strings.Split(want.String(), "\n")
	line := strings.Count(readme[:len(readme)-len(out)], "\n") + 1
	for i := 0; i < max(len(actual), len(expected)); i++ {
		var a, e string
		if i < len(actual) {
			a = actual[i]
		}
		if i < len(expected) {
			e = expected[i]
		}
		if a != e {
			t.Errorf("README.md:%d: output line %d = %q, want %q", line+i, i+1, a, e)
		}
	}
}

func TestDocsLinks(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for rest := stripFences(readDocFile(t, name)); ; {
			_, after, ok := strings.Cut(rest, "](")
			if !ok {
				break
			}
			link, next, _ := strings.Cut(after, ")")
			rest = next
			if strings.HasPrefix(link, "https://") || strings.HasPrefix(link, "#") {
				continue
			}
			if _, err := os.Stat(link); err != nil {
				t.Errorf("%s: link %q is not an existing file in go/", name, link)
			}
		}
	}
}

func TestDocsChangelogVersion(t *testing.T) {
	log := readDocFile(t, "CHANGELOG.md")
	_, rest, ok := strings.Cut(log, "\n## [")
	top, _, _ := strings.Cut(rest, "]")
	if !ok || top != Version {
		t.Errorf("CHANGELOG.md: top version %q, want %q", top, Version)
	}
	if !strings.Contains(log, "go/v"+Version) {
		t.Error("CHANGELOG.md: tag form go/v<version> missing")
	}
}

func TestDocsNoReplaceLine(t *testing.T) {
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	old := "github.com/ricemath/" + "ricemath-sections-rust/go"
	rep := "replace " + "ricemath.com/sections"
	for _, e := range entries {
		if e.IsDir() || e.Name() == "docs_test.go" {
			continue
		}
		text := readDocFile(t, e.Name())
		if strings.Contains(text, old) || strings.Contains(text, rep) {
			t.Errorf("%s: names a replace line or the old module path", e.Name())
		}
	}
}

// stripFences removes the fenced code blocks, which hold no links.
func stripFences(text string) string {
	parts := strings.Split(text, "```")
	var b strings.Builder
	for i := 0; i < len(parts); i += 2 {
		b.WriteString(parts[i])
	}
	return b.String()
}
