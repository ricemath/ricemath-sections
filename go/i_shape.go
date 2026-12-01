package sections

// IShape is an I shape with two centred flanges and a web, without fillets or taper. Frame: the origin is the lower-left corner of the
// bounding box [0, max(topWidth, bottomWidth)] x [0, depth]; both flanges and the web share its vertical centreline. Formulas: the moments
// sum the bottom flange, web and top flange as disjoint rectangles about their common centroid; the plastic moduli use their exact
// equal-area lines. Source: textbook closed forms (read: none). Errors: the constructors give ErrInvalidInput; Section gives ErrOutOfRange.
type IShape[T Float] struct{ depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness T }

// NewIShape makes an I shape with independent flanges. It checks the six dimensions (finite and positive) in parameter order, then that
// the flange thicknesses sum to less than depth (name top_thickness), then web_thickness against top_width and against bottom_width.
func NewIShape[T Float](depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness T) (IShape[T], error) {
	return checked(IShape[T]{depth, topWidth, topThickness, bottomWidth, bottomThickness, webThickness},
		checkLength("depth", depth), checkLength("top_width", topWidth), checkLength("top_thickness", topThickness),
		checkLength("bottom_width", bottomWidth), checkLength("bottom_thickness", bottomThickness),
		checkLength("web_thickness", webThickness), checkLess("top_thickness", topThickness+bottomThickness, depth),
		checkLess("web_thickness", webThickness, topWidth), checkLess("web_thickness", webThickness, bottomWidth))
}

// NewIShapeSymmetric makes an I shape with equal flanges. It checks the four dimensions (finite and positive) in parameter order, then
// flange_thickness against half of depth, then web_thickness against flange_width.
func NewIShapeSymmetric[T Float](depth, flangeWidth, flangeThickness, webThickness T) (IShape[T], error) {
	return checked(IShape[T]{depth, flangeWidth, flangeThickness, flangeWidth, flangeThickness, webThickness},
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
	width := s.topWidth
	if !(s.topWidth > s.bottomWidth) {
		width = s.bottomWidth
	}
	xc := width / 2
	return sectionOfRects([]rect[T]{
		{xc - s.bottomWidth/2, 0, s.bottomWidth, s.bottomThickness},
		{xc - s.webThickness/2, s.bottomThickness, s.webThickness, s.depth - s.bottomThickness - s.topThickness},
		{xc - s.topWidth/2, s.depth - s.topThickness, s.topWidth, s.topThickness},
	})
}
