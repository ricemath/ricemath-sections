package sections

// xMinusSin is x - sin x. Below 1 the direct difference cancels, so it uses the series x^3/6 (1 - x^2/20 (1 - x^2/42 (1 - ...))) with the
// factors 1/((2 n)(2 n + 1)), n from 9 down to 2, in Horner form.
func xMinusSin[T Float](x T) T {
	if x < 1 {
		x2, acc := T(x*x), T(1)
		for n := 9; n >= 2; n-- {
			den := fromF64[T](float64(2 * n * (2*n + 1)))
			acc = 1 - T(x2/den*acc)
		}
		return x * x2 / fromF64[T](6) * acc
	}
	return x - sin(x)
}

func checkHalfAngle[T Float](a T) error {
	return checkInput("half_angle", "must be finite, greater than 0 and at most pi", isFinite(a) && a > 0 && a <= piOf[T]())
}

// CircularSector is a sector of radius R and half angle a (radians), symmetric about the vertical line through its centre, the arc opening
// upward. Frame: the lower-left corner of the bounding box is the origin. The centre lies on the bottom edge when a is at most pi/2, and
// above that edge when a is larger. The half width is R when a is at least pi/2, otherwise R sin(a). Formulas: area a R^2, the centroid a
// distance 2 R sin(a) / (3 a) above the centre, Ixx = R^4/8 (2 a + sin(2 a)) - A yb^2, Iyy = R^4/8 (2 a - sin(2 a)) (the series for 2 a < 1),
// Zpy = 4 R^3 sin^2(a/2) / 3. HasZpx is false (no closed form in this library). Source: textbook closed forms of mechanics of materials
// (read: none). Errors: NewCircularSector gives ErrInvalidInput; Section gives ErrOutOfRange.
type CircularSector[T Float] struct{ radius, halfAngle T }

// NewCircularSector checks radius (finite and positive), then half_angle (finite, greater than 0 and at most pi).
func NewCircularSector[T Float](radius, halfAngle T) (CircularSector[T], error) {
	return checked(CircularSector[T]{radius, halfAngle}, checkLength("radius", radius), checkHalfAngle(halfAngle))
}

// Radius is the radius.
func (s CircularSector[T]) Radius() T { return s.radius }

// HalfAngle is the angle in radians between the axis of symmetry and one straight edge.
func (s CircularSector[T]) HalfAngle() T { return s.halfAngle }

// Section gives the sector properties (no Zpx), or ErrOutOfRange.
func (s CircularSector[T]) Section() (Section[T], error) {
	r, a, two, three, eight := s.radius, s.halfAngle, fromF64[T](2), fromF64[T](3), fromF64[T](8)
	area := a * r * r
	yb := two * r * r * r * sin(a) / three / area
	s2, r4 := sin(two*a), r*r*r*r
	ixxO := r4 / eight * (T(two*a) + s2)
	iyy := r4 / eight * xMinusSin(two*a)
	xw := r
	if a < piOf[T]()/two {
		xw = r * sin(a)
	}
	yMin := min(r*cos(a), 0)
	sh := sin(a / two)
	return finish(local[T]{
		area: area, cx: xw, cy: yb - yMin, ixx: ixxO - T(area*yb*yb), iyy: iyy, xMax: two * xw, yMax: r - yMin,
		zpy: two * (two * r * r * r * sh * sh / three), hasZpy: true,
	})
}

// Semicircle is a half disc of diameter d, flat side down. Frame: the bounding box is [0, d] x [0, d/2]. Formulas, with R = d/2: area
// pi R^2 / 2, the centroid 4 R / (3 pi) above the flat side, Ixx = (pi/8 - 8/(9 pi)) R^4, Iyy = pi R^4 / 8, Zpy = 2 R^3 / 3. HasZpx is false.
// Source: textbook closed forms (read: none). Errors: NewSemicircle gives ErrInvalidInput; Section gives ErrOutOfRange.
type Semicircle[T Float] struct{ diameter T }

// NewSemicircle checks that diameter is finite and positive.
func NewSemicircle[T Float](diameter T) (Semicircle[T], error) {
	return checked(Semicircle[T]{diameter}, checkLength("diameter", diameter))
}

// Diameter is the diameter of the flat side.
func (s Semicircle[T]) Diameter() T { return s.diameter }

// Section gives the semicircle properties (no Zpx), or ErrOutOfRange.
func (s Semicircle[T]) Section() (Section[T], error) {
	d, pi, two, three, four, eight, nine := s.diameter, piOf[T](), fromF64[T](2), fromF64[T](3), fromF64[T](4), fromF64[T](8), fromF64[T](9)
	r := d / two
	r4 := r * r * r * r
	return finish(local[T]{
		area: pi * r * r / two, cx: r, cy: four * r / (three * pi), ixx: (T(pi/eight) - eight/(nine*pi)) * r4, iyy: pi * r4 / eight,
		xMax: d, yMax: r, zpy: two * r * r * r / three, hasZpy: true,
	})
}
