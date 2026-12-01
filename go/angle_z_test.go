package sections

import "testing"

func angleOf[T Float](p []T) (Section[T], error) { return sectionOf[T](NewAngle(p[0], p[1], p[2])) }

func angleEqualOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewAngleEqual(p[0], p[1]))
}

func zShapeOf[T Float](p []T) (Section[T], error) {
	return sectionOf[T](NewZShape(p[0], p[1], p[2], p[3]))
}

func TestReplayAngleAndZShape(t *testing.T) {
	replayShape(t, "angle", angleOf[float64], 27, 16)
	replayShape(t, "angle", angleOf[float32], 27, 18)
	replayShape(t, "angle_equal", angleEqualOf[float64], 21, 12)
	replayShape(t, "angle_equal", angleEqualOf[float32], 21, 14)
	replayShape(t, "z_shape", zShapeOf[float64], 30, 20)
	replayShape(t, "z_shape", zShapeOf[float32], 30, 22)
}

func TestAngleProperties(t *testing.T) {
	angleProperties[float64](t)
	angleProperties[float32](t)
}

func TestZProperties(t *testing.T) {
	zProperties[float64](t)
	zProperties[float32](t)
}

func angleProperties[T Float](t *testing.T) {
	for _, c := range [][3]float64{{3, 5, 0.4}, {0.3, 0.7, 0.001}, {8, 2, 1.9}} {
		a, b, w := T(c[0]), T(c[1]), T(c[2])
		equal, err := NewAngleEqual(b, w)
		same, err2 := NewAngle(b, b, w)
		rejectBasic(t, err != nil, err2 != nil, equal != same, equal.LegX() != b, equal.LegY() != b, equal.Thickness() != w)
		// The first leg gives the axis check: an almost solid square has an ill-conditioned axis angle.
		s := must(t, angleEqualOf[T], a, w)
		within(t, 16, [3]T{s.Ixx, s.Iyy, s.Ixx}, [3]T{s.Theta, piOf[T]() / 4, 1})
		xy, yx := must(t, angleOf[T], a, b, w), must(t, angleOf[T], b, a, w)
		within(t, 16, [3]T{xy.Ixx, yx.Iyy, xy.Polar}, [3]T{xy.Iyy, yx.Ixx, xy.Polar})
		rejectBasic(t, !(s.Ixy < 0))
	}
}

func zProperties[T Float](t *testing.T) {
	for _, c := range [][4]float64{{8, 3, 0.5, 0.25}, {0.7, 0.2, 0.001, 0.002}, {2, 4, 0.99, 3.9}} {
		d, bf, tf, tw := T(c[0]), T(c[1]), T(c[2]), T(c[3])
		z, err := NewZShape(d, bf, tf, tw)
		rejectBasic(t, err != nil, z.Depth() != d, z.FlangeWidth() != bf, z.FlangeThickness() != tf, z.WebThickness() != tw)
		s := must(t, zShapeOf[T], d, bf, tf, tw)
		within(t, 8, [3]T{s.Cy, d * 0.5, d}, [3]T{s.Cx, bf - tw*0.5, bf})
		rejectBasic(t, !(s.Ixy > 0))
		var sum Moments[T]
		for _, r := range [][4]T{{0, 0, bf, tf}, {bf - tw, tf, tw, d - 2*tf}, {bf - tw, d - tf, bf, tf}} {
			rs := must(t, rectangleOf[T], r[2], r[3])
			m := Shift(Moments[T]{rs.Ixx, rs.Iyy, rs.Ixy}, rs.Area, r[0]+rs.Cx-s.Cx, r[1]+rs.Cy-s.Cy)
			sum = Moments[T]{sum.Ixx + m.Ixx, sum.Iyy + m.Iyy, sum.Ixy + m.Ixy}
		}
		within(t, 16, [3]T{s.Ixx, sum.Ixx, s.Polar}, [3]T{s.Iyy, sum.Iyy, s.Polar}, [3]T{s.Ixy, sum.Ixy, s.Polar})
	}
}
