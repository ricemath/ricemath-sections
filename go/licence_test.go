package sections

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenceFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceFiles {
		b, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(b) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

// TestLicenceFilesMatchRoot checks that each copy equals the file at the repository root.
// It skips outside a clone of the repository.
func TestLicenceFilesMatchRoot(t *testing.T) {
	for _, name := range licenceFiles {
		root := repoFile(t, name)
		got, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(root, got) {
			t.Errorf("%s: the copy in go/ differs from the root file", name)
		}
	}
}
