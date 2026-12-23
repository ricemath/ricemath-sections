package sections

// Root fillets of channel, tee and angle, and tapered flanges of I shape and channel. Native port of src/fillets.rs and src/tapered.rs.
// Plastic moduli are not given for a positive radius or slope (HasZpx and HasZpy are false); zero returns the sharp section bit for bit.

// Filleted is a channel, tee or angle with circular roots. It stores the section found at construction.
type Filleted[T Float] struct{ section Section[T] }

// Section gives the stored section.
func (f Filleted[T]) Section() (Section[T], error) { return f.section, nil }

// Tapered is a symmetric I shape or channel with tapered flanges. It stores the section found at construction.
type Tapered[T Float] struct{ section Section[T] }

// Section gives the stored section.
func (t Tapered[T]) Section() (Section[T], error) { return t.section, nil }

func checkNonnegative[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	return checkInput(name, "must be nonnegative", v >= 0)
}

func checkRadius[T Float](r, xClear, yClear T) error {
	if err := checkNonnegative("root_radius", r); err != nil {
		return err
	}
	if err := checkLess("root_radius", r, xClear); err != nil {
		return err
	}
	return checkLess("root_radius", r, yClear)
}

// root is one fillet position: the corner (x, y) and the signs of the direction into the void.
type root[T Float] struct{ x, y, sx, sy T }

func addRoots[T Float](base Section[T], r T, roots []root[T]) (Filleted[T], error) {
	if r == 0 {
		return Filleted[T]{base}, nil
	}
	one, pi := fromF64[T](1), piOf[T]()
	a := one - pi/fromF64[T](4)
	area := a * r * r
	q := r * (one - one/(fromF64[T](6)*a))
	r4 := r * r * r * r
	j := r4 * (one/fromF64[T](3) - pi/fromF64[T](16) - one/(fromF64[T](36)*a))
	k := r4 * (one/fromF64[T](8) - one/(fromF64[T](36)*a))
	total := base.Area
	var mx, my T
	for _, p := range roots {
		total += area
		mx += area * (p.x + p.sx*q - base.Cx)
		my += area * (p.y + p.sy*q - base.Cy)
	}
	dx, dy := mx/total, my/total
	cx, cy := base.Cx+dx, base.Cy+dy
	ixx := base.Ixx + base.Area*dy*dy
	iyy := base.Iyy + base.Area*dx*dx
	ixy := base.Ixy + base.Area*dx*dy
	for _, p := range roots {
		px, py := p.x+p.sx*q-cx, p.y+p.sy*q-cy
		ixx = ixx + j + area*py*py
		iyy = iyy + j + area*px*px
		ixy = ixy + p.sx*p.sy*k + area*px*py
	}
	s, err := finish(local[T]{
		area: total, cx: cx, cy: cy, ixx: ixx, iyy: iyy, ixy: ixy,
		xMax: base.CLeft + base.CRight, yMax: base.CBottom + base.CTop,
	})
	return Filleted[T]{s}, err
}

// NewChannelFilleted makes a channel with two circular roots on the web. It checks the channel dimensions first, then root_radius:
// finite and nonnegative, then below flange_width - web_thickness, then below half of depth - 2 flange_thickness.
func NewChannelFilleted[T Float](depth, flangeWidth, flangeThickness, webThickness, rootRadius T) (Filleted[T], error) {
	c, err := NewChannel(depth, flangeWidth, flangeThickness, webThickness)
	if err != nil {
		return Filleted[T]{}, err
	}
	if err := checkRadius(rootRadius, flangeWidth-webThickness, (depth-2*flangeThickness)/2); err != nil {
		return Filleted[T]{}, err
	}
	base, err := c.Section()
	if err != nil {
		return Filleted[T]{}, err
	}
	return addRoots(base, rootRadius, []root[T]{
		{webThickness, flangeThickness, 1, 1},
		{webThickness, depth - flangeThickness, 1, -1},
	})
}

