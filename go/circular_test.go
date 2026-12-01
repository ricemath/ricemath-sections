package sections

import (
	"math"
	"testing"
)

func circularSectorOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewCircularSector(p[0], p[1]))
}
func semicircleOf[T Float](p []T) (Section[T], error) { return sectionOf[T](NewSemicircle(p[0])) }

func TestReplayCircularSectorAndSemicircle(t *testing.T) {
	replayShape(t, "circular_sector", circularSectorOf[float64], 24, 10)
	replayShape(t, "circular_sector", circularSectorOf[float32], 24, 12)
	replayShape(t, "semicircle", semicircleOf[float64], 16, 6)
	replayShape(t, "semicircle", semicircleOf[float32], 16, 8)
}

func TestASectorOfHalfAnglePiOver2IsASemicircle(t *testing.T) {
	for _, r := range []float64{0.5, 1, 2, 13} {
		sector, err1 := NewCircularSector(r, math.Pi/2)
		semi, err2 := NewSemicircle(2 * r)
		rejectBasic(t, err1 != nil, err2 != nil, sector.Radius() != r, sector.HalfAngle() != math.Pi/2, semi.Diameter() != 2*r)
		a, b := must(t, circularSectorOf[float64], r, math.Pi/2), must(t, semicircleOf[float64], 2*r)
		within(t, 64, [3]float64{a.Area, b.Area, b.Area}, [3]float64{a.Ixx, b.Ixx, b.Ixx}, [3]float64{a.Iyy, b.Iyy, b.Iyy},
			[3]float64{a.Cy, b.Cy, b.Cy}, [3]float64{a.Zpy, b.Zpy, b.Zpy})
		rejectBasic(t, a.HasZpx, b.HasZpx, !a.HasZpy, !b.HasZpy)
	}
}

func TestTwoSemicirclesMakeACircle(t *testing.T) {
	for _, d := range []float64{0.5, 1, 2, 13} {
		s, c := must(t, semicircleOf[float64], d), must(t, circleOf[float64], d)
		within(t, 16, [3]float64{s.Area, c.Area / 2, c.Area}, [3]float64{s.Iyy, c.Iyy / 2, c.Iyy},
			[3]float64{2 * (s.Ixx + s.Area*s.Cy*s.Cy), c.Ixx, c.Ixx})
	}
}
