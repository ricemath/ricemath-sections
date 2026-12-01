package sections

import (
	"errors"
	"math"
	"testing"
)

func inputChecks[T Float](t *testing.T) {
	t.Helper()
	for _, v := range []T{0, -1, T(math.NaN()), T(math.Inf(1))} {
		if err := checkLength("width", v); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("length %v: %v", v, err)
		}
	}
	for _, err := range []error{checkLength("width", T(1)), checkFinite("dx", T(-3)), checkLess("inner_width", T(1), T(2)), checkWall("thickness", T(0.25), T(1))} {
		if err != nil {
			t.Fatal(err)
		}
	}
	for _, err := range []error{checkFinite("dx", T(math.NaN())), checkLess("inner_width", T(2), T(2)), checkWall("thickness", T(0.5), T(1)), checkWall("thickness", T(math.Inf(1)), T(1))} {
		if !errors.Is(err, ErrInvalidInput) {
			t.Errorf("invalid input: %v", err)
		}
	}
	for _, v := range []T{0, -1, fromF64[T](math.SmallestNonzeroFloat64), T(math.Inf(1))} {
		if _, err := positive("ixx", v); !errors.Is(err, ErrOutOfRange) {
			t.Errorf("positive %v: %v", v, err)
		}
	}
	if v, err := positive("ixx", T(2)); v != 2 || err != nil {
		t.Fatal(v, err)
	}
	if v, err := finite("cx", T(-1)); v != -1 || err != nil {
		t.Fatal(v, err)
	}
	if _, err := finite("cx", T(math.NaN())); !errors.Is(err, ErrOutOfRange) {
		t.Fatal(err)
	}
}

func TestInput(t *testing.T) { inputChecks[float32](t); inputChecks[float64](t) }

func TestFinish(t *testing.T) {
	l := local[float64]{ox: 1e6, area: 1, cx: 0.5, cy: 0.5, ixx: 1.0 / 12, iyy: 1.0 / 12, xMax: 1, yMax: 1, zpx: 0.25, hasZpx: true}
	s, err := finish(l)
	if err != nil || s.Cx != 1e6+0.5 || s.CLeft != 0.5 || s.Polar != 1.0/6 || s.I1 != s.I2 || s.Theta != 0 || s.ZxTop != 1.0/6 || !s.HasZpx || s.Zpx != 0.25 || s.HasZpy {
		t.Fatal(s, err)
	}
	for _, name := range []string{"ixx", "area", "zpx"} {
		bad := l
		switch name {
		case "ixx":
			bad.ixx = math.Inf(1)
		case "area":
			bad.area = math.Ldexp(1, -1024)
		case "zpx":
			bad.zpx = math.NaN()
		}
		_, err = finish(bad)
		var e *OutOfRangeError
		if !errors.As(err, &e) || e.Name != name {
			t.Fatalf("%s: %v", name, err)
		}
	}
}

func rectangleExact[T Float](t *testing.T) {
	t.Helper()
	r, err := NewRectangle(T(4), T(6))
	if err != nil || r.Width() != 4 || r.Height() != 6 {
		t.Fatal(r, err)
	}
	s, err := r.Section()
	if err != nil || s.Area != 24 || s.Cx != 2 || s.Cy != 3 || s.Ixx != 72 || s.Iyy != 32 || s.Ixy != 0 || s.Zpx != 36 || s.Zpy != 24 {
		t.Fatal(s, err)
	}
}

func TestRectangle(t *testing.T) {
	rectangleExact[float64](t)
	rectangleExact[float32](t)
	_, err := NewRectangle(0.0, 6.0)
	var e *InvalidInputError
	if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &e) || e.Name != "width" {
		t.Fatal(err)
	}
	r, err := NewRectangle(float32(1e30), float32(1e30))
	if err != nil {
		t.Fatal(err)
	}
	if _, err = r.Section(); !errors.Is(err, ErrOutOfRange) {
		t.Fatal(err)
	}
}

