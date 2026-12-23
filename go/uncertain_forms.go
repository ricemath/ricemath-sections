package sections

import "math"

// The forms with the ending U take one Measured for each input, in the order of the plain
// function. The forms with the ending Propagate take slices of values and standard
// deviations, an optional correlation matrix (nil: identity) and give the full gradient.
// The value is the plain result (same bits); the derivatives are calculated in float64 and
// rounded once. A plain call does not use this file.

func oneU[T Float](m Measured[T], f func([]T, []T, [][]T) (Propagated[T], error)) (Uncertain[T], error) {
	v, s := split(m)
	p, err := f(v, s, nil)
	return p.Output, err
}

func twoU[T Float](a, b Measured[T], f func([]T, []T, [][]T) (Propagated[T], error)) (Uncertain[T], error) {
	v, s := split(a, b)
	p, err := f(v, s, nil)
	return p.Output, err
}

// TorsionCircleU is TorsionCircle with an uncertain diameter.
func TorsionCircleU[T Float](diameter Measured[T]) (Uncertain[T], error) {
	return oneU(diameter, TorsionCirclePropagate[T])
}

// TorsionCirclePropagate is TorsionCircle with slices ([diameter]), an optional correlation
// matrix and the gradient.
func TorsionCirclePropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, err := prep(values, stdDev, corr, []string{"diameter"})
	if err != nil {
		return Propagated[T]{}, err
	}
	value, err := TorsionCircle(values[0])
	if err != nil {
		return Propagated[T]{}, err
	}
	d := p.v[0]
	g := []float64{math.Pi / 8 * d * d * d}
	var w *Warning
	if nearZero(d, p.sd[0]) {
		w = nearLimit("diameter")
	}
	return single(value, g, p.stdOf(g), w)
}

// TorsionHollowCircleU is TorsionHollowCircle with uncertain inputs (diameter, thickness).
func TorsionHollowCircleU[T Float](diameter, thickness Measured[T]) (Uncertain[T], error) {
	return twoU(diameter, thickness, TorsionHollowCirclePropagate[T])
}

// TorsionHollowCirclePropagate is TorsionHollowCircle with slices ([diameter, thickness]),
// an optional correlation matrix and the gradient. The warning names thickness when the wall
// is within 2 standard deviations of half the diameter (or of 0).
func TorsionHollowCirclePropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, err := prep(values, stdDev, corr, []string{"diameter", "thickness"})
	if err != nil {
		return Propagated[T]{}, err
	}
	value, err := TorsionHollowCircle(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	d, t := p.v[0], p.v[1]
	di := d - 2*t
	sum := float64(d*d) + float64(di*di)
	g := []float64{
		math.Pi / 8 * t * (sum + float64((d-t)*(2*d+2*di))),
		math.Pi / 8 * (float64(di*sum) - float64(4*t*(d-t)*di)),
	}
	// The wall relation: di = d - 2 t must stay above 0.
	rho := 0.0
	if p.r != nil {
		rho = p.r[0][1]
	}
	varDi := float64(p.sd[0]*p.sd[0]) + float64(4*p.sd[1]*p.sd[1]) - float64(4*rho*p.sd[0]*p.sd[1])
	sdDi := math.Sqrt(math.Max(varDi, 0))
	var w *Warning
	switch {
	case nearZero(d, p.sd[0]):
		w = nearLimit("diameter")
	case nearZero(t, p.sd[1]) || nearZero(di, sdDi):
		w = nearLimit("thickness")
	}
	return single(value, g, p.stdOf(g), w)
}

// TorsionEllipseU is TorsionEllipse with uncertain inputs (width, height).
func TorsionEllipseU[T Float](width, height Measured[T]) (Uncertain[T], error) {
	return twoU(width, height, TorsionEllipsePropagate[T])
}

// TorsionEllipsePropagate is TorsionEllipse with slices ([width, height]), an optional
// correlation matrix and the gradient.
func TorsionEllipsePropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, err := prep(values, stdDev, corr, []string{"width", "height"})
	if err != nil {
		return Propagated[T]{}, err
	}
	value, err := TorsionEllipse(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	a, b := p.v[0]/2, p.v[1]/2
	q := float64(a*a) + float64(b*b)
	da := math.Pi * a * a * b * b * b * (float64(a*a) + float64(3*b*b)) / float64(q*q)
	db := math.Pi * a * a * a * b * b * (float64(3*a*a) + float64(b*b)) / float64(q*q)
	g := []float64{da / 2, db / 2}
	var w *Warning
	switch {
	case nearZero(p.v[0], p.sd[0]):
		w = nearLimit("width")
	case nearZero(p.v[1], p.sd[1]):
		w = nearLimit("height")
	}
	return single(value, g, p.stdOf(g), w)
}

