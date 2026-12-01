package sections

import "testing"

func iShapeOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewIShape(p[0], p[1], p[2], p[3], p[4], p[5]))
}

func iShapeSymmetricOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewIShapeSymmetric(p[0], p[1], p[2], p[3]))
}

func TestReplayIShape(t *testing.T) {
	replayShape(t, "i_shape", iShapeOf[float64], 41, 29)
	replayShape(t, "i_shape", iShapeOf[float32], 41, 31)
	replayShape(t, "i_shape_symmetric", iShapeSymmetricOf[float64], 29, 20)
	replayShape(t, "i_shape_symmetric", iShapeSymmetricOf[float32], 29, 22)
}

func TestSymmetricMatchesGeneralAndRectangleSubtraction(t *testing.T) {
	symmetricProperties[float64](t)
	symmetricProperties[float32](t)
}

func symmetricProperties[T Float](t *testing.T) {
	for _, c := range [][4]float64{{10, 6, 1, 0.5}, {0.3, 0.2, 0.01, 0.005}, {8, 4, 3.5, 3}} {
		d, bf, tf, tw := T(c[0]), T(c[1]), T(c[2]), T(c[3])
		sym, err := NewIShapeSymmetric(d, bf, tf, tw)
		general, err2 := NewIShape(d, bf, tf, bf, tf, tw)
		rejectBasic(t, err != nil, err2 != nil, sym != general)
		s, err := sym.Section()
		g, err2 := general.Section()
		rejectBasic(t, err != nil, err2 != nil, s != g)
		outer := must(t, rectangleOf[T], bf, d)
		cut := must(t, rectangleOf[T], (bf-tw)/2, d-2*tf)
		within(t, 64, [3]T{s.Area, outer.Area - 2*cut.Area, outer.Area}, [3]T{s.Ixx, outer.Ixx - 2*cut.Ixx, outer.Ixx})
	}
}

func TestUnequalFlangesShiftTheCentroidAndElasticModuli(t *testing.T) {
	unequalProperties[float64](t)
	unequalProperties[float32](t)
}

func unequalProperties[T Float](t *testing.T) {
	for _, c := range [][4]float64{{6, 1, 4, 0.5}, {4, 0.5, 6, 1}} {
		shape, err := NewIShape[T](10, T(c[0]), T(c[1]), T(c[2]), T(c[3]), 0.5)
		rejectBasic(t, err != nil)
		s, err := shape.Section()
		rejectBasic(t, err != nil, s.Cy == shape.Depth()/2, s.ZxTop == s.ZxBottom, shape.Depth() != 10,
			shape.TopWidth() != T(c[0]), shape.TopThickness() != T(c[1]), shape.BottomWidth() != T(c[2]),
			shape.BottomThickness() != T(c[3]), shape.WebThickness() != 0.5)
		within(t, 64, [3]T{s.Cx, 3, 3})
	}
}
