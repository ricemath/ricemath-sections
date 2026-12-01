package sections

import (
	"errors"
	"math"
	"testing"
)

func rejectBasic(t *testing.T, failures ...bool) {
	t.Helper()
	for i, failed := range failures {
		if failed {
			t.Fatalf("condition %d failed", i)
		}
	}
}

func inputChecks[T Float](t *testing.T, minimum float64) {
	t.Helper()
	for _, v := range []T{0, -1, T(math.NaN()), T(math.Inf(1))} {
		rejectBasic(t, !errors.Is(checkLength("width", v), ErrInvalidInput))
	}
	rejectBasic(t, checkLength("width", T(1)) != nil, checkFinite("dx", T(-3)) != nil, checkLess("inner_width", T(1), T(2)) != nil, checkWall("thickness", T(0.25), T(1)) != nil)
	rejectBasic(t, !errors.Is(checkFinite("dx", T(math.NaN())), ErrInvalidInput), !errors.Is(checkLess("inner_width", T(2), T(2)), ErrInvalidInput), !errors.Is(checkWall("thickness", T(0.5), T(1)), ErrInvalidInput), !errors.Is(checkWall("thickness", fromF64[T](math.MaxFloat64), fromF64[T](math.MaxFloat64)), ErrInvalidInput))
	for _, v := range []T{0, -1, fromF64[T](minimum / 2), T(math.Inf(1))} {
		_, err := positive("ixx", v)
		rejectBasic(t, !errors.Is(err, ErrOutOfRange))
	}
	for _, want := range []T{2, fromF64[T](minimum)} {
		v, err := positive("ixx", want)
		rejectBasic(t, v != want, err != nil)
	}
	v, err := finite("cx", T(-1))
	rejectBasic(t, v != -1, err != nil)
	_, err = finite("cx", T(math.NaN()))
	rejectBasic(t, !errors.Is(err, ErrOutOfRange))
}

func TestInput(t *testing.T) {
	inputChecks[float32](t, math.Ldexp(1, -126))
	inputChecks[float64](t, math.Ldexp(1, -1022))
}

func TestFinish(t *testing.T) {
	l := local[float64]{ox: 1e6, area: 1, cx: 0.5, cy: 0.5, ixx: 1.0 / 12, iyy: 1.0 / 12, xMax: 1, yMax: 1, zpx: 0.25, hasZpx: true}
	s, err := finish(l)
	rejectBasic(t, err != nil, s.Cx != 1e6+0.5, s.CLeft != 0.5, s.Polar != 1.0/6, s.I1 != s.I2, s.Theta != 0, s.ZxTop != 1.0/6, !s.HasZpx, s.Zpx != 0.25, s.HasZpy)
	for _, name := range []string{"ixx", "area", "zpx"} {
		bad := l
		fields := map[string]*float64{"ixx": &bad.ixx, "area": &bad.area, "zpx": &bad.zpx}
		*fields[name] = map[string]float64{"ixx": math.Inf(1), "area": math.Ldexp(1, -1024), "zpx": math.NaN()}[name]
		_, err = finish(bad)
		e := new(OutOfRangeError)
		rejectBasic(t, !errors.As(err, &e), e.Name != name)
	}
}

func rectangleExact[T Float](t *testing.T) {
	t.Helper()
	r, err := NewRectangle(T(4), T(6))
	rejectBasic(t, err != nil, r.Width() != 4, r.Height() != 6)
	s, err := r.Section()
	rejectBasic(t, err != nil, s.Area != 24, s.Cx != 2, s.Cy != 3, s.Ixx != 72, s.Iyy != 32, s.Ixy != 0, s.Zpx != 36, s.Zpy != 24)
}

func TestRectangle(t *testing.T) {
	rectangleExact[float64](t)
	rectangleExact[float32](t)
	_, err := NewRectangle(0.0, 6.0)
	e := new(InvalidInputError)
	rejectBasic(t, !errors.Is(err, ErrInvalidInput), !errors.As(err, &e), e.Name != "width")
	r, err := NewRectangle(float32(1e30), float32(1e30))
	rejectBasic(t, err != nil)
	_, err = r.Section()
	rejectBasic(t, !errors.Is(err, ErrOutOfRange))
}