// TorsionEquilateralTriangleU is TorsionEquilateralTriangle with an uncertain side.
func TorsionEquilateralTriangleU[T Float](side Measured[T]) (Uncertain[T], error) {
	return oneU(side, TorsionEquilateralTrianglePropagate[T])
}

// TorsionEquilateralTrianglePropagate is TorsionEquilateralTriangle with slices ([side]), an
// optional correlation matrix and the gradient.
func TorsionEquilateralTrianglePropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, err := prep(values, stdDev, corr, []string{"side"})
	if err != nil {
		return Propagated[T]{}, err
	}
	value, err := TorsionEquilateralTriangle(values[0])
	if err != nil {
		return Propagated[T]{}, err
	}
	s := p.v[0]
	g := []float64{math.Sqrt(3) / 20 * s * s * s}
	var w *Warning
	if nearZero(s, p.sd[0]) {
		w = nearLimit("side")
	}
	return single(value, g, p.stdOf(g), w)
}

// rectangleFormula gives J of a rectangle by the formula with big as the long side, written
// for any big, small, and the two derivatives.
func rectangleFormula(big, small float64) (j, dBig, dSmall float64) {
	const lambda5 = 1.0045237627951396
	rho := big / small
	var tail, dTail float64
	for n := 1.0; n < 4002; n += 2 {
		x := n * math.Pi * rho
		if x > 700 {
			break
		}
		e := math.Exp(x)
		n5 := n * n * n * n * n
		term := 2 / (e + 1) / n5
		tail += term
		dTail -= 2 * n * math.Pi * e / float64((e+1)*(e+1)) / n5
		if term <= 8.673617379884035e-19*lambda5 {
			break
		}
	}
	pi2 := math.Pi * math.Pi
	k := 64 / float64(pi2*pi2*math.Pi)
	s2 := small * small
	s3 := s2 * small
	j = big*s3/3 - float64(k*s3*small*(lambda5-tail))
	dBig = s3/3 + float64(k*s3*dTail)
	dSmall = float64(big*s2) - float64(4*k*s3*(lambda5-tail)) - float64(k*s2*big*dTail)
	return j, dBig, dSmall
}

// rectangleCorner gives the gradient and the std_dev at the seam width = height: the full
// gradient of the side that gives u, scaled by (u + s) / u, and std_dev u + s. m is the seam
// point. A step s larger than 0.01 u is a jump.
func rectangleCorner(p prepared, ga, gb []float64, m float64) (g []float64, sd float64, err error) {
	ua, ub := p.stdOf(ga), p.stdOf(gb)
	gu, u := gb, ub
	if ua >= ub {
		gu, u = ga, ua
	}
	// The step of J across the seam: the value of side A and of side B at the seam point.
	// The two sides are the same formula there, so the step is 0.
	jA, _, _ := rectangleFormula(m, m)
	jB, _, _ := rectangleFormula(m, m)
	step := math.Abs(jA - jB)
	if step > 0.01*u {
		return nil, 0, &UnavailableError{"J has a jump at width = height"}
	}
	total := u + step
	scale := 1.0
	if u > 0 {
		scale = total / u
	}
	return []float64{gu[0] * scale, gu[1] * scale}, total, nil
}

// TorsionRectangleU is TorsionRectangle with uncertain inputs (width, height). The plain
// function swaps the two at width = height: a corner (the step is 0), shown by the warning.
func TorsionRectangleU[T Float](width, height Measured[T]) (Uncertain[T], error) {
	return twoU(width, height, TorsionRectanglePropagate[T])
}

// TorsionRectanglePropagate is TorsionRectangle with slices ([width, height]), an optional
// correlation matrix and the gradient. Within 2 standard deviations of width = height the
// result is a corner: the std_dev is u + s (u: the larger std_dev of the two sides, s: the
// step of J at the seam), the gradient is that of the side that gives u, scaled by (u + s) / u.
// A step larger than 0.01 u is a jump: the error is an *UnavailableError.
func TorsionRectanglePropagate[T Float](values, stdDev []T, corr [][]T) (Propagated[T], error) {
	p, err := prep(values, stdDev, corr, []string{"width", "height"})
	if err != nil {
		return Propagated[T]{}, err
	}
	value, err := TorsionRectangle(values[0], values[1])
	if err != nil {
		return Propagated[T]{}, err
	}
	w, h := p.v[0], p.v[1]
	// Side A: width is the long side. Side B: height is the long side.
	_, aBig, aSmall := rectangleFormula(w, h)
	_, bBig, bSmall := rectangleFormula(h, w)
	ga, gb := []float64{aBig, aSmall}, []float64{bSmall, bBig}
	plainSide := gb
	if w >= h {
		plainSide = ga
	}
	rho := 0.0
	if p.r != nil {
		rho = p.r[0][1]
	}
	varDiff := float64(p.sd[0]*p.sd[0]) + float64(p.sd[1]*p.sd[1]) - float64(2*rho*p.sd[0]*p.sd[1])
	sdDiff := math.Sqrt(math.Max(varDiff, 0))
	var warning *Warning
	switch {
	case nearZero(w, p.sd[0]):
		warning = nearLimit("width")
	case nearZero(h, p.sd[1]):
		warning = nearLimit("height")
	}
	g, sd := plainSide, p.stdOf(plainSide)
	if sdDiff > 0 && math.Abs(w-h) <= 2*sdDiff {
		var cerr error
		if g, sd, cerr = rectangleCorner(p, ga, gb, (w+h)/2); cerr != nil {
			return Propagated[T]{}, cerr
		}
		if warning == nil {
			warning = nearLimit("width")
		}
	}
	return single(value, g, sd, warning)
}

