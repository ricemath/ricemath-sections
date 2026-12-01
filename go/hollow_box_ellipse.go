package sections

// HollowRectangle is a hollow rectangle with one wall thickness t and sharp corners.
//
// Frame: the bounding box is [0, width] x [0, height]; the hole is [t, b-t] x [t, h-t].
// Formulas: the sum of four rectangles (x, y, w, h), in order the bottom wall (0, 0, b, t),
// the top wall (0, h-t, b, t), the left wall (0, t, t, h-2t) and the right wall
// (b-t, t, t, h-2t). There is no difference of powers b h^3 - bi hi^3.
// Source: textbook closed forms (read: none).
//
// Errors: NewHollowRectangle gives ErrInvalidInput; Section gives ErrOutOfRange.
type HollowRectangle[T Float] struct{ width, height, thickness T }

// NewHollowRectangle checks width, height and thickness: each must be finite and positive.
// Then thickness must be less than half of the width and of the height.
func NewHollowRectangle[T Float](width, height, thickness T) (HollowRectangle[T], error) {
	for _, err := range []error{
		checkLength("width", width),
		checkLength("height", height),
		checkLength("thickness", thickness),
		checkWall("thickness", thickness, width),
		checkWall("thickness", thickness, height),
	} {
		if err != nil {
			return HollowRectangle[T]{}, err
		}
	}
	return HollowRectangle[T]{width, height, thickness}, nil
}

// Width is the outer width (along x).
func (r HollowRectangle[T]) Width() T { return r.width }

// Height is the outer height (along y).
func (r HollowRectangle[T]) Height() T { return r.height }

// Thickness is the wall thickness.
func (r HollowRectangle[T]) Thickness() T { return r.thickness }

// Section gives the properties, including Zpx and Zpy, or ErrOutOfRange.
func (r HollowRectangle[T]) Section() (Section[T], error) {
	b, h, t := r.width, r.height, r.thickness
	innerH := h - T(fromF64[T](2)*t)
	return sectionOfRects([]rect[T]{
		{0, 0, b, t},
		{0, h - t, b, t},
		{0, t, t, innerH},
		{b - t, t, t, innerH},
	})
}

// Ellipse is a solid ellipse given by its full axes.
//
// Frame: the bounding box is [0, width] x [0, height], with the centre (a, b), where
// a = width/2 and b = height/2.
// Formulas: area = pi a b, Ixx = pi a b^3/4, Iyy = pi a^3 b/4, Zpx = 4 a b^2/3,
// Zpy = 4 a^2 b/3. Source: textbook closed forms (read: none).
//
// Errors: NewEllipse gives ErrInvalidInput; Section gives ErrOutOfRange.
type Ellipse[T Float] struct{ width, height T }

// NewEllipse checks width, then height: each must be finite and positive.
func NewEllipse[T Float](width, height T) (Ellipse[T], error) {
	if err := checkLength("width", width); err != nil {
		return Ellipse[T]{}, err
	}
	if err := checkLength("height", height); err != nil {
		return Ellipse[T]{}, err
	}
	return Ellipse[T]{width, height}, nil
}

// Width is the full axis along x.
func (e Ellipse[T]) Width() T { return e.width }

// Height is the full axis along y.
func (e Ellipse[T]) Height() T { return e.height }

// Section gives the ellipse properties, or ErrOutOfRange.
func (e Ellipse[T]) Section() (Section[T], error) {
	w, h := e.width, e.height
	two, three, four := fromF64[T](2), fromF64[T](3), fromF64[T](4)
	a, b := w/two, h/two
	pi := piOf[T]()
	return finish(local[T]{
		area: pi * a * b, cx: a, cy: b,
		ixx: pi * a * b * b * b / four, iyy: pi * a * a * a * b / four,
		xMax: w, yMax: h,
		zpx: four * a * b * b / three, zpy: four * a * a * b / three,
		hasZpx: true, hasZpy: true,
	})
}

// HollowEllipse is an ellipse minus a concentric inner ellipse.
//
// Frame: the bounding box is [0, width] x [0, height], with the centre (a, b).
// Formulas: with a = width/2, b = height/2, ai = innerWidth/2, bi = innerHeight/2,
// da = a - ai and db = b - bi (factored forms, no difference of fourth powers):
//
//	area = pi (a db + bi da)
//	Ixx = pi/4 (a db (b^2 + b bi + bi^2) + bi^3 da)
//	Iyy = pi/4 (b da (a^2 + a ai + ai^2) + ai^3 db)
//	Zpx = 4/3 (a db (b + bi) + bi^2 da)
//	Zpy = 4/3 (b da (a + ai) + ai^2 db)
//
// Source: textbook closed forms (read: none).
//
// Errors: NewHollowEllipse gives ErrInvalidInput; Section gives ErrOutOfRange.
type HollowEllipse[T Float] struct{ width, height, innerWidth, innerHeight T }

// NewHollowEllipse checks width, height, inner_width and inner_height: each must be finite
// and positive. Then each inner axis must be less than its outer axis.
func NewHollowEllipse[T Float](width, height, innerWidth, innerHeight T) (HollowEllipse[T], error) {
	for _, err := range []error{
		checkLength("width", width),
		checkLength("height", height),
		checkLength("inner_width", innerWidth),
		checkLength("inner_height", innerHeight),
		checkLess("inner_width", innerWidth, width),
		checkLess("inner_height", innerHeight, height),
	} {
		if err != nil {
			return HollowEllipse[T]{}, err
		}
	}
	return HollowEllipse[T]{width, height, innerWidth, innerHeight}, nil
}

// Width is the outer full axis along x.
func (e HollowEllipse[T]) Width() T { return e.width }

// Height is the outer full axis along y.
func (e HollowEllipse[T]) Height() T { return e.height }

// InnerWidth is the inner full axis along x.
func (e HollowEllipse[T]) InnerWidth() T { return e.innerWidth }

// InnerHeight is the inner full axis along y.
func (e HollowEllipse[T]) InnerHeight() T { return e.innerHeight }

// Section gives the hollow ellipse properties, or ErrOutOfRange.
func (e HollowEllipse[T]) Section() (Section[T], error) {
	w, h := e.width, e.height
	two, three, four := fromF64[T](2), fromF64[T](3), fromF64[T](4)
	a, b := w/two, h/two
	ai, bi := e.innerWidth/two, e.innerHeight/two
	da, db := a-ai, b-bi
	pi := piOf[T]()
	area := pi * (T(a*db) + T(bi*da))
	ixx := pi / four * (T(a*db*(T(b*b)+T(b*bi)+T(bi*bi))) + T(bi*bi*bi*da))
	iyy := pi / four * (T(b*da*(T(a*a)+T(a*ai)+T(ai*ai))) + T(ai*ai*ai*db))
	zpx := four / three * (T(a*db*(b+bi)) + T(bi*bi*da))
	zpy := four / three * (T(b*da*(a+ai)) + T(ai*ai*db))
	return finish(local[T]{
		area: area, cx: a, cy: b, ixx: ixx, iyy: iyy, xMax: w, yMax: h,
		zpx: zpx, zpy: zpy, hasZpx: true, hasZpy: true,
	})
}
