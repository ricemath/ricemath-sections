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

func readGoDoc(t *testing.T) string {
	t.Helper()
	b, err := os.ReadFile("../docs/go.md")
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
	guide := readGoDoc(t)
	b, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	source := string(b)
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
	guide := readGoDoc(t)
	b, err := os.ReadFile("torsion_test.go")
	if err != nil {
		t.Fatal(err)
	}
	_, file := parseGoDoc(t, "torsion_test.go", string(b))
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustItemHasAGoForm" {
			continue
		}
		ast.Inspect(fn.Body, func(n ast.Node) bool {
			assign, ok := n.(*ast.AssignStmt)
			if !ok || len(assign.Lhs) != 1 {
				return true
			}
			name, ok := assign.Lhs[0].(*ast.Ident)
			if !ok || name.Name != "forms" {
				return true
			}
			forms, ok := assign.Rhs[0].(*ast.CompositeLit)
			if !ok {
				t.Fatal("forms is not a map literal")
			}
			for _, element := range forms.Elts {
				pair, ok := element.(*ast.KeyValueExpr)
				if !ok {
					t.Fatal("forms entry is not a key/value pair")
				}
				value := pair.Value
				if generic, ok := value.(*ast.IndexExpr); ok {
					value = generic.X
				}
				form, ok := value.(*ast.Ident)
				if !ok {
					t.Fatal("forms entry is not a named Go item")
				}
				count++
				if !strings.Contains(guide, "`"+form.Name+"`") {
					t.Errorf("docs/go.md: missing Go form %s", form.Name)
				}
			}
			return false
		})
	}
	if count == 0 {
		t.Fatal("no forms found in TestEveryRustItemHasAGoForm")
	}
}