// NewTeeFilleted makes a tee with two circular roots under the flange. It checks the tee dimensions first, then root_radius:
// finite and nonnegative, then below (flange_width - web_thickness)/2, then below depth - flange_thickness.
func NewTeeFilleted[T Float](depth, flangeWidth, flangeThickness, webThickness, rootRadius T) (Filleted[T], error) {
	e, err := NewTee(depth, flangeWidth, flangeThickness, webThickness)
	if err != nil {
		return Filleted[T]{}, err
	}
	if err := checkRadius(rootRadius, (flangeWidth-webThickness)/2, depth-flangeThickness); err != nil {
		return Filleted[T]{}, err
	}
	base, err := e.Section()
	if err != nil {
		return Filleted[T]{}, err
	}
	return addRoots(base, rootRadius, []root[T]{
		{(flangeWidth - webThickness) / 2, depth - flangeThickness, -1, -1},
		{(flangeWidth + webThickness) / 2, depth - flangeThickness, 1, -1},
	})
}

// NewAngleFilleted makes an angle with one circular root. It checks the angle dimensions first, then root_radius:
// finite and nonnegative, then below leg_x - thickness, then below leg_y - thickness.
func NewAngleFilleted[T Float](legX, legY, thickness, rootRadius T) (Filleted[T], error) {
	a, err := NewAngle(legX, legY, thickness)
	if err != nil {
		return Filleted[T]{}, err
	}
	if err := checkRadius(rootRadius, legX-thickness, legY-thickness); err != nil {
		return Filleted[T]{}, err
	}
	base, err := a.Section()
	if err != nil {
		return Filleted[T]{}, err
	}
	return addRoots(base, rootRadius, []root[T]{{thickness, thickness, 1, 1}})
}

// taperRoot checks the slope (finite, nonnegative) and gives the flange thickness at the web.
func taperRoot[T Float](depth, tip, run, slope T) (T, error) {
	if err := checkNonnegative("slope", slope); err != nil {
		return 0, err
	}
	t := tip + slope*run
	return t, checkWall("slope", t, depth)
}

// NewIShapeSymmetricTapered makes a symmetric I shape whose flange thickness grows from flange_thickness at the free edge with the
// given slope (dimensionless, nonnegative) toward the web. It checks the symmetric dimensions first, then slope. Zero slope gives the sharp section.
func NewIShapeSymmetricTapered[T Float](depth, flangeWidth, flangeThickness, webThickness, slope T) (Tapered[T], error) {
	sharp, err := NewIShapeSymmetric(depth, flangeWidth, flangeThickness, webThickness)
	if err != nil {
		return Tapered[T]{}, err
	}
	run := (flangeWidth - webThickness) / 2
	r, err := taperRoot(depth, flangeThickness, run, slope)
	if err != nil {
		return Tapered[T]{}, err
	}
	var s Section[T]
	if slope == 0 {
		s, err = sharp.Section()
	} else {
		d, b, t, right := depth, flangeWidth, flangeThickness, flangeWidth-run
		s, err = Polygon([][2]T{{0, 0}, {b, 0}, {b, t}, {right, r}, {right, d - r}, {b, d - t}, {b, d}, {0, d}, {0, d - t}, {run, d - r}, {run, r}, {0, t}})
	}
	return Tapered[T]{s}, err
}

// NewChannelTapered makes a channel whose flange thickness grows from flange_thickness at the free edge with the given slope toward
// the web. It checks the channel dimensions first, then slope. Zero slope gives the sharp section.
func NewChannelTapered[T Float](depth, flangeWidth, flangeThickness, webThickness, slope T) (Tapered[T], error) {
	sharp, err := NewChannel(depth, flangeWidth, flangeThickness, webThickness)
	if err != nil {
		return Tapered[T]{}, err
	}
	r, err := taperRoot(depth, flangeThickness, flangeWidth-webThickness, slope)
	if err != nil {
		return Tapered[T]{}, err
	}
	var s Section[T]
	if slope == 0 {
		s, err = sharp.Section()
	} else {
		d, b, t, w := depth, flangeWidth, flangeThickness, webThickness
		s, err = Polygon([][2]T{{0, 0}, {b, 0}, {b, t}, {w, r}, {w, d - r}, {b, d - t}, {b, d}, {0, d}})
	}
	return Tapered[T]{s}, err
}