func TestCircle(t *testing.T) {
	for _, d := range []float64{1, 0.37, 250} {
		c, err := NewCircle(d)
		rejectBasic(t, err != nil, c.Diameter() != d)
		s, err := c.Section()
		rejectBasic(t, err != nil, s.Ixx != s.Iyy, s.I1 != s.I2, s.Theta != 0)
	}
	_, err := NewCircle(float32(math.NaN()))
	rejectBasic(t, !errors.Is(err, ErrInvalidInput))
}

func TestHollowCircle(t *testing.T) {
	_, err := NewHollowCircle(10.0, 5.0)
	e := new(InvalidInputError)
	rejectBasic(t, !errors.Is(err, ErrInvalidInput), !errors.As(err, &e), e.Name != "thickness", e.Reason != "must be less than half of the dimension it sits in")
	for _, p := range [][2]float64{{1, 0.1}, {2, 0.75}, {0.3, 0.01}, {100, 5}} {
		h, err := NewHollowCircle(p[0], p[1])
		rejectBasic(t, err != nil, h.Diameter() != p[0], h.Thickness() != p[1])
		o, oe := NewCircle(p[0])
		i, ie := NewCircle(p[0] - 2*p[1])
		rejectBasic(t, oe != nil, ie != nil)
		hs, he := h.Section()
		os, oe := o.Section()
		is, ie := i.Section()
		rejectBasic(t, he != nil, oe != nil, ie != nil)
		tol := 64 * (math.Nextafter(1, 2) - 1)
		rejectBasic(t, !near(hs.Area, os.Area-is.Area, tol*os.Area), !near(hs.Ixx, os.Ixx-is.Ixx, tol*os.Ixx), !near(hs.Zpx, os.Zpx-is.Zpx, tol*os.Zpx), hs.Cx != os.Cx, hs.Cy != os.Cy)
		rejectBasic(t, p[0] == 100 && !near(hs.Area, math.Pi*5*95, 1e-10), p[0] == 100 && hs.CTop != 50, !near(hs.ZxTop, hs.Ixx/(p[0]/2), 1e-9))
	}
}

func TestRects(t *testing.T) {
	s, err := sectionOfRects([]rect[float64]{{0, 0, 2, 6}})
	rejectBasic(t, err != nil, s.Area != 12, s.Cx != 1, s.Cy != 3, s.Ixx != 36, s.Iyy != 4, s.Ixy != 0, s.Zpx != 18, s.Zpy != 6)
	s, err = sectionOfRects([]rect[float64]{{0, 3, 4, 1}, {1.5, 0, 1, 3}})
	top, stem := 3.5-18.5/7, 1.5-18.5/7
	rejectBasic(t, err != nil, s.Area != 7, s.Cx != 2, s.Ixy != 0, s.Zpx != 6.4375, s.Zpy != 4.75, s.CLeft != 2, s.CRight != 2, !near(s.Cy, 18.5/7, 1e-15), !near(s.Ixx, 4.0/12+4*top*top+27.0/12+3*stem*stem, 1e-14))
	s, err = sectionOfRects([]rect[float64]{{0, 0, 3, 1}, {0, 1, 1, 2}})
	rejectBasic(t, err != nil, s.Area != 5, s.Ixy >= 0, !near(s.Ixx, s.Iyy, 1e-14), !near(s.Theta, math.Pi/4, 1e-14), !near(s.Zpx, s.Zpy, 1e-14))
	wall := 1e-9
	s, err = sectionOfRects([]rect[float64]{{0, 0, 1, wall}, {0, 1 - wall, 1, wall}, {0, wall, wall, 1 - 2*wall}, {1 - wall, wall, wall, 1 - 2*wall}})
	area, eps := 4*wall*(1-wall), math.Nextafter(1, 2)-1
	rejectBasic(t, err != nil, !near(s.Area, area, 4*eps*area), !near(s.Zpx, s.Zpy, 8*eps*s.Zpx))
}
