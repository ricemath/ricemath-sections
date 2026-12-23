package sections

import (
	"bufio"
	"errors"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// Replay of tests/data/fillets.tsv and tests/data/tapered.tsv (read in place) with the 128 eps tolerance of the Rust test.

func replayFormed[T Float](t *testing.T, file, kind string, eps float64, build func(shape string, p []T) (Shape[T], error)) {
	f, err := os.Open(repoPath(t, "tests/data/"+file))
	if err != nil {
		t.Fatal(err)
	}
	defer closeFormedFile(t, f)
	sc := bufio.NewScanner(f)
	sc.Buffer(make([]byte, 1<<20), 1<<20)
	rows := 0
	for sc.Scan() {
		line := sc.Text()
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		fl := strings.Fields(line)
		if fl[0] != kind {
			continue
		}
		v := formedNumbers(t, fl[3:])
		p := make([]T, 5)
		for i := range p {
			p[i] = T(v[i])
		}
		shape, err := build(fl[1], p)
		if err != nil {
			t.Fatalf("%s %s %s: %v", fl[0], fl[1], fl[2], err)
		}
		s, err := shape.Section()
		if err != nil {
			t.Fatalf("%s %s %s: %v", fl[0], fl[1], fl[2], err)
		}
		got := []float64{float64(s.Area), float64(s.Cx), float64(s.Cy), float64(s.Ixx), float64(s.Iyy), float64(s.Ixy)}
		for i, want := range v[5:] {
			scale := math.Abs(want)
			if i == 5 {
				scale = math.Abs(float64(s.Polar))
			}
			if math.Abs(got[i]-want) > 128*eps*scale {
				t.Errorf("%s %s %s field %d: %g vs %g", fl[0], fl[1], fl[2], i, got[i], want)
			}
		}
		rows++
	}
	if err := sc.Err(); err != nil {
		t.Fatal(err)
	}
	if rows == 0 {
		t.Fatalf("no %s rows in %s", kind, file)
	}
}

func filletedBuild[T Float](shape string, p []T) (Shape[T], error) {
	switch shape {
	case "channel":
		return NewChannelFilleted(p[0], p[1], p[2], p[3], p[4])
	case "tee":
		return NewTeeFilleted(p[0], p[1], p[2], p[3], p[4])
	case "angle":
		return NewAngleFilleted(p[1], p[0], p[2], p[4])
	}
	panic("unknown shape " + shape)
}

func taperedBuild[T Float](shape string, p []T) (Shape[T], error) {
	switch shape {
	case "i":
		return NewIShapeSymmetricTapered(p[0], p[1], p[2], p[3], p[4])
	case "channel":
		return NewChannelTapered(p[0], p[1], p[2], p[3], p[4])
	}
	panic("unknown shape " + shape)
}

func TestFilletedReferences(t *testing.T) {
	replayFormed(t, "fillets.tsv", "f64", 0x1p-52, filletedBuild[float64])
	replayFormed(t, "fillets.tsv", "f32", 0x1p-23, filletedBuild[float32])
}

func TestTaperedReferences(t *testing.T) {
	replayFormed(t, "tapered.tsv", "f64", 0x1p-52, taperedBuild[float64])
	replayFormed(t, "tapered.tsv", "f32", 0x1p-23, taperedBuild[float32])
}

func TestZeroRadiusAndSlopeKeepSharpResults(t *testing.T) {
	sharp, err := NewChannel[float64](10, 6, 1, 0.5)
	if err != nil {
		t.Fatal(err)
	}
	want, err := sharp.Section()
	if err != nil {
		t.Fatal(err)
	}
	f, err := NewChannelFilleted[float64](10, 6, 1, 0.5, 0)
	if err != nil {
		t.Fatal(err)
	}
	if got, serr := f.Section(); serr != nil || got != want {
		t.Errorf("zero radius changed the channel: %v vs %v", got, want)
	}
	tp, err := NewChannelTapered[float64](10, 6, 1, 0.5, 0)
	if err != nil {
		t.Fatal(err)
	}
	if got, serr := tp.Section(); serr != nil || got != want {
		t.Errorf("zero slope changed the channel")
	}
}

func TestFilletedAndTaperedInvalidInput(t *testing.T) {
	var bad *InvalidInputError
	if _, err := NewTeeFilleted[float64](10, 6, 1, 0.5, 2.75); !errors.As(err, &bad) || bad.Name != "root_radius" {
		t.Errorf("radius equal to the clear overhang: %v", err)
	}
	if _, err := NewAngleFilleted[float64](6, 10, 0.5, -1); !errors.As(err, &bad) {
		t.Errorf("negative radius: %v", err)
	}
	if _, err := NewChannelFilleted[float64](10, 6, 1, 0.5, math.NaN()); !errors.As(err, &bad) {
		t.Errorf("NaN radius: %v", err)
	}
	if _, err := NewChannelTapered[float64](10, 6, 1, 0.5, -0.1); !errors.As(err, &bad) || bad.Name != "slope" {
		t.Errorf("negative slope: %v", err)
	}
	if _, err := NewIShapeSymmetricTapered[float64](10, 6, 1, 0.5, 5); !errors.As(err, &bad) || bad.Name != "slope" {
		t.Errorf("root thickness at half depth: %v", err)
	}
}

// Given the documented calls, when run, then their rounded area outputs match the pages.
func TestFormedDocumentedAreas(t *testing.T) {
	repoPath(t, "docs/go.md")
	cases := []struct {
		name  string
		build func() (Shape[float64], error)
	}{
		{"NewChannelFilleted", func() (Shape[float64], error) { return NewChannelFilleted(10.0, 6.0, 1.0, 0.5, 0.4) }},
		{"NewTeeFilleted", func() (Shape[float64], error) { return NewTeeFilleted(10.0, 6.0, 1.0, 0.5, 0.4) }},
		{"NewAngleFilleted", func() (Shape[float64], error) { return NewAngleFilleted(6.0, 10.0, 1.0, 0.4) }},
		{"NewIShapeSymmetricTapered", func() (Shape[float64], error) { return NewIShapeSymmetricTapered(10.0, 6.0, 1.0, 0.5, 0.1) }},
		{"NewChannelTapered", func() (Shape[float64], error) { return NewChannelTapered(10.0, 6.0, 1.0, 0.5, 0.1) }},
	}
	for _, c := range cases {
		shape, err := c.build()
		if err != nil {
			t.Fatal(err)
		}
		s, err := shape.Section()
		if err != nil {
			t.Fatal(err)
		}
		for _, path := range []string{"docs/go.md", "go/README.md"} {
			data := repoFile(t, path)
			_, body, found := strings.Cut(string(data), "### "+c.name+"\n")
			if !found {
				t.Fatalf("%s: missing %s", path, c.name)
			}
			body, _, _ = strings.Cut(body, "\n### ")
			if !strings.Contains(body, fmt.Sprintf("s.Area = %.6f", s.Area)) {
				t.Errorf("%s: %s output", path, c.name)
			}
		}
	}
}

func closeFormedFile(t *testing.T, f *os.File) {
	t.Helper()
	if err := f.Close(); err != nil {
		t.Error(err)
	}
}

func formedNumbers(t *testing.T, fields []string) []float64 {
	t.Helper()
	values := make([]float64, len(fields))
	for i, field := range fields {
		x, err := strconv.ParseFloat(field, 64)
		if err != nil {
			t.Fatal(err)
		}
		values[i] = x
	}
	return values
}