// UncertainMoments holds the three outputs of ShiftU and RotateU: each is available or has
// an Err.
type UncertainMoments[T Float] struct{ Ixx, Iyy, Ixy Uncertain[T] }

// MomentsPropagated is the result of ShiftPropagate and RotatePropagate: the outputs and,
// for each output (Ixx, Iyy, Ixy), the full gradient over the inputs.
type MomentsPropagated[T Float] struct {
	Output UncertainMoments[T]
	// Gradient[k][i] is the derivative of output k with respect to input i.
	Gradient [3][]T
}

func momentsOut[T Float](plain Moments[T], grads [3][]float64, p prepared) MomentsPropagated[T] {
	var out MomentsPropagated[T]
	out.Output = UncertainMoments[T]{
		Ixx: finishOut(plain.Ixx, p.stdOf(grads[0]), nil),
		Iyy: finishOut(plain.Iyy, p.stdOf(grads[1]), nil),
		Ixy: finishOut(plain.Ixy, p.stdOf(grads[2]), nil),
	}
	for k, g := range grads {
		out.Gradient[k] = gradientOf[T](g)
	}
	return out
}

// ShiftU is Shift with uncertain inputs, in the order ixx, iyy, ixy, area, dx, dy.
func ShiftU[T Float](ixx, iyy, ixy, area, dx, dy Measured[T]) (UncertainMoments[T], error) {
	v, s := split(ixx, iyy, ixy, area, dx, dy)
	p, err := ShiftPropagate(v, s, nil)
	return p.Output, err
}

// ShiftPropagate is Shift with slices ([ixx, iyy, ixy, area, dx, dy]), an optional
// correlation matrix and the gradient of each output.
func ShiftPropagate[T Float](values, stdDev []T, corr [][]T) (MomentsPropagated[T], error) {
	p, err := prep(values, stdDev, corr, []string{"ixx", "iyy", "ixy", "area", "dx", "dy"})
	if err != nil {
		return MomentsPropagated[T]{}, err
	}
	plain := Shift(Moments[T]{values[0], values[1], values[2]}, values[3], values[4], values[5])
	a, dx, dy := p.v[3], p.v[4], p.v[5]
	grads := [3][]float64{
		{1, 0, 0, dy * dy, 0, 2 * a * dy},
		{0, 1, 0, dx * dx, 2 * a * dx, 0},
		{0, 0, 1, dx * dy, a * dy, a * dx},
	}
	return momentsOut(plain, grads, p), nil
}

// RotateU is Rotate with uncertain inputs, in the order ixx, iyy, ixy, angle (radians).
func RotateU[T Float](ixx, iyy, ixy, angle Measured[T]) (UncertainMoments[T], error) {
	v, s := split(ixx, iyy, ixy, angle)
	p, err := RotatePropagate(v, s, nil)
	return p.Output, err
}

// RotatePropagate is Rotate with slices ([ixx, iyy, ixy, angle]), an optional correlation
// matrix and the gradient of each output. The formula is smooth at angle 0: no seam.
func RotatePropagate[T Float](values, stdDev []T, corr [][]T) (MomentsPropagated[T], error) {
	p, err := prep(values, stdDev, corr, []string{"ixx", "iyy", "ixy", "angle"})
	if err != nil {
		return MomentsPropagated[T]{}, err
	}
	plain := Rotate(Moments[T]{values[0], values[1], values[2]}, values[3])
	ixx, iyy, ixy, ang := p.v[0], p.v[1], p.v[2], p.v[3]
	s, c := math.Sincos(2 * ang)
	half := (ixx - iyy) * 0.5
	outXY := float64(half*s) + float64(ixy*c)
	grads := [3][]float64{
		{0.5 + 0.5*c, 0.5 - 0.5*c, -s, -2 * outXY},
		{0.5 - 0.5*c, 0.5 + 0.5*c, s, 2 * outXY},
		{0.5 * s, -0.5 * s, c, 2 * (float64(half*c) - float64(ixy*s))},
	}
	return momentsOut(plain, grads, p), nil
}
