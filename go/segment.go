package sections

// gl16 holds the positive nodes and weights of the 16-point Gauss-Legendre rule. Each pair (x, w) stands for the nodes +x and -x. The
// digits are those of spec/circular_segment.yaml.
var gl16 = [8][2]float64{
	{0.09501250983763744, 0.1894506104550685},
	{0.2816035507792589, 0.18260341504492358},
	{0.45801677765722737, 0.16915651939500254},
	{0.6178762444026438, 0.14959598881657674},
	{0.755404408355003, 0.12462897125553388},
	{0.8656312023878318, 0.09515851168249279},
	{0.9445750230732326, 0.062253523938647894},
	{0.9894009349916499, 0.027152459411754096},
}

// CircularSegment is the area between a horizontal chord and its arc, for radius R and half angle a (radians). Frame: the center of the
// circle is the origin, the chord is at y = R cos a and the arc runs from pi/2 - a to pi/2 + a, then the section is moved so the lower-left
// corner of the bounding box is the origin. The bounding box is [0, 2 xw] x [0, 2 R sin^2(a/2)], with xw = R when a >= pi/2 and xw = R sin a
// otherwise. The centroid lies on the axis of symmetry, and Cy is the distance from the chord up to the centroid. Formulas: for a <= pi/2,
// strips at x = R sin u with a 16-point Gauss-Legendre rule, because the closed forms cancel there; above pi/2, A = R^2/2 (2 a - sin 2a)
// and the closed second moments. Both use Zpy = 4 R^3 sin^4(a/2) (2 + cos a) / 3; HasZpx is false. Source: textbook closed forms (read:
// none). Errors: NewCircularSegment gives ErrInvalidInput; Section gives ErrOutOfRange.
type CircularSegment[T Float] struct{ radius, halfAngle T }

// NewCircularSegment checks radius (finite and positive), then half_angle (finite, greater than 0 and at most pi).
func NewCircularSegment[T Float](radius, halfAngle T) (CircularSegment[T], error) {
	return checked(CircularSegment[T]{radius, halfAngle}, checkLength("radius", radius), checkHalfAngle(halfAngle))
}

// Radius is the radius of the circle.
func (s CircularSegment[T]) Radius() T { return s.radius }

// HalfAngle is half the central angle, in radians.
func (s CircularSegment[T]) HalfAngle() T { return s.halfAngle }

// Section gives the segment properties (no Zpx), or ErrOutOfRange.
func (s CircularSegment[T]) Section() (Section[T], error) {
	r, alpha, two, three, four := s.radius, s.halfAngle, fromF64[T](2), fromF64[T](3), fromF64[T](4)
	halfPi := piOf[T]() * 0.5
	var area, cy, ixx, iyy T
	if alpha <= halfPi {
		area, cy, ixx, iyy = stripSegment(r, alpha)
	} else {
		area, cy, ixx, iyy = closedSegment(r, alpha)
	}
	xw := r
	if alpha < halfPi {
		xw = r * sin(alpha)
	}
	sh := sin(alpha / two)
	sh2 := sh * sh
	return finish(local[T]{
		area: area, cx: xw, cy: cy, ixx: ixx, iyy: iyy, xMax: two * xw, yMax: two * r * sh2,
		zpy: four * r * r * r * sh2 * sh2 * (two + cos(alpha)) / three, hasZpy: true,
	})
}

// stripSegment gives (area, centroid above the chord, Ixx, Iyy) for a half angle of at most pi/2.
func stripSegment[T Float](r, alpha T) (area, cy, ixx, iyy T) {
	two, three := fromF64[T](2), fromF64[T](3)
	var sa, sm, si, sj T
	for _, p := range gl16 {
		u := alpha * fromF64[T](p[0])
		cu, su := cos(u), sin(u)
		// cos u - cos a, as a product, so a small half angle does not cancel.
		h := two * sin(T(alpha+u)*0.5) * sin(T(alpha-u)*0.5)
		f := fromF64[T](p[1]) * alpha * cu
		sa += T(two * f * h)
		sm += T(f * h * h)
		si += T(two * f * h * h * h / three)
		sj += T(two * f * su * su * h)
	}
	r2 := r * r
	area, cb, r4 := r2*sa, r*(sm/sa), r2*r2
	return area, cb, T(r4*si) - T(area*cb*cb), r4 * sj
}

// closedSegment gives the closed forms for a half angle above pi/2, in the same order as stripSegment.
func closedSegment[T Float](r, alpha T) (area, cy, ixx, iyy T) {
	two, three, six, eight := fromF64[T](2), fromF64[T](3), fromF64[T](6), fromF64[T](8)
	sa, ca, s2 := sin(alpha), cos(alpha), sin(two*alpha)
	r2 := r * r
	r4 := r2 * r2
	area = r2 / two * (T(two*alpha) - s2)
	yb := two * r2 * r * sa * sa * sa / three / area
	ixxO := T(r4/eight*(T(two*alpha)+s2)) - T(r4*sa*ca*ca*ca/two)
	iyy = T(r4/eight*(T(two*alpha)-s2)) - T(r4*ca*sa*sa*sa/six)
	return area, yb - T(r*ca), ixxO - T(area*yb*yb), iyy
}
