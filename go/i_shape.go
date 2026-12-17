package sections

// IShape is an I shape with two centered flanges and a web; optional circular root fillets (symmetric only), no taper. Frame: the origin is the lower-left corner of the
// bounding box [0, max(topWidth, bottomWidth)] x [0, depth]; both flanges and the web share its vertical centreline. Formulas: the moments
// sum the bottom flange, web and top flange as disjoint rectangles about their common centroid; the plastic moduli use their exact
// equal-area lines. Source: textbook closed forms (read: none). Errors: the constructors give ErrInvalidInput; Section gives ErrOutOfRange.
type IShape[T Float] struct {
	depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness T
	rootRadius                                                                T
}

// NewIShape makes an I shape with independent flanges. It checks the six dimensions (finite and positive) in parameter order, then that
// the flange thicknesses sum to less than depth (name top_thickness), then web_thickness against top_width and against bottom_width.
func NewIShape[T Float](depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness T) (IShape[T], error) {
	return checked(IShape[T]{depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness, 0},
		checkLength("depth", depth), checkLength("top_width", topWidth), checkLength("top_thickness", topThickness),
		checkLength("bottom_width", bottomWidth), checkLength("bottom_thickness", bottomThickness),
		checkLength("web_thickness", webThickness), checkLess("top_thickness", topThickness+bottomThickness, depth),
		checkLess("web_thickness", webThickness, topWidth), checkLess("web_thickness", webThickness, bottomWidth))
}

// NewIShapeSymmetric makes an I shape with equal flanges. It checks the four dimensions (finite and positive) in parameter order, then
// flange_thickness against half of depth, then web_thickness against flange_width.
func NewIShapeSymmetric[T Float](depth, flangeWidth, flangeThickness, webThickness T) (IShape[T], error) {
	return checked(IShape[T]{depth, flangeWidth, flangeThickness, flangeWidth, flangeThickness, webThickness, 0},
		checkLength("depth", depth), checkLength("flange_width", flangeWidth),
		checkLength("flange_thickness", flangeThickness), checkLength("web_thickness", webThickness),
		checkWall("flange_thickness", flangeThickness, depth), checkLess("web_thickness", webThickness, flangeWidth))
}

// Depth is the total depth along y, including both flanges.
func (s IShape[T]) Depth() T { return s.depth }

// TopWidth is the top flange width along x.
func (s IShape[T]) TopWidth() T { return s.topWidth }

// TopThickness is the top flange thickness along y.
func (s IShape[T]) TopThickness() T { return s.topThickness }

// BottomWidth is the bottom flange width along x.
func (s IShape[T]) BottomWidth() T { return s.bottomWidth }

// BottomThickness is the bottom flange thickness along y.
func (s IShape[T]) BottomThickness() T { return s.bottomThickness }

// WebThickness is the web thickness along x.
func (s IShape[T]) WebThickness() T { return s.webThickness }

// Section sums the bottom flange, web and top flange, with both plastic moduli, or gives ErrOutOfRange.
func (s IShape[T]) Section() (Section[T], error) {
	if s.rootRadius > 0 {
		return s.filleted()
	}
	width := s.bottomWidth
	if s.topWidth > s.bottomWidth {
		width = s.topWidth
	}
	xc := width / 2
	return sectionOfRects([]rect[T]{
		{xc - s.bottomWidth/2, 0, s.bottomWidth, s.bottomThickness},
		{xc - s.webThickness/2, s.bottomThickness, s.webThickness, s.depth - s.bottomThickness - s.topThickness},
		{xc - s.topWidth/2, s.depth - s.topThickness, s.topWidth, s.topThickness},
	})
}

// NewIShapeSymmetricFilleted makes a symmetric I shape with four circular root fillets. It checks the symmetric dimensions first, then
// root_radius: finite and positive, then 2 root_radius below depth - 2 flange_thickness, then below flange_width - web_thickness.
func NewIShapeSymmetricFilleted[T Float](depth, flangeWidth, flangeThickness, webThickness, rootRadius T) (IShape[T], error) {
	s, err := NewIShapeSymmetric(depth, flangeWidth, flangeThickness, webThickness)
	if err != nil {
		return IShape[T]{}, err
	}
	s.rootRadius = rootRadius
	return checked(s, checkLength("root_radius", rootRadius),
		checkWall("root_radius", rootRadius, depth-2*flangeThickness), checkWall("root_radius", rootRadius, flangeWidth-webThickness))
}

// RootRadius is the root radius, or zero for sharp corners.
func (s IShape[T]) RootRadius() T { return s.rootRadius }

// filleted gives the symmetric section with four root fillets. Each fillet adds an r by r square minus a quarter disc, with the moments
// about the centroid; the formulas are the closed forms in the Rust crate, transcribed here.
func (s IShape[T]) filleted() (Section[T], error) {
	d, b, t, w, r := s.depth, s.topWidth, s.topThickness, s.webThickness, s.rootRadius
	two, three, four, pi := fromF64[T](2), fromF64[T](3), fromF64[T](4), piOf[T]()
	h := d - two*t
	yf := (d - t) / two
	a := (fromF64[T](1) - pi/four) * r * r
	s1 := r * r * r / fromF64[T](6)
	s2 := (fromF64[T](1)/three - pi/fromF64[T](16)) * r * r * r * r
	dy := d/two - t - r
	dx := w/two + r
	ixx := two*b*t*(t*t/fromF64[T](12)+yf*yf) + w*h*h*h/fromF64[T](12) + four*(a*dy*dy+two*dy*s1+s2)
	iyy := two*t*b*b*b/fromF64[T](12) + h*w*w*w/fromF64[T](12) + four*(a*dx*dx-two*dx*s1+s2)
	return finish(local[T]{
		area: two*b*t + w*h + four*a, cx: b / two, cy: d / two, ixx: ixx, iyy: iyy, xMax: b, yMax: d,
		zpx: two*b*t*yf + w*h*h/four + four*(a*dy+s1), zpy: t*b*b/two + h*w*w/four + four*(a*dx-s1),
		hasZpx: true, hasZpy: true,
	})
}
