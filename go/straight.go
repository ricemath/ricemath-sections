package sections

// Triangle has a horizontal base and an apex at (apexOffset, height).
//
// Frame: the vertices (0, 0), (base, 0), (apexOffset, height), moved in x by
// -min(0, apexOffset) so the bounding box starts at the origin. apexOffset may be negative
// or greater than base.
// Formulas (b = base, h = height, a = apexOffset): area = b h/2, cy = h/3,
// Ixx = b h^3/36, Iyy = b h (b^2 - a b + a^2)/36, Ixy = b h^2 (2a - b)/72,
// Zpx = b h^2 (2 - sqrt(2))/6; there is no Zpy. Source: textbook closed forms (read: none).
//
// Errors: NewTriangle gives ErrInvalidInput; Section gives ErrOutOfRange.
type Triangle[T Float] struct{ base, height, apexOffset T }

// NewTriangle checks base and height (finite and positive), then apex_offset (finite).
func NewTriangle[T Float](base, height, apexOffset T) (Triangle[T], error) {
	for _, err := range []error{
		checkLength("base", base),
		checkLength("height", height),
		checkFinite("apex_offset", apexOffset),
	} {
		if err != nil {
			return Triangle[T]{}, err
		}
	}
	return Triangle[T]{base, height, apexOffset}, nil
}

// Base is the base (along x, before the frame move).
func (s Triangle[T]) Base() T { return s.base }

// Height is the height (along y).
func (s Triangle[T]) Height() T { return s.height }

// ApexOffset is the x coordinate of the apex, before the frame move.
func (s Triangle[T]) ApexOffset() T { return s.apexOffset }

// Section gives the triangle properties, or ErrOutOfRange.
func (s Triangle[T]) Section() (Section[T], error) {
	b, h, a := s.base, s.height, s.apexOffset
	two, three, six := fromF64[T](2), fromF64[T](3), fromF64[T](6)
	thirtySix, seventyTwo := fromF64[T](36), fromF64[T](72)
	// x0 is the unmoved left edge; the box then starts at x = 0.
	var x0 T
	if a < 0 {
		x0 = a
	}
	right := a
	if b > a {
		right = b
	}
	return finish(local[T]{
		area: b * h / two,
		cx:   (b+a)/three - x0,
		cy:   h / three,
		ixx:  b * h * h * h / thirtySix,
		iyy:  b * h * (T(b*b) - T(a*b) + T(a*a)) / thirtySix,
		ixy:  b * h * h * (T(two*a) - b) / seventyTwo,
		xMax: right - x0,
		yMax: h,
		zpx:  b * h * h * (two - sqrt(two)) / six, hasZpx: true,
	})
}

// Trapezoid is an isosceles trapezoid with horizontal parallel sides.
//
// Frame: (0, 0), (b1, 0), ((b1+b2)/2, h), ((b1-b2)/2, h), moved in x by
// -min(0, (b1-b2)/2).
// Formulas (b1 = bottomWidth, b2 = topWidth, h = height, s = b1 + b2): area = h s/2,
// cy = h (b1 + 2 b2)/(3 s), Ixx = h^3 ((b1^2 + 4 b1 b2 + b2^2)/(36 s)) (that order, so
// h^3 b^2 does not overflow), Iyy = h s (b1^2 + b2^2)/48,
// Zpy = h (b1^2 + b1 b2 + b2^2)/12 and Zpx = G(h) - 2 G(yp), with
// m = sqrt((b1^2 + b2^2)/2), yp = h s/(2 (m + b1)), k = (b2 - b1)/h and
// G(y) = b1 (y^2/2 - yp y) + k (y^3/3 - yp y^2/2).
// Source: textbook closed forms (read: none).
//
// Errors: NewTrapezoid gives ErrInvalidInput; Section gives ErrOutOfRange.
type Trapezoid[T Float] struct{ bottomWidth, topWidth, height T }

// NewTrapezoid checks bottom_width, top_width and height: each must be finite and positive.
func NewTrapezoid[T Float](bottomWidth, topWidth, height T) (Trapezoid[T], error) {
	for _, err := range []error{
		checkLength("bottom_width", bottomWidth),
		checkLength("top_width", topWidth),
		checkLength("height", height),
	} {
		if err != nil {
			return Trapezoid[T]{}, err
		}
	}
	return Trapezoid[T]{bottomWidth, topWidth, height}, nil
}

// BottomWidth is the bottom width (along x).
func (s Trapezoid[T]) BottomWidth() T { return s.bottomWidth }

