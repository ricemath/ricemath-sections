package sections

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoPath gives the path of rel in the repository (the parent folder of go/).
// It skips the test, or fails it when RICEMATH_REPO_TESTS is 1, if the path is absent.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	p := filepath.Join("..", filepath.FromSlash(rel))
	if _, err := os.Stat(p); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: not found in the repository (RICEMATH_REPO_TESTS=1)", rel)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return p
}

// repoFile reads the file rel, a path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	b, err := os.ReadFile(repoPath(t, rel)) //nolint:gosec // Callers supply only fixed repository test paths.
	if err != nil {
		t.Fatal(err)
	}
	return b
}

// repoDir opens the folder rel, a path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}

func TestRepoHelpers(t *testing.T) {
	if _, err := fs.Stat(repoDir(t, "docs"), "go.md"); err != nil {
		t.Error(err)
	}
	if len(repoFile(t, "Cargo.toml")) == 0 {
		t.Error("Cargo.toml is empty")
	}
}
