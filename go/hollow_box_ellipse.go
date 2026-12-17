package sections

import "cmp"

// checked gives the shape, or the first error in the order of the checks.
func checked[S any](shape S, checks ...error) (S, error) {
	if err := cmp.Or(checks...); err != nil {
		var zero S
		return zero, err
	}
	return shape, nil
}

// box holds the outer extents of a shape and gives their getters.
type box[T Float] struct{ width, height T }

// Width is the outer extent along x (a full axis for an ellipse).
func (b box[T]) Width() T { return b.width }

// Height is the outer extent along y (a full axis for an ellipse).
func (b box[T]) Height() T { return b.height }

// HollowRectangle has one wall thickness t and sharp corners. Frame: the bounding box is [0, width] x [0, height]; the hole is [t, b-t] x
// [t, h-t]. Formulas: the sum of four rectangles (x, y, w, h): the bottom wall (0, 0, b, t), the top wall (0, h-t, b, t), the left wall
// (0, t, t, h-2t) and the right wall (b-t, t, t, h-2t). There is no difference of powers b h^3 - bi hi^3. Source: textbook closed forms
// (read: none). Errors: NewHollowRectangle gives ErrInvalidInput; Section gives ErrOutOfRange.
type HollowRectangle[T Float] struct {
	box[T]
	thickness   T
	outerRadius T
}

// NewHollowRectangle checks width, height and thickness (finite and positive), then that thickness is less than half of the width and of
// the height.
func NewHollowRectangle[T Float](width, height, thickness T) (HollowRectangle[T], error) {
	return checked(HollowRectangle[T]{box[T]{width, height}, thickness, 0},
		checkLength("width", width), checkLength("height", height), checkLength("thickness", thickness),
		checkWall("thickness", thickness, width), checkWall("thickness", thickness, height))
}

// Thickness is the wall thickness.
func (r HollowRectangle[T]) Thickness() T { return r.thickness }

// Section gives the properties, including Zpx and Zpy, or ErrOutOfRange.
func (r HollowRectangle[T]) Section() (Section[T], error) {
	if r.outerRadius > 0 {
		return r.rounded()
	}
	b, h, t, innerH := r.width, r.height, r.thickness, r.height-T(fromF64[T](2)*r.thickness)
	return sectionOfRects([]rect[T]{{0, 0, b, t}, {0, h - t, b, t}, {0, t, t, innerH}, {b - t, t, t, innerH}})
}

// Ellipse is solid, given by its full axes. Frame: the bounding box is [0, width] x [0, height], centered at (a, b) with a = width/2 and b
// = height/2. Formulas: area = pi a b, Ixx = pi a b^3/4, Iyy = pi a^3 b/4, Zpx = 4 a b^2/3, Zpy = 4 a^2 b/3. Source: textbook closed forms
// (read: none). Errors: NewEllipse gives ErrInvalidInput; Section gives ErrOutOfRange.
type Ellipse[T Float] struct{ box[T] }

// NewEllipse checks width, then height: each must be finite and positive.
func NewEllipse[T Float](width, height T) (Ellipse[T], error) {
	return checked(Ellipse[T]{box[T]{width, height}}, checkLength("width", width), checkLength("height", height))
}

// Section gives the ellipse properties, or ErrOutOfRange.
func (e Ellipse[T]) Section() (Section[T], error) {
	w, h, two, three, four, pi := e.width, e.height, fromF64[T](2), fromF64[T](3), fromF64[T](4), piOf[T]()
	a, b := w/two, h/two
	return finish(local[T]{
		area: pi * a * b, cx: a, cy: b, ixx: pi * a * b * b * b / four, iyy: pi * a * a * a * b / four, xMax: w, yMax: h,
		zpx: four * a * b * b / three, zpy: four * a * a * b / three, hasZpx: true, hasZpy: true,
	})
}

// HollowEllipse is an ellipse minus a concentric inner ellipse. Frame: the bounding box is [0, width] x [0, height], centered at (a, b).
// Formulas, with a = width/2, b = height/2, ai = innerWidth/2, bi = innerHeight/2, da = a - ai and db = b - bi (factored forms):
//
//	area = pi (a db + bi da)
//	Ixx = pi/4 (a db (b^2 + b bi + bi^2) + bi^3 da), Iyy = pi/4 (b da (a^2 + a ai + ai^2) + ai^3 db)
//	Zpx = 4/3 (a db (b + bi) + bi^2 da), Zpy = 4/3 (b da (a + ai) + ai^2 db)
//
// Source: textbook closed forms (read: none). Errors: NewHollowEllipse gives ErrInvalidInput; Section gives ErrOutOfRange.
type HollowEllipse[T Float] struct {
	box[T]
	innerWidth, innerHeight T
}

