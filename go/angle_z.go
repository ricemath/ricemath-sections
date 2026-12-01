package sections

// Angle is an L section of two disjoint rectangles. Frame: the bounding box starts at the origin; the horizontal leg is [0, legX] x [0, t]
// and the vertical leg is [0, t] x [t, legY]. Formulas: the moments sum the two rectangles by the parallel-axis rule, Ixy is negative, and
// the plastic moduli use equal-area lines through the rectangle union. Source: textbook closed forms (read: none). Errors: NewAngle and
// NewAngleEqual give ErrInvalidInput; Section gives ErrOutOfRange.
type Angle[T Float] struct{ legX, legY, thickness T }

// NewAngle checks leg_x, leg_y and thickness (finite and positive), then that thickness is less than leg_x, then less than leg_y.
func NewAngle[T Float](legX, legY, thickness T) (Angle[T], error) {
	return checked(Angle[T]{legX, legY, thickness},
		checkLength("leg_x", legX), checkLength("leg_y", legY), checkLength("thickness", thickness),
		checkLess("thickness", thickness, legX), checkLess("thickness", thickness, legY))
}

// NewAngleEqual makes an angle with equal legs in the frame of NewAngle: it checks leg, then thickness (finite and positive), then that
// thickness is less than leg.
func NewAngleEqual[T Float](leg, thickness T) (Angle[T], error) {
	return checked(Angle[T]{leg, leg, thickness},
		checkLength("leg", leg), checkLength("thickness", thickness), checkLess("thickness", thickness, leg))
}

// LegX is the horizontal leg length, including the corner.
func (a Angle[T]) LegX() T { return a.legX }

// LegY is the vertical leg length, including the corner.
func (a Angle[T]) LegY() T { return a.legY }

// Thickness is the thickness of both legs.
func (a Angle[T]) Thickness() T { return a.thickness }

// Section sums the horizontal leg and the remaining vertical leg, with both plastic moduli, or gives ErrOutOfRange.
func (a Angle[T]) Section() (Section[T], error) {
	bx, by, t := a.legX, a.legY, a.thickness
	return sectionOfRects([]rect[T]{{0, 0, bx, t}, {0, t, t, by - t}})
}

// ZShape is a Z section with the bottom flange to the left and the top flange to the right. Frame: the bottom flange is [0, bf] x [0, tf],
// the web is [bf-tw, bf] x [tf, d-tf], and the top flange is [bf-tw, 2 bf-tw] x [d-tf, d]. Formulas: the moments sum the three rectangles
// with positive Ixy; the plastic moduli use equal-area lines. Source: textbook closed forms (read: none). Errors: NewZShape gives
// ErrInvalidInput; Section gives ErrOutOfRange.
type ZShape[T Float] struct{ depth, flangeWidth, flangeThickness, webThickness T }

// NewZShape checks the four dimensions (finite and positive) in parameter order, then flange_thickness against half of depth, then
// web_thickness against flange_width.
func NewZShape[T Float](depth, flangeWidth, flangeThickness, webThickness T) (ZShape[T], error) {
	return checked(ZShape[T]{depth, flangeWidth, flangeThickness, webThickness},
		checkLength("depth", depth), checkLength("flange_width", flangeWidth),
		checkLength("flange_thickness", flangeThickness), checkLength("web_thickness", webThickness),
		checkWall("flange_thickness", flangeThickness, depth), checkLess("web_thickness", webThickness, flangeWidth))
}

// Depth is the total depth along y.
func (z ZShape[T]) Depth() T { return z.depth }

// FlangeWidth is the width of each flange along x, including the web thickness.
func (z ZShape[T]) FlangeWidth() T { return z.flangeWidth }

// FlangeThickness is the thickness of each flange along y.
func (z ZShape[T]) FlangeThickness() T { return z.flangeThickness }

// WebThickness is the web thickness along x.
func (z ZShape[T]) WebThickness() T { return z.webThickness }

// Section sums the bottom flange, the clear web and the top flange, with both plastic moduli, or gives ErrOutOfRange.
func (z ZShape[T]) Section() (Section[T], error) {
	d, bf, tf, tw := z.depth, z.flangeWidth, z.flangeThickness, z.webThickness
	return sectionOfRects([]rect[T]{{0, 0, bf, tf}, {bf - tw, tf, tw, d - T(fromF64[T](2)*tf)}, {bf - tw, d - tf, bf, tf}})
}
