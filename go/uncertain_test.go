package sections

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func closeTo(a, b, rel float64) bool {
	return math.Abs(a-b) <= rel*math.Abs(b)+1e-300 || math.Abs(a-b) < 1e-12
}

func parseList(t *testing.T, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, ",")
	out := make([]float64, 0, len(parts))
	for _, f := range parts {
		x, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, x)
	}
	return out
}

func plainOf(t *testing.T, name string, v []float64) []float64 {
	t.Helper()
	var j float64
	var err error
	switch name {
	case "torsion_circle":
		j, err = TorsionCircle(v[0])
	case "torsion_hollow_circle":
		j, err = TorsionHollowCircle(v[0], v[1])
	case "torsion_ellipse":
		j, err = TorsionEllipse(v[0], v[1])
	case "torsion_equilateral_triangle":
		j, err = TorsionEquilateralTriangle(v[0])
	case "torsion_rectangle":
		j, err = TorsionRectangle(v[0], v[1])
	case "shift":
		m := Shift(Moments[float64]{v[0], v[1], v[2]}, v[3], v[4], v[5])
		return []float64{m.Ixx, m.Iyy, m.Ixy}
	case "rotate":
		m := Rotate(Moments[float64]{v[0], v[1], v[2]}, v[3])
		return []float64{m.Ixx, m.Iyy, m.Ixy}
	default:
		t.Fatalf("unknown function %s", name)
	}
	if err != nil {
		t.Fatal(err)
	}
	return []float64{j}
}

// propagateOf gives the outputs, their gradients and a warning for the named function.
func propagateOf(t *testing.T, name string, v, s []float64) (outs []Uncertain[float64], grads [][]float64) {
	t.Helper()
	var p Propagated[float64]
	var m MomentsPropagated[float64]
	var err error
	switch name {
	case "torsion_circle":
		p, err = TorsionCirclePropagate(v, s, nil)
	case "torsion_hollow_circle":
		p, err = TorsionHollowCirclePropagate(v, s, nil)
	case "torsion_ellipse":
		p, err = TorsionEllipsePropagate(v, s, nil)
	case "torsion_equilateral_triangle":
		p, err = TorsionEquilateralTrianglePropagate(v, s, nil)
	case "torsion_rectangle":
		p, err = TorsionRectanglePropagate(v, s, nil)
	case "shift":
		m, err = ShiftPropagate(v, s, nil)
	case "rotate":
		m, err = RotatePropagate(v, s, nil)
	}
	if err != nil {
		t.Fatalf("%s %v: %v", name, v, err)
	}
	if name == "shift" || name == "rotate" {
		return []Uncertain[float64]{m.Output.Ixx, m.Output.Iyy, m.Output.Ixy}, m.Gradient[:]
	}
	return []Uncertain[float64]{p.Output}, [][]float64{p.Gradient}
}

func TestUncertainReplaysTheReferenceTable(t *testing.T) {
	data := readDocFile(t, "testdata/uncertain_reference.tsv")
	rows := 0
	for _, line := range strings.Split(data, "\n") {
		if line == "" || line[0] == '#' {
			continue
		}
		f := strings.Split(line, "\t")
		name, out := f[0], f[1]
		v, want := parseList(t, f[2]), parseList(t, f[3])
		o := 0
		switch out {
		case "iyy":
			o = 1
		case "ixy":
			o = 2
		}
		s := make([]float64, len(v))
		variance := 0.0
		for i := range v {
			s[i] = 0.01 * math.Abs(v[i])
			variance += want[i] * want[i] * s[i] * s[i]
		}
		plain := plainOf(t, name, v)
		outs, grads := propagateOf(t, name, v, s)
		if math.Float64bits(outs[o].Value) != math.Float64bits(plain[o]) {
			t.Errorf("%s %v: value bits differ", name, v)
		}
		for i := range v {
			if !closeTo(grads[o][i], want[i], 1e-9) {
				t.Errorf("%s %v: gradient[%d] = %g, want %g", name, v, i, grads[o][i], want[i])
			}
		}
		if outs[o].Warning == nil && !closeTo(outs[o].StdDev, math.Sqrt(variance), 1e-9) {
			t.Errorf("%s %v: std_dev = %g, want %g", name, v, outs[o].StdDev, math.Sqrt(variance))
		}
		// All inputs exact: std_dev 0, and the gradient is still given.
		outs, _ = propagateOf(t, name, v, make([]float64, len(v)))
		if outs[o].StdDev != 0 {
			t.Errorf("%s %v: exact inputs give std_dev %g", name, v, outs[o].StdDev)
		}
		rows++
	}
	if rows < 30 {
		t.Errorf("only %d rows", rows)
	}
}

