package sections

// local uses an origin near the shape to preserve the bounding distances.
type local[T Float] struct {
	ox, oy, area, cx, cy, ixx, iyy, ixy T
	xMin, xMax, yMin, yMax, zpx, zpy    T
	hasZpx, hasZpy                      bool
}

type resultField[T Float] struct {
	name string
	v    T
}

func finish[T Float](l local[T]) (Section[T], error) {
	s := Section[T]{Area: l.area, Ixx: l.ixx, Iyy: l.iyy, Ixy: l.ixy}
	// Validate in the Rust order, including the signed product before the polar moment.
	for _, f := range []resultField[T]{{"area", l.area}, {"ixx", l.ixx}, {"iyy", l.iyy}} {
		if _, err := positive(f.name, f.v); err != nil {
			return Section[T]{}, err
		}
	}
	if _, err := finite("ixy", l.ixy); err != nil {
		return Section[T]{}, err
	}
	s.Polar = s.Ixx + s.Iyy
	if _, err := positive("polar", s.Polar); err != nil {
		return Section[T]{}, err
	}
	p := PrincipalOf(Moments[T]{s.Ixx, s.Iyy, s.Ixy})
	s.I1, s.Theta = p.I1, p.Theta
	if p.I2 > 0 {
		s.I2 = p.I2
	}
	if _, err := positive("i1", s.I1); err != nil {
		return Section[T]{}, err
	}
	s.CLeft, s.CRight, s.CBottom, s.CTop = l.cx-l.xMin, l.xMax-l.cx, l.cy-l.yMin, l.yMax-l.cy
	for _, f := range []resultField[T]{{"c_left", s.CLeft}, {"c_right", s.CRight}, {"c_bottom", s.CBottom}, {"c_top", s.CTop}} {
		if _, err := positive(f.name, f.v); err != nil {
			return Section[T]{}, err
		}
	}
	for _, f := range []struct {
		name    string
		v       T
		present bool
	}{{"zpx", l.zpx, l.hasZpx}, {"zpy", l.zpy, l.hasZpy}} {
		if f.present {
			if _, err := positive(f.name, f.v); err != nil {
				return Section[T]{}, err
			}
		}
	}
	var err error
	if s.Cx, err = finite("cx", l.ox+l.cx); err != nil {
		return Section[T]{}, err
	}
	if s.Cy, err = finite("cy", l.oy+l.cy); err != nil {
		return Section[T]{}, err
	}
	s.Rx, s.Ry, s.R1, s.R2 = sqrt(s.Ixx/s.Area), sqrt(s.Iyy/s.Area), sqrt(s.I1/s.Area), sqrt(s.I2/s.Area)
	s.ZxBottom, s.ZxTop, s.ZyLeft, s.ZyRight = s.Ixx/s.CBottom, s.Ixx/s.CTop, s.Iyy/s.CLeft, s.Iyy/s.CRight
	for _, f := range []resultField[T]{{"rx", s.Rx}, {"ry", s.Ry}, {"r1", s.R1}, {"zx_bottom", s.ZxBottom}, {"zx_top", s.ZxTop}, {"zy_left", s.ZyLeft}, {"zy_right", s.ZyRight}} {
		if _, err := positive(f.name, f.v); err != nil {
			return Section[T]{}, err
		}
	}
	s.Zpx, s.Zpy, s.HasZpx, s.HasZpy = l.zpx, l.zpy, l.hasZpx, l.hasZpy
	return s, nil
}
