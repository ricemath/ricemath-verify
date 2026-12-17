package verify

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

// Given the module folder, when license files are read, then each file exists and is not empty.
func TestLicenceFiles(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		t.Run(name, func(t *testing.T) {
			data, err := fs.ReadFile(os.DirFS("."), name)
			if err != nil {
				t.Fatal(err)
			}
			if len(data) == 0 {
				t.Fatalf("%s is empty", name)
			}
		})
	}
}

// Given a clone, when license copies are compared, then each matches its root file.
func TestLicenceCopies(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		t.Run(name, func(t *testing.T) {
			original := repoFile(t, name)
			copied, err := fs.ReadFile(os.DirFS("."), name)
			if err != nil {
				t.Fatal(err)
			}
			if !bytes.Equal(copied, original) {
				t.Fatalf("%s differs from the root file", name)
			}
		})
	}
}
