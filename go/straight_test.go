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

// regularPolygonOf converts N as the Rust cast "as u32" does: it saturates; NaN gives 0.
func regularPolygonOf[T Float](p []T) (Section[T], error) {
	var n uint32
	if p[0] > 0 {
		n = uint32(min(float64(p[0]), math.MaxUint32))
	}
	return sectionOf[T](NewRegularPolygon(n, p[1]))
}

func TestReplayStraightShapes(t *testing.T) {
	replayShape(t, "triangle", triangleOf[float64], 27, 12)
	replayShape(t, "triangle", triangleOf[float32], 27, 14)
	replayShape(t, "trapezoid", trapezoidOf[float64], 26, 14)
	replayShape(t, "trapezoid", trapezoidOf[float32], 26, 16)
	replayShape(t, "regular_polygon", regularPolygonOf[float64], 21, 8)
	replayShape(t, "regular_polygon", regularPolygonOf[float32], 21, 10)
}

// within16 requires |y - o| <= 16 eps scale (route P tolerance) for each {y, o, scale}.
func within16[T Float](t *testing.T, checks ...[3]T) {
	t.Helper()
	eps := T(0x1p-52)
	if math.IsInf(float64(fromF64[T](math.MaxFloat64)), 1) {
		eps = T(0x1p-23)
	}
	for _, c := range checks {
		if !(T(math.Abs(float64(c[0]-c[1]))) <= 16*eps*c[2]) {
			t.Errorf("got %v, want %v, scale %v", c[0], c[1], c[2])
		}
	}
}

func triangleMatchesItsMirror[T Float](t *testing.T, b, h, a T) {
	t.Helper()
	left, err := NewTriangle(b, h, a)
	rejectBasic(t, err != nil, left.Base() != b, left.Height() != h, left.ApexOffset() != a)
	s, m := must(t, triangleOf[T], b, h, a), must(t, triangleOf[T], b, h, b-a)
	within16(t, [3]T{s.Area, m.Area, s.Polar}, [3]T{s.Ixx, m.Ixx, s.Polar}, [3]T{s.Iyy, m.Iyy, s.Polar}, [3]T{s.Ixy, -m.Ixy, s.Polar})
	rejectBasic(t, !s.HasZpx, s.HasZpy)
}

func TestATriangleAndItsMirrorImageShareAreaAndMoments(t *testing.T) {
	// Apex inside the base, on each end, left of the base, and right of the base.
	for _, c := range [][3]float64{{2, 1, 0.3}, {3, 2, 0}, {3, 2, 3}, {1, 4, -2}, {1, 4, 5}, {1e-6, 2e-6, -3e-6}, {1e6, 2e6, 4e6}} {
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
	s, r := must(t, trapezoidOf[T], b, b, h), must(t, rectangleOf[T], b, h)
	within16(t, [3]T{s.Area, r.Area, r.Area}, [3]T{s.Ixx, r.Ixx, r.Ixx}, [3]T{s.Iyy, r.Iyy, r.Iyy},
		[3]T{s.Zpx, r.Zpx, r.Zpx}, [3]T{s.Zpy, r.Zpy, r.Zpy})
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
	side := r * sqrt(T(2))
	p, q := must(t, regularPolygonOf[T], 4, r), must(t, rectangleOf[T], side, side)
	within16(t, [3]T{p.Area, q.Area, q.Area}, [3]T{p.Ixx, q.Ixx, q.Ixx}, [3]T{p.Iyy, q.Iyy, q.Iyy})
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
