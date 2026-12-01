package sections

// Rectangle is solid, width along x, height along y, in [0,b] x [0,h].
// Area = b*h, centroid = (b/2,h/2), Ixx = b*h^3/12, Iyy = h*b^3/12,
// Zpx = b*h^2/4 and Zpy = h*b^2/4.
type Rectangle[T Float] struct{ width, height T }

// NewRectangle checks width, then height: each must be finite and positive.
func NewRectangle[T Float](width, height T) (Rectangle[T], error) {
	if err := checkLength("width", width); err != nil {
		return Rectangle[T]{}, err
	}
	if err := checkLength("height", height); err != nil {
		return Rectangle[T]{}, err
	}
	return Rectangle[T]{width, height}, nil
}

// Width is the extent along x.
func (r Rectangle[T]) Width() T { return r.width }

// Height is the extent along y.
func (r Rectangle[T]) Height() T { return r.height }

// Section gives the rectangle properties, or ErrOutOfRange.
func (r Rectangle[T]) Section() (Section[T], error) {
	b, h := r.width, r.height
	twelve, four := fromF64[T](12), fromF64[T](4)
	return finish(local[T]{area: b * h, cx: b * 0.5, cy: h * 0.5, ixx: b * h * h * h / twelve, iyy: h * b * b * b / twelve, xMax: b, yMax: h, zpx: b * h * h / four, zpy: h * b * b / four, hasZpx: true, hasZpy: true})
}

// Circle is solid with diameter d, in [0,d] x [0,d], centred at (d/2,d/2).
// Area = pi*d^2/4, Ixx = Iyy = pi*d^4/64, Zpx = Zpy = d^3/6.
type Circle[T Float] struct{ diameter T }

// NewCircle checks that diameter is finite and positive.
func NewCircle[T Float](diameter T) (Circle[T], error) {
	if err := checkLength("diameter", diameter); err != nil {
		return Circle[T]{}, err
	}
	return Circle[T]{diameter}, nil
}

// Diameter is the diameter.
func (c Circle[T]) Diameter() T { return c.diameter }

// Section gives the circle properties, or ErrOutOfRange.
func (c Circle[T]) Section() (Section[T], error) {
	d := c.diameter
	d2 := d * d
	i, zp := piOf[T]()/fromF64[T](64)*d2*d2, d*d*d/fromF64[T](6)
	return finish(local[T]{area: piOf[T]() / fromF64[T](4) * d * d, cx: d * 0.5, cy: d * 0.5, ixx: i, iyy: i, xMax: d, yMax: d, zpx: zp, zpy: zp, hasZpx: true, hasZpy: true})
}

// HollowCircle is a pipe of outer diameter d and wall t, in [0,d] x [0,d],
// centred at (d/2,d/2). With di = d-2*t, Area = pi*t*(d-t),
// Ixx = Iyy = pi/16*t*(d-t)*(d^2+di^2), Zpx = Zpy = t*(d^2+d*di+di^2)/3.
// These factored forms preserve thin-wall accuracy.
type HollowCircle[T Float] struct{ diameter, thickness T }

// NewHollowCircle checks diameter, then thickness, including 2*thickness < diameter.
func NewHollowCircle[T Float](diameter, thickness T) (HollowCircle[T], error) {
	if err := checkLength("diameter", diameter); err != nil {
		return HollowCircle[T]{}, err
	}
	if err := checkLength("thickness", thickness); err != nil {
		return HollowCircle[T]{}, err
	}
	if err := checkWall("thickness", thickness, diameter); err != nil {
		return HollowCircle[T]{}, err
	}
	return HollowCircle[T]{diameter, thickness}, nil
}

// Diameter is the outer diameter.
func (h HollowCircle[T]) Diameter() T { return h.diameter }

// Thickness is the wall thickness.
func (h HollowCircle[T]) Thickness() T { return h.thickness }

// Section gives the pipe properties, or ErrOutOfRange.
func (h HollowCircle[T]) Section() (Section[T], error) {
	d, t := h.diameter, h.thickness
	di, dm := d-(t+t), d-t
	i := piOf[T]() / fromF64[T](16) * t * dm * (T(d*d) + T(di*di))
	zp := t * (T(d*d) + T(d*di) + T(di*di)) / fromF64[T](3)
	return finish(local[T]{area: piOf[T]() * t * dm, cx: d * 0.5, cy: d * 0.5, ixx: i, iyy: i, xMax: d, yMax: d, zpx: zp, zpy: zp, hasZpx: true, hasZpy: true})
}
