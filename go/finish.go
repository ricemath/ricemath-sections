package sections

// local uses an origin near the shape to preserve the bounding distances.
type local[T Float] struct {
	ox, oy, area, cx, cy, ixx, iyy, ixy T
	xMin, xMax, yMin, yMax, zpx, zpy    T
	hasZpx, hasZpy                      bool
}

func finish[T Float](l local[T]) (Section[T], error) {
	var first error
	// Retain the first failure while filling fields in the Rust validation order.
	checked := func(name string, v T, signed bool) T {
		if first == nil {
			if signed {
				_, first = finite(name, v)
			} else {
				_, first = positive(name, v)
			}
		}
		return v
	}
	pos := func(name string, v T) T { return checked(name, v, false) }
	s := Section[T]{Area: pos("area", l.area), Ixx: pos("ixx", l.ixx), Iyy: pos("iyy", l.iyy), Ixy: checked("ixy", l.ixy, true)}
	s.Polar = pos("polar", s.Ixx+s.Iyy)
	p := PrincipalOf(Moments[T]{s.Ixx, s.Iyy, s.Ixy})
	s.I1, s.Theta = pos("i1", p.I1), p.Theta
	if p.I2 > 0 {
		s.I2 = p.I2
	}
	s.CLeft, s.CRight = pos("c_left", l.cx-l.xMin), pos("c_right", l.xMax-l.cx)
	s.CBottom, s.CTop = pos("c_bottom", l.cy-l.yMin), pos("c_top", l.yMax-l.cy)
	s.HasZpx, s.HasZpy = l.hasZpx, l.hasZpy
	if l.hasZpx {
		s.Zpx = pos("zpx", l.zpx)
	}
	if l.hasZpy {
		s.Zpy = pos("zpy", l.zpy)
	}
	s.Cx, s.Cy = checked("cx", l.ox+l.cx, true), checked("cy", l.oy+l.cy, true)
	s.Rx, s.Ry = pos("rx", sqrt(s.Ixx/s.Area)), pos("ry", sqrt(s.Iyy/s.Area))
	s.R1, s.R2 = pos("r1", sqrt(s.I1/s.Area)), sqrt(s.I2/s.Area)
	s.ZxBottom, s.ZxTop = pos("zx_bottom", s.Ixx/s.CBottom), pos("zx_top", s.Ixx/s.CTop)
	s.ZyLeft, s.ZyRight = pos("zy_left", s.Iyy/s.CLeft), pos("zy_right", s.Iyy/s.CRight)
	if first != nil {
		return Section[T]{}, first
	}
	return s, nil
}
