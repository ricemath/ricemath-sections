package sections

import (
	"math"
	"testing"
)

func circularSegmentOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewCircularSegment(p[0], p[1]))
}

func TestReplayCircularSegment(t *testing.T) {
	replayShape(t, "circular_segment", circularSegmentOf[float64], 23, 8)
	replayShape(t, "circular_segment", circularSegmentOf[float32], 23, 10)
}

func TestComplementaryHalfAnglesMakeTheCircle(t *testing.T) {
	circleArea, circleIyy := math.Pi, math.Pi/4
	for _, a := range []float64{0.4, 1, 1.5} {
		small, large := must(t, circularSegmentOf[float64], 1, a), must(t, circularSegmentOf[float64], 1, math.Pi-a)
		within(t, 64, [3]float64{small.Area + large.Area, circleArea, circleArea}, [3]float64{small.Iyy + large.Iyy, circleIyy, circleIyy})
	}
}

func TestTheSegmentAreaRisesWithTheHalfAngle(t *testing.T) {
	previous := 0.0
	for _, a := range []float64{0.4, 1, 1.5, math.Pi - 1.5, math.Pi - 1, math.Pi - 0.4} {
		area := must(t, circularSegmentOf[float64], 1, a).Area
		rejectBasic(t, !(area > previous))
		previous = area
	}
	s, err := NewCircularSegment(1.5, 1.25)
	rejectBasic(t, err != nil, s.Radius() != 1.5, s.HalfAngle() != 1.25)
}
