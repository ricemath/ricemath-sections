package sections

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sections-rust/go/internal/fixture"
)

func TestVersion(t *testing.T) {
	b, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(b), "\nversion = \""+Version+"\"\n") {
		t.Errorf("Cargo.toml has no version line for %q", Version)
	}
}

func near[T Float](a, b T, tol float64) bool { return math.Abs(float64(a)-float64(b)) <= tol }

func rotationKeepsTheInvariants[T Float](t *testing.T, tol float64) {
	t.Helper()
	m := Moments[T]{Ixx: 5, Iyy: 2, Ixy: 1.5}
	p0 := PrincipalOf(m)
	for k := range 12 {
		r := Rotate(m, fromF64[T](0.3*float64(k)))
		p1 := PrincipalOf(r)
		if !near(r.Ixx+r.Iyy, 7, tol) || !near(p0.I1, p1.I1, tol) || !near(p0.I2, p1.I2, tol) {
			t.Errorf("k = %d: %v %v", k, r, p1)
		}
	}
	if r := Rotate(m, p0.Theta); !near(r.Ixx, p0.I1, tol) || !near(r.Ixy, 0, tol) {
		t.Errorf("rotation to the principal axes: %v", r)
	}
	if got := Rotate(m, 0); got != m {
		t.Errorf("zero rotation: %v", got)
	}
}

func principalAxesOfADiagonalTensor[T Float](t *testing.T) {
	t.Helper()
	halfPi := fromF64[T](math.Pi / 2)
	for _, c := range []struct {
		m    Moments[T]
		want Principal[T]
	}{
		{Moments[T]{1, 4, 0}, Principal[T]{4, 1, halfPi}},
		{Moments[T]{1, 1, T(math.Copysign(0, -1))}, Principal[T]{1, 1, 0}},
	} {
		if p := PrincipalOf(c.m); p != c.want {
			t.Errorf("PrincipalOf(%v) = %v, want %v", c.m, p, c.want)
		}
	}
	// The angle -pi/2 is not in the range: the same axis is given as +pi/2.
	if p := PrincipalOf(Moments[T]{1, 4, fromF64[T](1e-30)}); p.Theta != halfPi || piOf[T]() != 2*halfPi {
		t.Errorf("theta = %v", p.Theta)
	}
}

func shiftIsTheParallelAxisRule[T Float](t *testing.T) {
	t.Helper()
	got := Shift(Moments[T]{1, 2, 0.5}, 4, 2, -1)
	if want := (Moments[T]{5, 18, -7.5}); got != want {
		t.Errorf("Shift = %v, want %v", got, want)
	}
}

func TestTransform(t *testing.T) {
	rotationKeepsTheInvariants[float64](t, 1e-14)
	rotationKeepsTheInvariants[float32](t, 5e-6)
	principalAxesOfADiagonalTensor[float64](t)
	principalAxesOfADiagonalTensor[float32](t)
	shiftIsTheParallelAxisRule[float64](t)
	shiftIsTheParallelAxisRule[float32](t)
	if sqrt(float32(2)) != float32(math.Sqrt2) || sqrt(9.0) != 3 {
		t.Error("sqrt")
	}
}

func as[E error](err error) bool {
	var target E
	return errors.As(err, &target)
}

func TestErrors(t *testing.T) {
	sentinels := []error{ErrInvalidInput, ErrTooFewVertices, ErrZeroArea, ErrOutOfRange}
	for i, c := range []struct {
		err  error
		as   func(error) bool
		text string
	}{
		{&InvalidInputError{"width", "x"}, as[*InvalidInputError], "invalid input width: x"},
		{&TooFewVerticesError{2}, as[*TooFewVerticesError], "a polygon needs at least 3 vertices, got 2"},
		{&ZeroAreaError{}, as[*ZeroAreaError], "the area is 0"},
		{&OutOfRangeError{"ixx"}, as[*OutOfRangeError], "result ixx is out of the range of the float type"},
	} {
		wrapped := errors.Join(errors.New("context"), c.err)
		for j, s := range sentinels {
			if errors.Is(wrapped, s) != (i == j) {
				t.Errorf("errors.Is(%v, %v) = %v", c.err, s, i != j)
			}
		}
		if !c.as(wrapped) || c.err.Error() != c.text {
			t.Errorf("%T: As failed or text %q, want %q", c.err, c.err.Error(), c.text)
		}
	}
}

func TestFixtureReader(t *testing.T) {
	for name, rows := range map[string]int{"sections": 541, "torsion": 110, "plastic": 15} {
		tab, err := fixture.Read("../tests/fixtures/" + name + ".tsv")
		if err != nil {
			t.Fatal(err)
		}
		if len(tab.Rows) != rows || tab.Col("k") != len(tab.Columns)-1 || tab.Col("absent") != -1 {
			t.Errorf("%s: %d rows, columns %v", name, len(tab.Rows), tab.Columns)
		}
	}
	path := t.TempDir() + "/bad.tsv"
	if err := os.WriteFile(path, []byte("# c\na\tb\n1\n"), 0o600); err != nil {
		t.Fatal(err)
	}
	if _, err := fixture.Read(path); err == nil {
		t.Error("a short row was accepted")
	}
	for _, f := range []string{"-", "*"} {
		if _, ok, err := fixture.Float(f); ok || err != nil {
			t.Errorf("Float(%q): %v %v", f, ok, err)
		}
	}
	if v, err := fixture.Floats("1.5,-2"); err != nil || len(v) != 2 || v[0] != 1.5 || v[1] != -2 {
		t.Errorf("Floats: %v %v", v, err)
	}
	if _, err := fixture.Floats("1,x"); err == nil {
		t.Error("a bad number was accepted")
	}
}
