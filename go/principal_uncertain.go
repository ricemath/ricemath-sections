package sections

import "math"

// The uncertain form of principal. It is the Go port of the Rust functions principal_u and
// principal_propagate (src/transform.rs): the same seams, the same warning and the same
// unavailable theta. The plain value is PrincipalOf (same bits); the derivatives are in float64.

// UncertainPrincipal is Principal with an uncertainty for each output. Theta.Err is an
// *UnavailableError where the angle is not defined.
type UncertainPrincipal[T Float] struct{ I1, I2, Theta Uncertain[T] }

// PrincipalPropagated is the result of PrincipalPropagate: the outputs and, for each output
// (I1, I2, Theta), the full gradient over (Ixx, Iyy, Ixy).
type PrincipalPropagated[T Float] struct {
	Output   UncertainPrincipal[T]
	Gradient [3][3]T
}

// PrincipalU is PrincipalOf with uncertain Ixx, Iyy and Ixy (each a Measured, in that order).
func PrincipalU[T Float](ixx, iyy, ixy Measured[T]) (UncertainPrincipal[T], error) {
	v, s := split(ixx, iyy, ixy)
	p, err := PrincipalPropagate(v, s, nil)
	return p.Output, err
}

// PrincipalPropagate is PrincipalOf with slices ([ixx, iyy, ixy]), an optional correlation
// matrix (nil: identity) and the gradient. Theta jumps by pi where ixy = 0 and ixx < iyy, and
// is unavailable there within 2 standard deviations of ixy = 0, and at ixx = iyy, ixy = 0.
// At the cone ixx = iyy, ixy = 0 the outputs I1 and I2 have a corner: they get the warning
// near_limit on ixx when r is within 2 standard deviations of 0.
func PrincipalPropagate[T Float](values, stdDev []T, corr [][]T) (PrincipalPropagated[T], error) {
	p, err := prep(values, stdDev, corr, []string{"ixx", "iyy", "ixy"})
	if err != nil {
		return PrincipalPropagated[T]{}, err
	}
	plain := PrincipalOf(Moments[T]{Ixx: values[0], Iyy: values[1], Ixy: values[2]})
	d, c := p.v[0]-p.v[1], p.v[2]
	r := math.Hypot(d*0.5, c)
	// r = 0 is the cone: take the symmetric subgradient 0 for the r part.
	gd, gc := 0.0, 0.0
	if r > 0 {
		gd, gc = d*0.25/r, c/r
	}
	g1 := []float64{0.5 + gd, 0.5 - gd, gc}
	g2 := []float64{0.5 - gd, 0.5 + gd, -gc}
	q := d*d + 4*c*c
	g3 := []float64{c / q, -c / q, -d / q}

	sdA, sdB := p.stdOf([]float64{0.5, -0.5, 0}), p.stdOf([]float64{0, 0, 1})
	sdDc := math.Sqrt(sdA*sdA + sdB*sdB)
	var warn *Warning
	if r-2*sdDc <= 0 {
		warn = nearLimit("ixx")
	}
	jump := q == 0 || (d < 0 && p.sd[2] > 0 && math.Abs(c)-2*p.sd[2] <= 0)

	var theta Uncertain[T]
	if jump {
		nan := T(math.NaN())
		theta = Uncertain[T]{Value: nan, StdDev: nan, Err: &UnavailableError{
			"theta jumps by pi where ixy = 0 and ixx < iyy, and is undefined at ixx = iyy, ixy = 0",
		}}
	} else {
		theta = finishOut(plain.Theta, p.stdOf(g3), nil)
	}
	var g3t [3]T
	for i := range g3t {
		g3t[i] = T(math.NaN())
		if theta.Err == nil {
			g3t[i] = T(g3[i])
		}
	}
	var grad [3][3]T
	for i := range 3 {
		grad[0][i] = T(g1[i])
		grad[1][i] = T(g2[i])
		grad[2][i] = g3t[i]
	}
	return PrincipalPropagated[T]{
		Output: UncertainPrincipal[T]{
			I1:    finishOut(plain.I1, p.stdOf(g1), warn),
			I2:    finishOut(plain.I2, p.stdOf(g2), warn),
			Theta: theta,
		},
		Gradient: grad,
	}, nil
}