func TestCircle(t *testing.T) {
	for _, d := range []float64{1, 0.37, 250} {
		c, err := NewCircle(d)
		if err != nil || c.Diameter() != d {
			t.Fatal(c, err)
		}
		s, err := c.Section()
		if err != nil || s.Ixx != s.Iyy || s.I1 != s.I2 || s.Theta != 0 {
			t.Fatal(s, err)
		}
	}
	if _, err := NewCircle(float32(math.NaN())); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
}

func TestHollowCircle(t *testing.T) {
	_, err := NewHollowCircle(10.0, 5.0)
	var e *InvalidInputError
	if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &e) || e.Name != "thickness" || e.Reason != "must be less than half of the dimension it sits in" {
		t.Fatal(err)
	}
	for _, p := range [][2]float64{{1, 0.1}, {2, 0.75}, {0.3, 0.01}, {100, 5}} {
		h, err := NewHollowCircle(p[0], p[1])
		if err != nil || h.Diameter() != p[0] || h.Thickness() != p[1] {
			t.Fatal(h, err)
		}
		o, _ := NewCircle(p[0])
		i, _ := NewCircle(p[0] - 2*p[1])
		hs, he := h.Section()
		os, oe := o.Section()
		is, ie := i.Section()
		if he != nil || oe != nil || ie != nil {
			t.Fatal(he, oe, ie)
		}
		tol := 64 * (math.Nextafter(1, 2) - 1)
		if !near(hs.Area, os.Area-is.Area, tol*os.Area) || !near(hs.Ixx, os.Ixx-is.Ixx, tol*os.Ixx) || !near(hs.Zpx, os.Zpx-is.Zpx, tol*os.Zpx) || hs.Cx != os.Cx || hs.Cy != os.Cy {
			t.Fatal(hs, os, is)
		}
		if p[0] == 100 && (!near(hs.Area, math.Pi*5*95, 1e-10) || hs.CTop != 50 || !near(hs.ZxTop, hs.Ixx/50, 1e-9)) {
			t.Fatal(hs)
		}
	}
}

func TestRects(t *testing.T) {
	s, err := sectionOfRects([]rect[float64]{{0, 0, 2, 6}})
	if err != nil || s.Area != 12 || s.Cx != 1 || s.Cy != 3 || s.Ixx != 36 || s.Iyy != 4 || s.Ixy != 0 || s.Zpx != 18 || s.Zpy != 6 {
		t.Fatal(s, err)
	}
	s, err = sectionOfRects([]rect[float64]{{0, 3, 4, 1}, {1.5, 0, 1, 3}})
	top, stem := 3.5-18.5/7, 1.5-18.5/7
	if err != nil || s.Area != 7 || s.Cx != 2 || s.Ixy != 0 || s.Zpx != 6.4375 || s.Zpy != 4.75 || s.CLeft != 2 || s.CRight != 2 || !near(s.Cy, 18.5/7, 1e-15) || !near(s.Ixx, 4.0/12+4*top*top+27.0/12+3*stem*stem, 1e-14) {
		t.Fatal(s, err)
	}
	s, err = sectionOfRects([]rect[float64]{{0, 0, 3, 1}, {0, 1, 1, 2}})
	if err != nil || s.Area != 5 || s.Ixy >= 0 || !near(s.Ixx, s.Iyy, 1e-14) || !near(s.Theta, math.Pi/4, 1e-14) || !near(s.Zpx, s.Zpy, 1e-14) {
		t.Fatal(s, err)
	}
	wall := 1e-9
	s, err = sectionOfRects([]rect[float64]{{0, 0, 1, wall}, {0, 1 - wall, 1, wall}, {0, wall, wall, 1 - 2*wall}, {1 - wall, wall, wall, 1 - 2*wall}})
	area, eps := 4*wall*(1-wall), math.Nextafter(1, 2)-1
	if err != nil || !near(s.Area, area, 4*eps*area) || !near(s.Zpx, s.Zpy, 8*eps*s.Zpx) {
		t.Fatal(s, err)
	}
}