func TestUncertainReferenceCopyEqualsTheRepositoryTable(t *testing.T) {
	copyData, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	original, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if err != nil {
		t.Skip("the module is used alone: no repository table")
	}
	if !bytes.Equal(copyData, original) {
		t.Error("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}

func TestUncertainUFormsGiveThePlainValueAndFloat32(t *testing.T) {
	plain, err := TorsionHollowCircle(10.0, 1.0)
	if err != nil {
		t.Fatal(err)
	}
	u, err := TorsionHollowCircleU(Measured[float64]{10, 0.1}, Measured[float64]{1, 0.05})
	if err != nil || math.Float64bits(u.Value) != math.Float64bits(plain) || u.StdDev <= 0 || u.Warning != nil {
		t.Errorf("hollow circle: %v, %v", u, err)
	}
	plain32, err := TorsionCircle(float32(10))
	if err != nil {
		t.Fatal(err)
	}
	u32, err := TorsionCircleU(Measured[float32]{10, 0.1})
	if err != nil || math.Float32bits(u32.Value) != math.Float32bits(plain32) || u32.StdDev <= 0 {
		t.Errorf("circle f32: %v, %v", u32, err)
	}
	e, err := TorsionEllipseU(Measured[float64]{6, 0.1}, Measured[float64]{4, 0.1})
	if err != nil || e.StdDev <= 0 {
		t.Errorf("ellipse: %v, %v", e, err)
	}
	tr, err := TorsionEquilateralTriangleU(Measured[float64]{4, 0.05})
	if err != nil || tr.StdDev <= 0 {
		t.Errorf("triangle: %v, %v", tr, err)
	}
}

func TestUncertainUFormsOfRectangleShiftAndRotate(t *testing.T) {
	r, err := TorsionRectangleU(Measured[float64]{6, 0.1}, Measured[float64]{4, 0.1})
	if err != nil || r.StdDev <= 0 || r.Warning != nil {
		t.Errorf("rectangle: %v, %v", r, err)
	}
	sh, err := ShiftU(Measured[float64]{5, 0.1}, Measured[float64]{2, 0.1}, Exact(0.5), Measured[float64]{3, 0.1}, Measured[float64]{1, 0.01}, Measured[float64]{2, 0.01})
	if err != nil || sh.Ixx.StdDev <= 0 {
		t.Errorf("shift: %v, %v", sh, err)
	}
	ro, err := RotateU(Measured[float64]{5, 0.1}, Measured[float64]{2, 0.1}, Exact(0.5), Measured[float64]{0.3, 0.01})
	if err != nil || ro.Ixy.StdDev <= 0 {
		t.Errorf("rotate: %v, %v", ro, err)
	}
}

func TestUncertainErrorsNameTheInput(t *testing.T) {
	for _, bad := range []float64{-0.1, math.Inf(1), math.NaN()} {
		_, err := TorsionHollowCircleU(Measured[float64]{10, 0.1}, Measured[float64]{1, bad})
		var sd *BadStdDevError
		if !errors.As(err, &sd) || sd.Input != "thickness" || !strings.Contains(err.Error(), "std_dev") {
			t.Errorf("std_dev %g: %v", bad, err)
		}
		if _, err := NewMeasured(1.0, bad); !errors.As(err, &sd) || sd.Input != "" {
			t.Errorf("NewMeasured %g: %v", bad, err)
		}
	}
	// The plain error of the nominal value.
	_, err := TorsionCircleU(Measured[float64]{-1, 0.1})
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "diameter" || !errors.Is(err, ErrInvalidInput) {
		t.Errorf("plain error: %v", err)
	}
	// A wall that is too thick, as the plain call.
	if _, err := TorsionHollowCircleU(Measured[float64]{2, 0.1}, Measured[float64]{1, 0.1}); !errors.As(err, &in) || in.Name != "thickness" {
		t.Errorf("wall error: %v", err)
	}
	// A wrong length.
	if _, err := TorsionCirclePropagate([]float64{1, 2}, []float64{0, 0}, nil); !errors.As(err, &in) {
		t.Errorf("length error: %v", err)
	}
}

func TestUncertainCorrelationMatrix(t *testing.T) {
	v, s := []float64{6, 4}, []float64{0.1, 0.2}
	for _, c := range [][][]float64{
		{{1, 0.5}, {0.4, 1}},
		{{1, 0}, {0, 2}},
		{{1, 1.5}, {1.5, 1}},
		{{1, 0}},
	} {
		var bc *BadCorrelationError
		if _, err := TorsionEllipsePropagate(v, s, c); !errors.As(err, &bc) {
			t.Errorf("matrix %v: %v", c, err)
		}
	}
	// Full correlation: the std_dev is |g . u|.
	p, err := TorsionEllipsePropagate(v, s, [][]float64{{1, 1}, {1, 1}})
	if err != nil {
		t.Fatal(err)
	}
	want := math.Abs(p.Gradient[0]*s[0] + p.Gradient[1]*s[1])
	if !closeTo(p.Output.StdDev, want, 1e-12) {
		t.Errorf("std_dev %g, want %g", p.Output.StdDev, want)
	}
	// The identity matrix gives the same result as none.
	q, err := TorsionEllipsePropagate(v, s, [][]float64{{1, 0}, {0, 1}})
	if err != nil {
		t.Fatal(err)
	}
	n, err := TorsionEllipsePropagate(v, s, nil)
	if err != nil {
		t.Fatal(err)
	}
	if q.Output.StdDev != n.Output.StdDev {
		t.Errorf("identity %g, none %g", q.Output.StdDev, n.Output.StdDev)
	}
}

func TestUncertainNearLimitWarning(t *testing.T) {
	u, err := TorsionCircleU(Measured[float64]{10, 5})
	if err != nil || u.Warning == nil || u.Warning.Input != "diameter" || u.Err != nil {
		t.Fatalf("circle: %v, %v", u, err)
	}
	if !strings.Contains(u.String(), "near_limit: diameter") {
		t.Errorf("String: %s", u)
	}
	h, err := TorsionHollowCircleU(Measured[float64]{10, 0.1}, Measured[float64]{4.8, 0.1})
	if err != nil || h.Warning == nil || h.Warning.Input != "thickness" {
		t.Errorf("hollow circle: %v, %v", h, err)
	}
	// Far from every limit: no warning, and the string has none.
	f, err := TorsionCircleU(Measured[float64]{10, 0.1})
	if err != nil {
		t.Fatal(err)
	}
	if f.Warning != nil || strings.Contains(f.String(), "warning") {
		t.Errorf("no warning expected: %s", f)
	}
}

func TestUncertainRectangleCorner(t *testing.T) {
	p, err := TorsionRectanglePropagate([]float64{5, 5}, []float64{0.1, 0.1}, nil)
	if err != nil || p.Output.Warning == nil || p.Output.Warning.Kind != "near_limit" {
		t.Fatalf("corner: %v, %v", p.Output, err)
	}
	// The step is 0, so the std_dev is that of the side that gives u and the gradient agrees.
	side, err := TorsionRectanglePropagate([]float64{5.5, 4.5}, []float64{0.1, 0.1}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if side.Output.Warning != nil {
		t.Errorf("a point 5 std_dev from the seam has a warning: %v", side.Output)
	}
	var g2 float64
	for _, g := range p.Gradient {
		g2 += g * g * 0.01
	}
	if !closeTo(p.Output.StdDev, math.Sqrt(g2), 1e-12) {
		t.Errorf("std_dev %g does not agree with the gradient %v", p.Output.StdDev, p.Gradient)
	}
}

func TestUncertainUnavailableOutput(t *testing.T) {
	// A non-finite std_dev gives NaN and an Err that errors.As reads.
	u := finishOut(1.0, math.Inf(1), nil)
	var un *UnavailableError
	if !errors.As(u.Err, &un) || !math.IsNaN(u.Value) || !math.IsNaN(u.StdDev) {
		t.Errorf("unavailable: %v", u)
	}
	if !strings.HasPrefix(u.String(), "unavailable: ") {
		t.Errorf("String: %s", u)
	}
	// A function with one output gives the error.
	_, err := single(1.0, []float64{math.NaN()}, 0, nil)
	if !errors.As(err, &un) {
		t.Errorf("one output: %v", err)
	}
}
