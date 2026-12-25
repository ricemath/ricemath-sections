package sections

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

// TestPrincipalUncertainGradientsMatchTheReferenceTable reads the repository reference table
// (made by tools/oracle) and checks the gradient of each output at the tolerance of the Rust
// test, and that the plain values have the same bits as PrincipalOf.
func TestPrincipalUncertainGradientsMatchTheReferenceTable(t *testing.T) {
	b, err := os.ReadFile(repoPath(t, "tests/data/uncertain_principal_reference.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	outIndex := map[string]int{"i1": 0, "i2": 1, "theta": 2}
	rows := 0
	for _, line := range strings.Split(string(b), "\n") {
		if line == "" || line[0] == '#' {
			continue
		}
		f := strings.Split(line, "\t")
		if f[0] != "principal" {
			continue
		}
		v, want := parseList(t, f[2]), parseList(t, f[3])
		zero := make([]float64, 3)
		p, err := PrincipalPropagate(v, zero, nil)
		if err != nil {
			t.Fatalf("%v: %v", v, err)
		}
		plain := PrincipalOf(Moments[float64]{Ixx: v[0], Iyy: v[1], Ixy: v[2]})
		if math.Float64bits(p.Output.I1.Value) != math.Float64bits(plain.I1) ||
			math.Float64bits(p.Output.I2.Value) != math.Float64bits(plain.I2) {
			t.Errorf("%v: value bits differ from PrincipalOf", v)
		}
		o := outIndex[f[1]]
		for i := range 3 {
			if !closeTo(p.Gradient[o][i], want[i], 1e-9) {
				t.Errorf("%s %v: gradient[%d] = %g, want %g", f[1], v, i, p.Gradient[o][i], want[i])
			}
		}
		rows++
	}
	if rows < 18 {
		t.Errorf("only %d principal rows", rows)
	}
}

// TestPrincipalUStdDevFromInputs checks that the standard deviation of I1 is the
// propagated one for a case with uncertain inputs.
func TestPrincipalUStdDevFromInputs(t *testing.T) {
	out, err := PrincipalU(Measured[float64]{Value: 5, StdDev: 0.1}, Measured[float64]{Value: 2, StdDev: 0.1}, Measured[float64]{Value: 0.5, StdDev: 0})
	if err != nil {
		t.Fatal(err)
	}
	// I1 gradient is (0.5 + d/4r, 0.5 - d/4r, c/r) with d = 3, c = 0.5, r = hypot(1.5, 0.5).
	r := math.Hypot(1.5, 0.5)
	gd := 3 * 0.25 / r
	want := math.Sqrt(math.Pow(0.5+gd, 2)*0.01 + math.Pow(0.5-gd, 2)*0.01)
	if !closeTo(out.I1.StdDev, want, 1e-12) {
		t.Errorf("I1 std_dev = %g, want %g", out.I1.StdDev, want)
	}
	if out.Theta.Err != nil {
		t.Errorf("theta should be available, got %v", out.Theta.Err)
	}
}

// TestPrincipalUCornerGivesUnavailableTheta covers the edge case of the cone ixx = iyy, ixy = 0:
// theta is unavailable and the outputs carry the near_limit warning.
func TestPrincipalUCornerGivesUnavailableTheta(t *testing.T) {
	out, err := PrincipalU(Measured[float64]{Value: 2, StdDev: 0.1}, Measured[float64]{Value: 2, StdDev: 0.1}, Measured[float64]{Value: 0, StdDev: 0.1})
	if err != nil {
		t.Fatal(err)
	}
	var unavailable *UnavailableError
	if !errors.As(out.Theta.Err, &unavailable) {
		t.Errorf("theta at the cone: err = %v, want *UnavailableError", out.Theta.Err)
	}
	if out.I1.Warning == nil || out.I1.Warning.Kind != "near_limit" {
		t.Errorf("I1 at the cone: warning = %v, want near_limit", out.I1.Warning)
	}
}

// TestPrincipalURejectsABadStdDev gives one invalid input: a negative standard deviation.
func TestPrincipalURejectsABadStdDev(t *testing.T) {
	_, err := PrincipalU(Measured[float64]{Value: 5, StdDev: 0.1}, Measured[float64]{Value: 2, StdDev: -1}, Measured[float64]{Value: 0.5, StdDev: 0})
	var bad *BadStdDevError
	if !errors.As(err, &bad) {
		t.Fatalf("err = %v, want *BadStdDevError", err)
	}
}
