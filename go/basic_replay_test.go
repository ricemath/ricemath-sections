package sections

// Rectangle, Circle and HollowCircle against every fixture row (the port of tests/basic.rs),
// and the checks that the replay helpers fail when they must.

import (
	"fmt"
	"strings"
	"testing"
)

func sectionOf[T Float, S Shape[T]](s S, err error) (Section[T], error) {
	if err != nil {
		return Section[T]{}, err
	}
	return s.Section()
}

func rectangleOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewRectangle(p[0], p[1]))
}

func circleOf[T Float](p []T) (Section[T], error) { return sectionOf[T](NewCircle(p[0])) }

func hollowCircleOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewHollowCircle(p[0], p[1]))
}

func replayShape[T Float](t *testing.T, item string, f func([]T) (Section[T], error), rows, errorRows int) {
	t.Run(fileOf[T](item), func(t *testing.T) {
		rep := replaySections(t, item, f)
		if rep.rows != rows || rep.errorRows != errorRows {
			t.Errorf("rows %d, error rows %d, want %d, %d", rep.rows, rep.errorRows, rows, errorRows)
		}
		t.Logf("%s: largest ratio %g", item, rep.maxRatio)
	})
}

func TestReplayBasicShapes(t *testing.T) {
	replayShape(t, "rectangle", rectangleOf[float64], 22, 10)
	replayShape(t, "rectangle", rectangleOf[float32], 22, 12)
	replayShape(t, "circle", circleOf[float64], 18, 6)
	replayShape(t, "circle", circleOf[float32], 18, 8)
	replayShape(t, "hollow_circle", hollowCircleOf[float64], 25, 12)
	replayShape(t, "hollow_circle", hollowCircleOf[float32], 25, 14)
}

// recorder keeps the failures of a helper in place of failing the test.
type recorder struct {
	testing.TB
	text strings.Builder
}

func (r *recorder) Errorf(format string, args ...any) { fmt.Fprintf(&r.text, format+"\n", args...) }

func (r *recorder) wants(t *testing.T, part string) {
	t.Helper()
	if !strings.Contains(r.text.String(), part) {
		t.Errorf("the failures do not contain %q:\n%s", part, r.text.String())
	}
}

func TestReplayRejectsAValueForAnErrorRow(t *testing.T) {
	rec := &recorder{TB: t}
	rep := replaySections(rec, "circle", func(p []float64) (Section[float64], error) {
		s, _ := circleOf(p)
		return s, nil
	})
	if rep.errorRows == 0 {
		t.Error("circle has no error row")
	}
	for _, r := range rowsOf(t, fileOf[float64]("sections"), fieldNames, "circle") {
		if r.err != "" {
			rec.wants(t, fmt.Sprintf("%s %v: expected %s, got the value", r.name, r.params, r.err))
		}
	}
}

// A constant added to cx does not scale with the inputs.
func TestReplayScaleCheckFailsForAResultThatDoesNotScale(t *testing.T) {
	rec := &recorder{TB: t}
	replaySections(rec, "circle", func(p []float64) (Section[float64], error) {
		s, err := circleOf(p)
		s.Cx += 0x1p-10
		return s, err
	})
	r := rowsOf(t, fileOf[float64]("sections"), fieldNames, "circle")[0]
	rec.wants(t, fmt.Sprintf("%s %v: P: scale check of cx", r.name, r.params))
}

// No torsion or plastic shape is ported yet: a shape that always fails shows that these
// helpers read their files and report.
func TestReplayTorsionAndPlasticReport(t *testing.T) {
	rec := &recorder{TB: t}
	replayTorsion(rec, "torsion_circle", func([]float32) (float32, error) { return 0, ErrZeroArea })
	replayPlastic(rec, "polygon_plastic", func([]float64) (Plastic[float64], error) {
		return Plastic[float64]{}, ErrZeroArea
	})
	rec.wants(t, "torsion_f32.tsv torsion_circle")
	rec.wants(t, "plastic.tsv polygon_plastic")
}

func rectangle(t *testing.T, b, h float64) Section[float64] {
	t.Helper()
	s, err := rectangleOf([]float64{b, h})
	rejectBasic(t, err != nil)
	return s
}

func moments(s Section[float64]) Moments[float64] { return Moments[float64]{s.Ixx, s.Iyy, s.Ixy} }

func TestTwoHalvesOfARectangleGiveTheWhole(t *testing.T) {
	const tol = 8 * 0x1p-52
	for _, c := range [][2]float64{{3, 1}, {0.3, 7}, {12.5, 0.75}} {
		b, h := c[0], c[1]
		whole, half := rectangle(t, b, h), rectangle(t, b, h/2)
		// The centroids of the halves are h/4 below and above the centroid of the whole.
		low := Shift(moments(half), half.Area, 0, -h/4)
		high := Shift(moments(half), half.Area, 0, h/4)
		rejectBasic(t, !near(2*half.Area, whole.Area, tol*whole.Area),
			!near(low.Ixx+high.Ixx, whole.Ixx, tol*whole.Ixx),
			!near(low.Iyy+high.Iyy, whole.Iyy, tol*whole.Iyy), low.Ixy+high.Ixy != 0)
	}
}

func TestATurnOfTheAxesKeepsThePrincipalMomentsOfARectangle(t *testing.T) {
	const tol = 8 * 0x1p-52
	s := rectangle(t, 3, 1)
	for k := range 8 {
		r := Rotate(moments(s), 0.4*float64(k))
		p := PrincipalOf(r)
		rejectBasic(t, !near(p.I1, s.I1, tol*s.I1), !near(p.I2, s.I2, tol*s.I1),
			!near(r.Ixx+r.Iyy, s.Polar, tol*s.Polar))
	}
}
