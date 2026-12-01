package sections

import (
	"errors"
	"math"
	"testing"
)

func triangleOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewTriangle(p[0], p[1], p[2]))
}

func trapezoidOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewTrapezoid(p[0], p[1], p[2]))
}

func regularPolygonOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewRegularPolygon(sidesOf(float64(p[0])), p[1]))
}

// sidesOf converts as the Rust cast "as u32" does: it saturates, and NaN gives 0.
func sidesOf(v float64) uint32 {
	if !(v > 0) {
		return 0
	}
	return uint32(min(v, math.MaxUint32))
}

func TestReplayStraightShapes(t *testing.T) {
	replayShape(t, "triangle", triangleOf[float64], 27, 12)
	replayShape(t, "triangle", triangleOf[float32], 27, 14)
	replayShape(t, "trapezoid", trapezoidOf[float64], 26, 14)
	replayShape(t, "trapezoid", trapezoidOf[float32], 26, 16)
	replayShape(t, "regular_polygon", regularPolygonOf[float64], 21, 8)
	replayShape(t, "regular_polygon", regularPolygonOf[float32], 21, 10)
}

// within16 requires |y - o| to be at most 16 eps of scale (the route P tolerance).
func within16[T Float](t *testing.T, y, o, scale T) {
	t.Helper()
	eps := T(0x1p-52)
	if math.IsInf(float64(fromF64[T](math.MaxFloat64)), 1) {
		eps = T(0x1p-23)
	}
	if !(T(math.Abs(float64(y-o))) <= 16*eps*scale) {
		t.Errorf("got %v, want %v, scale %v", y, o, scale)
	}
}

func triangleMatchesItsMirror[T Float](t *testing.T, b, h, a T) {
	t.Helper()
	left, err := NewTriangle(b, h, a)
	rejectBasic(t, err != nil, left.Base() != b, left.Height() != h, left.ApexOffset() != a)
	s := must(t, triangleOf[T], b, h, a)
	m := must(t, triangleOf[T], b, h, b-a)
	within16(t, s.Area, m.Area, s.Polar)
	within16(t, s.Ixx, m.Ixx, s.Polar)
	within16(t, s.Iyy, m.Iyy, s.Polar)
	within16(t, s.Ixy, -m.Ixy, s.Polar)
	rejectBasic(t, !s.HasZpx, s.HasZpy)
}

func TestATriangleAndItsMirrorImageShareAreaAndMoments(t *testing.T) {
	// Apex inside the base, on each end, left of the base, and right of the base.
	for _, c := range [][3]float64{
		{2, 1, 0.3},
		{3, 2, 0},
		{3, 2, 3},
		{1, 4, -2},
		{1, 4, 5},
		{1e-6, 2e-6, -3e-6},
		{1e6, 2e6, 4e6},
	} {
		triangleMatchesItsMirror(t, c[0], c[1], c[2])
	}
	for _, c := range [][3]float32{{2, 1, 0.3}, {1, 4, -2}, {1, 4, 5}, {1e-3, 2e-3, 4e-3}} {
		triangleMatchesItsMirror(t, c[0], c[1], c[2])
	}
}

func equalTrapezoidMatchesRectangle[T Float](t *testing.T, b, h T) {
	t.Helper()
	trap, err := NewTrapezoid(b, b, h)
	rejectBasic(t, err != nil, trap.BottomWidth() != b, trap.TopWidth() != b, trap.Height() != h)
	s := must(t, trapezoidOf[T], b, b, h)
	r := must(t, rectangleOf[T], b, h)
	within16(t, s.Area, r.Area, r.Area)
	within16(t, s.Ixx, r.Ixx, r.Ixx)
	within16(t, s.Iyy, r.Iyy, r.Iyy)
	within16(t, s.Zpx, r.Zpx, r.Zpx)
	within16(t, s.Zpy, r.Zpy, r.Zpy)
	rejectBasic(t, !s.HasZpx, !s.HasZpy)
}

func TestAnEqualTrapezoidMatchesTheRectangle(t *testing.T) {
	for _, c := range [][2]float64{{2, 1}, {4, 0.5}, {0.3, 7}, {1e-4, 1e-4}, {8, 8}} {
		equalTrapezoidMatchesRectangle(t, c[0], c[1])
	}
	for _, c := range [][2]float32{{2, 1}, {0.3, 7}, {1e-3, 4e-3}} {
		equalTrapezoidMatchesRectangle(t, c[0], c[1])
	}
}

func squarePolygonMatchesTheSquare[T Float](t *testing.T, r T) {
	t.Helper()
	poly, err := NewRegularPolygon(4, r)
	rejectBasic(t, err != nil, poly.Sides() != 4, poly.Circumradius() != r)
	p := must(t, regularPolygonOf[T], 4, r)
	side := r * sqrt(T(2))
	q := must(t, rectangleOf[T], side, side)
	within16(t, p.Area, q.Area, q.Area)
	within16(t, p.Ixx, q.Ixx, q.Ixx)
	within16(t, p.Iyy, q.Iyy, q.Iyy)
}

func TestAFourSidedPolygonMatchesTheSquareAndMomentsAreEqual(t *testing.T) {
	for _, r := range []float64{1, 2.5, 0.01, 100} {
		squarePolygonMatchesTheSquare(t, r)
	}
	for _, r := range []float32{1, 0.5, 20} {
		squarePolygonMatchesTheSquare(t, r)
	}
	for _, n := range []float64{3, 5, 6, 12} {
		for _, r := range []float64{1, 0.2} {
			s := must(t, regularPolygonOf[float64], n, r)
			rejectBasic(t, s.Ixx != s.Iyy, s.HasZpx, s.HasZpy)
		}
		s := must(t, regularPolygonOf[float32], float32(n), 1)
		rejectBasic(t, s.Ixx != s.Iyy)
	}
}

func TestARegularPolygonOfTwoSidesIsRejectedBySides(t *testing.T) {
	// The sides are checked before the radius.
	for _, r := range []float64{1, -1} {
		_, err := NewRegularPolygon(2, r)
		var invalid *InvalidInputError
		if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Name != "sides" {
			t.Errorf("radius %g: got %v", r, err)
		}
	}
}
