package sections

import (
	"errors"
	"math"
	"testing"
)

// compositeOf builds the parts of a fixture row as tests/composite.rs does: six numbers per part (width, height, dx, dy, angle, weight).
func compositeOf[T Float](p []T) (Section[T], error) {
	c := NewComposite[T]()
	for i := 0; i+6 <= len(p); i += 6 {
		part, err := rectangleOf(p[i : i+2])
		if err != nil {
			return Section[T]{}, err
		}
		if err := c.Add(part, p[i+2], p[i+3], p[i+4], p[i+5]); err != nil {
			return Section[T]{}, err
		}
	}
	return c.Section()
}

func TestReplayComposite(t *testing.T) {
	replayShape(t, "composite", compositeOf[float64], 22, 9)
	replayShape(t, "composite", compositeOf[float32], 22, 11)
}

func rectF64(t *testing.T, w, h float64) Section[float64] {
	t.Helper()
	s, _ := rectangle(t, w, h)
	return s
}

// addAll adds each part (a section and dx, dy, angle, weight) and gives the accumulator.
func addAll(t *testing.T, parts ...func(c *Composite[float64]) error) Composite[float64] {
	t.Helper()
	c := NewComposite[float64]()
	for _, add := range parts {
		rejectBasic(t, add(&c) != nil)
	}
	return c
}

func place(s Section[float64], dx, dy, angle, weight float64) func(*Composite[float64]) error {
	return func(c *Composite[float64]) error { return c.Add(s, dx, dy, angle, weight) }
}

func TestOnePartWithNoMoveAndNoTurnMatchesThePart(t *testing.T) {
	part := rectF64(t, 2, 1)
	s, err := addAll(t, place(part, 0, 0, 0, 1)).Section()
	rejectBasic(t, err != nil, s.HasZpx, s.HasZpy)
	got, want := fields(s), fields(part)
	for i := range 22 {
		scale := max(1, math.Abs(got[i].v), math.Abs(want[i].v))
		rejectBasic(t, !near(got[i].v, want[i].v, 4*0x1p-52*scale))
	}
}

func TestTwoHalvesMatchTheWholeRectangle(t *testing.T) {
	half, whole := rectF64(t, 3, 0.5), rectF64(t, 3, 1)
	s, err := addAll(t, place(half, 0, 0, 0, 1), place(half, 0, 0.5, 0, 1)).Section()
	rejectBasic(t, err != nil)
	within(t, 16, [3]float64{s.Area, whole.Area, 1}, [3]float64{s.Cx, whole.Cx, 1}, [3]float64{s.Cy, whole.Cy, 1},
		[3]float64{s.Ixx, whole.Ixx, 1}, [3]float64{s.Iyy, whole.Iyy, 1})
}

func TestARectangularHoleMatchesTheDifference(t *testing.T) {
	outer, hole := rectF64(t, 1, 2), rectF64(t, 0.5, 1)
	s, err := addAll(t, place(outer, 0, 0, 0, 1), place(hole, 0.25, 0.5, 0, -1)).Section()
	rejectBasic(t, err != nil)
	within(t, 16, [3]float64{s.Area, outer.Area - hole.Area, outer.Area}, [3]float64{s.Ixx, outer.Ixx - hole.Ixx, outer.Ixx})
}

func TestAQuarterTurnExchangesIxxAndIyy(t *testing.T) {
	part := rectF64(t, 3, 1)
	s, err := addAll(t, place(part, 0, 0, math.Pi/2, 1)).Section()
	rejectBasic(t, err != nil)
	within(t, 16, [3]float64{s.Ixx, part.Iyy, 1}, [3]float64{s.Iyy, part.Ixx, 1})
}

func TestARefusedPartChangesNothing(t *testing.T) {
	part := rectF64(t, 1, 1)
	c := addAll(t, place(part, 0, 0, 0, 1))
	before, beforeSection := c, func() Section[float64] { s, _ := c.Section(); return s }()
	for _, bad := range [][4]float64{{math.NaN(), 0, 0, 1}, {0, math.Inf(1), 0, 1}, {0, 0, math.NaN(), 1}, {0, 0, 0, 0}, {0, 0, 0, math.NaN()}} {
		err := c.Add(part, bad[0], bad[1], bad[2], bad[3])
		after, _ := c.Section()
		rejectBasic(t, !errors.Is(err, ErrInvalidInput), c != before, after != beforeSection)
	}
}

func TestAHoleOutsideTheSolidIsOutOfRange(t *testing.T) {
	c := addAll(t, place(rectF64(t, 2, 1), 0, 0, 0, 1), place(rectF64(t, 0.5, 0.5), 10, 0, 0, -1))
	_, err := c.Section()
	rejectBasic(t, !errors.Is(err, ErrOutOfRange))
	_, err = NewComposite[float32]().Section()
	rejectBasic(t, !errors.Is(err, ErrZeroArea))
}
