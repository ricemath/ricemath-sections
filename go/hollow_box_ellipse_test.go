package sections

import (
	"math"
	"testing"
)

func hollowRectangleOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewHollowRectangle(p[0], p[1], p[2]))
}
func ellipseOf[T Float](p []T) (Section[T], error) { return sectionOf[T](NewEllipse(p[0], p[1])) }
func hollowEllipseOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewHollowEllipse(p[0], p[1], p[2], p[3]))
}

func TestReplayHollowAndEllipseShapes(t *testing.T) {
	replayShape(t, "hollow_rectangle", hollowRectangleOf[float64], 29, 17)
	replayShape(t, "hollow_rectangle", hollowRectangleOf[float32], 29, 19)
	replayShape(t, "ellipse", ellipseOf[float64], 21, 10)
	replayShape(t, "ellipse", ellipseOf[float32], 21, 12)
	replayShape(t, "hollow_ellipse", hollowEllipseOf[float64], 32, 21)
	replayShape(t, "hollow_ellipse", hollowEllipseOf[float32], 32, 23)
}

// within requires |got - want| <= k eps |scale|.
func within(t *testing.T, got, want, scale, k float64) {
	t.Helper()
	if tol := k * 0x1p-52 * math.Abs(scale); !(math.Abs(got-want) <= tol) {
		t.Errorf("got %g, want %g, scale %g, tol %g", got, want, scale, tol)
	}
}

// must gives the section of a shape that has to be valid.
func must[T Float](t *testing.T, f func([]T) (Section[T], error), p ...T) Section[T] {
	t.Helper()
	s, err := f(p)
	if err != nil {
		t.Fatalf("%v: %v", p, err)
	}
	return s
}

func TestHollowRectangleIsTheOuterRectangleMinusTheInnerRectangle(t *testing.T) {
	// Thick wall, thin wall, square tube, and a wide shallow box.
	for _, c := range [][3]float64{{4, 6, 1}, {20, 10, 0.01}, {5, 5, 0.4}, {8, 3, 1.4}} {
		b, h, w := c[0], c[1], c[2]
		hollow := must(t, hollowRectangleOf[float64], b, h, w)
		outer := must(t, rectangleOf[float64], b, h)
		inner := must(t, rectangleOf[float64], b-2*w, h-2*w)
		within(t, hollow.Area, outer.Area-inner.Area, outer.Area, 64)
		within(t, hollow.Ixx, outer.Ixx-inner.Ixx, outer.Ixx, 64)
		within(t, hollow.Iyy, outer.Iyy-inner.Iyy, outer.Iyy, 64)
		within(t, hollow.Zpx, outer.Zpx-inner.Zpx, outer.Zpx, 64)
		within(t, hollow.Zpy, outer.Zpy-inner.Zpy, outer.Zpy, 64)
		rejectBasic(t, !hollow.HasZpx, !hollow.HasZpy)
	}
}

func TestAnEllipseOfEqualAxesMatchesTheCircle(t *testing.T) {
	for _, d := range []float64{1, 0.37, 2.5, 1e-3, 1e3} {
		e := fields(must(t, ellipseOf[float64], d, d))
		c := fields(must(t, circleOf[float64], d))
		for i := range e {
			rejectBasic(t, e[i].ok != c[i].ok)
			within(t, e[i].v, c[i].v, c[i].v, 8)
		}
	}
}

func TestARoundHollowEllipseMatchesTheHollowCircle(t *testing.T) {
	// Keep the wall large enough that d - 2 w still carries the bits of w.
	for _, c := range [][2]float64{{1, 0.1}, {2, 0.75}, {0.3, 0.01}, {10, 0.5}, {4, 1.5}, {100, 1}} {
		d, w := c[0], c[1]
		e := must(t, hollowEllipseOf[float64], d, d, d-2*w, d-2*w)
		o := must(t, hollowCircleOf[float64], d, w)
		within(t, e.Area, o.Area, o.Area, 64)
		within(t, e.Ixx, o.Ixx, o.Ixx, 64)
		within(t, e.Iyy, o.Iyy, o.Iyy, 64)
		within(t, e.Zpx, o.Zpx, o.Zpx, 64)
		within(t, e.Zpy, o.Zpy, o.Zpy, 64)
	}
}

func TestHollowAndEllipseGetters(t *testing.T) {
	r, err := NewHollowRectangle(4.0, 6, 1)
	rejectBasic(t, err != nil, r.Width() != 4, r.Height() != 6, r.Thickness() != 1)
	e, err := NewEllipse(float32(2), 4)
	rejectBasic(t, err != nil, e.Width() != 2, e.Height() != 4)
	h, err := NewHollowEllipse(4.0, 3, 2, 1)
	rejectBasic(t, err != nil, h.Width() != 4, h.Height() != 3, h.InnerWidth() != 2, h.InnerHeight() != 1)
}
