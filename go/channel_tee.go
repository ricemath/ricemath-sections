package sections

// dims holds the four dimensions of a channel or a tee and gives their getters.
type dims[T Float] struct{ depth, flangeWidth, flangeThickness, webThickness T }

// Depth is the depth along y.
func (d dims[T]) Depth() T { return d.depth }

// FlangeWidth is the flange width along x.
func (d dims[T]) FlangeWidth() T { return d.flangeWidth }

// FlangeThickness is the flange thickness along y.
func (d dims[T]) FlangeThickness() T { return d.flangeThickness }

// WebThickness is the web (or stem) thickness along x.
func (d dims[T]) WebThickness() T { return d.webThickness }

// Channel is a C shape with sharp corners: a web on the left and two flanges to the right. Frame: the bottom flange is [0, bf] x [0, tf],
// the top flange is [0, bf] x [d-tf, d] and the web is [0, tw] x [tf, d-tf]. Formulas: area 2 bf tf + tw (d - 2 tf), centroid y = d/2;
// the moments and plastic moduli come from the union of the three rectangles. Source: textbook closed forms (read: none). Errors:
// NewChannel gives ErrInvalidInput; Section gives ErrOutOfRange.
type Channel[T Float] struct{ dims[T] }

// NewChannel checks the four dimensions (finite and positive) in parameter order, then flange_thickness against half of depth, then
// web_thickness against flange_width.
func NewChannel[T Float](depth, flangeWidth, flangeThickness, webThickness T) (Channel[T], error) {
	return checked(Channel[T]{dims[T]{depth, flangeWidth, flangeThickness, webThickness}},
		checkLength("depth", depth), checkLength("flange_width", flangeWidth),
		checkLength("flange_thickness", flangeThickness), checkLength("web_thickness", webThickness),
		checkWall("flange_thickness", flangeThickness, depth), checkLess("web_thickness", webThickness, flangeWidth))
}

// Section sums the two flanges and the web, with both plastic moduli, or gives ErrOutOfRange.
func (c Channel[T]) Section() (Section[T], error) {
	d, bf, tf, tw := c.depth, c.flangeWidth, c.flangeThickness, c.webThickness
	return sectionOfRects([]rect[T]{{0, 0, bf, tf}, {0, d - tf, bf, tf}, {0, tf, tw, d - T(fromF64[T](2)*tf)}})
}

// Tee is a T shape with sharp corners: a flange on top and a stem down the middle. Frame: the flange is [0, bf] x [d-tf, d] and the stem
// is [bf/2-tw/2, bf/2+tw/2] x [0, d-tf]. Formulas: area bf tf + tw (d - tf), centroid x = bf/2; the moments and plastic moduli come from
// the union of the two rectangles. Source: textbook closed forms (read: none). Errors: NewTee gives ErrInvalidInput; Section gives
// ErrOutOfRange.
type Tee[T Float] struct{ dims[T] }

// NewTee checks the four dimensions (finite and positive) in parameter order, then flange_thickness against depth, then web_thickness
// against flange_width.
func NewTee[T Float](depth, flangeWidth, flangeThickness, webThickness T) (Tee[T], error) {
	return checked(Tee[T]{dims[T]{depth, flangeWidth, flangeThickness, webThickness}},
		checkLength("depth", depth), checkLength("flange_width", flangeWidth),
		checkLength("flange_thickness", flangeThickness), checkLength("web_thickness", webThickness),
		checkLess("flange_thickness", flangeThickness, depth), checkLess("web_thickness", webThickness, flangeWidth))
}

// Section sums the flange and the stem, with both plastic moduli, or gives ErrOutOfRange.
func (e Tee[T]) Section() (Section[T], error) {
	d, bf, tf, tw := e.depth, e.flangeWidth, e.flangeThickness, e.webThickness
	return sectionOfRects([]rect[T]{{0, d - tf, bf, tf}, {bf/2 - tw/2, 0, tw, d - tf}})
}