// NewHollowEllipse checks width, height, inner_width and inner_height (finite and positive), then that each inner axis is less than its
// outer axis.
func NewHollowEllipse[T Float](width, height, innerWidth, innerHeight T) (HollowEllipse[T], error) {
	return checked(HollowEllipse[T]{box[T]{width, height}, innerWidth, innerHeight},
		checkLength("width", width), checkLength("height", height),
		checkLength("inner_width", innerWidth), checkLength("inner_height", innerHeight),
		checkLess("inner_width", innerWidth, width), checkLess("inner_height", innerHeight, height))
}

// InnerWidth is the inner full axis along x.
func (e HollowEllipse[T]) InnerWidth() T { return e.innerWidth }

// InnerHeight is the inner full axis along y.
func (e HollowEllipse[T]) InnerHeight() T { return e.innerHeight }

// Section gives the hollow ellipse properties, or ErrOutOfRange.
func (e HollowEllipse[T]) Section() (Section[T], error) {
	w, h, two, three, four, pi := e.width, e.height, fromF64[T](2), fromF64[T](3), fromF64[T](4), piOf[T]()
	a, b, ai, bi := w/two, h/two, e.innerWidth/two, e.innerHeight/two
	da, db := a-ai, b-bi
	return finish(local[T]{
		area: pi * (T(a*db) + T(bi*da)), cx: a, cy: b, xMax: w, yMax: h,
		ixx: pi / four * (T(a*db*(T(b*b)+T(b*bi)+T(bi*bi))) + T(bi*bi*bi*da)),
		iyy: pi / four * (T(b*da*(T(a*a)+T(a*ai)+T(ai*ai))) + T(ai*ai*ai*db)),
		zpx: four / three * (T(a*db*(b+bi)) + T(bi*bi*da)),
		zpy: four / three * (T(b*da*(a+ai)) + T(ai*ai*db)), hasZpx: true, hasZpy: true,
	})
}

// NewHollowRectangleRounded makes a hollow rectangle with concentric rounded corners. It checks the sharp dimensions first, then
// outer_radius: finite and positive, then thickness below outer_radius, then 2 outer_radius below width and below height.
func NewHollowRectangleRounded[T Float](width, height, thickness, outerRadius T) (HollowRectangle[T], error) {
	r, err := NewHollowRectangle(width, height, thickness)
	if err != nil {
		return HollowRectangle[T]{}, err
	}
	r.outerRadius = outerRadius
	return checked(r, checkLength("outer_radius", outerRadius), checkLess("outer_radius", thickness, outerRadius),
		checkWall("outer_radius", outerRadius, width), checkWall("outer_radius", outerRadius, height))
}

// OuterRadius is the outer corner radius, or zero for sharp corners.
func (r HollowRectangle[T]) OuterRadius() T { return r.outerRadius }

// rounded gives the section with quarter annuli at the corners. The formulas are the closed forms in the Rust crate, transcribed here,
// with ri = outer_radius - thickness.
func (r HollowRectangle[T]) rounded() (Section[T], error) {
	b, h, t, ro := r.width, r.height, r.thickness, r.outerRadius
	ri := ro - t
	two, three, four, pi := fromF64[T](2), fromF64[T](3), fromF64[T](4), piOf[T]()
	a := pi * t * (ro + ri) / four
	s1 := t * (ro*ro + ro*ri + ri*ri) / three
	s2 := pi * t * (ro + ri) * (ro*ro + ri*ri) / fromF64[T](16)
	dx := b/two - ro
	dy := h/two - ro
	moments := func(dim, d, other T) (T, T) {
		wallA := four * other * t
		offset := (dim - t) / two
		i := wallA*(offset*offset+t*t/fromF64[T](12)) + four/three*t*d*d*d + four*(a*d*d+two*d*s1+s2)
		z := wallA*offset + two*t*d*d + four*(a*d+s1)
		return i, z
	}
	ixx, zpx := moments(h, dy, dx)
	iyy, zpy := moments(b, dx, dy)
	return finish(local[T]{
		area: four*t*(dx+dy) + four*a, cx: b / two, cy: h / two, ixx: ixx, iyy: iyy, xMax: b, yMax: h,
		zpx: zpx, zpy: zpy, hasZpx: true, hasZpy: true,
	})
}