// TopWidth is the top width (along x).
func (s Trapezoid[T]) TopWidth() T { return s.topWidth }

// Height is the height (along y).
func (s Trapezoid[T]) Height() T { return s.height }

// Section gives the trapezoid properties, or ErrOutOfRange.
func (s Trapezoid[T]) Section() (Section[T], error) {
	b1, b2, h := s.bottomWidth, s.topWidth, s.height
	two, three, four := fromF64[T](2), fromF64[T](3), fromF64[T](4)
	twelve, thirtySix, fortyEight := fromF64[T](12), fromF64[T](36), fromF64[T](48)
	var x0 T
	if b2 > b1 {
		x0 = (b1 - b2) / two
	}
	right := (b1 + b2) / two
	if b1 > b2 {
		right = b1
	}
	sum := b1 + b2
	m := sqrt((T(b1*b1) + T(b2*b2)) / two)
	yp := h * sum / (two * (m + b1))
	k := (b2 - b1) / h
	g := func(y T) T {
		return T(b1*(T(y*y/two)-T(yp*y))) + T(k*(T(y*y*y/three)-T(yp*y*y/two)))
	}
	return finish(local[T]{
		area: h * sum / two,
		cx:   b1/two - x0,
		cy:   h * (b1 + T(two*b2)) / (three * sum),
		ixx:  h * h * h * ((T(b1*b1) + T(four*b1*b2) + T(b2*b2)) / (thirtySix * sum)),
		iyy:  h * sum * (T(b1*b1) + T(b2*b2)) / fortyEight,
		xMax: right - x0,
		yMax: h,
		zpx:  g(h) - T(two*g(yp)), hasZpx: true,
		zpy: h * (T(b1*b1) + T(b1*b2) + T(b2*b2)) / twelve, hasZpy: true,
	})
}

// RegularPolygon is a regular polygon with a horizontal bottom edge.
//
// Frame: vertex k is at the angle -pi/2 - pi/n + 2 pi k/n (k = 0 .. n-1). The bounding
// box, the min and max of a loop over the vertices (no allocation), starts at the origin.
// Formulas (n = sides, R = circumradius): area = n R^2 sin(2 pi/n)/2,
// Ixx = Iyy = n R^4 sin(2 pi/n) (2 + cos(2 pi/n))/24, Ixy = 0; there is no Zpx and no Zpy.
// Source: textbook closed forms (read: none).
//
// Errors: NewRegularPolygon gives ErrInvalidInput; Section gives ErrOutOfRange.
type RegularPolygon[T Float] struct {
	sides        uint32
	circumradius T
}

// NewRegularPolygon checks sides (at least 3), then circumradius (finite and positive).
// Each uint32 side count of at least 3 is accepted.
func NewRegularPolygon[T Float](sides uint32, circumradius T) (RegularPolygon[T], error) {
	if err := checkInput("sides", "must be at least 3", sides >= 3); err != nil {
		return RegularPolygon[T]{}, err
	}
	if err := checkLength("circumradius", circumradius); err != nil {
		return RegularPolygon[T]{}, err
	}
	return RegularPolygon[T]{sides, circumradius}, nil
}

// Sides is the number of sides.
func (s RegularPolygon[T]) Sides() uint32 { return s.sides }

// Circumradius is the circumradius.
func (s RegularPolygon[T]) Circumradius() T { return s.circumradius }

// Section gives the polygon properties, or ErrOutOfRange.
func (s RegularPolygon[T]) Section() (Section[T], error) {
	r, nn := s.circumradius, T(s.sides)
	two, pi := fromF64[T](2), piOf[T]()
	var xMin, xMax, yMin, yMax T
	// The counter is never equal to sides inside the loop, so it cannot wrap.
	for k := uint32(0); k < s.sides; k++ {
		phi := (-pi / two) - (pi / nn) + (two * pi * T(k) / nn)
		x, y := T(r*cos(phi)), T(r*sin(phi))
		if k == 0 {
			xMin, xMax, yMin, yMax = x, x, y, y
			continue
		}
		if x < xMin {
			xMin = x
		}
		if x > xMax {
			xMax = x
		}
		if y < yMin {
			yMin = y
		}
		if y > yMax {
			yMax = y
		}
	}
	turn := two * pi / nn
	s2 := sin(turn)
	i := nn * r * r * r * r * s2 * (two + cos(turn)) / fromF64[T](24)
	return finish(local[T]{
		area: nn * r * r * s2 / two,
		cx:   -xMin, cy: -yMin,
		ixx: i, iyy: i,
		xMax: xMax - xMin, yMax: yMax - yMin,
	})
}
