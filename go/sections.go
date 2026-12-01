// Package sections gives the geometry of plane cross sections. It is unit-neutral and is a
// port of the Rust crate of this repository.
package sections

import "math"

// Version is the version of the package, the same as the version of the Rust crate.
const Version = "0.1.0"

// Float is the set of float types of the package.
type Float interface{ ~float32 | ~float64 }

// Section holds the geometric properties of a plane section. The fields have the meaning of
// the fields of the Rust Section.
type Section[T Float] struct {
	Area, Cx, Cy                   T // area and centroid
	Ixx, Iyy, Ixy, Polar           T // centroidal second moments
	I1, I2, Theta                  T // principal moments and angle of the first axis
	Rx, Ry, R1, R2                 T // radii of gyration
	CLeft, CRight, CBottom, CTop   T // distances from the centroid to the bounding box
	ZxBottom, ZxTop, ZyLeft        T // elastic section moduli
	ZyRight                        T
	Zpx, Zpy                       T    // plastic moduli, valid when HasZpx, HasZpy
	HasZpx, HasZpy                 bool // whether the shape has a closed form
}

// Plastic holds the plastic moduli and the equal-area lines of a polygon.
type Plastic[T Float] struct{ Zpx, Zpy, XPna, YPna T }

// Shape is a shape that gives its section properties.
type Shape[T Float] interface{ Section() (Section[T], error) }

// Moments holds three second moments of area about one pair of perpendicular axes.
type Moments[T Float] struct{ Ixx, Iyy, Ixy T }

// Principal holds the principal second moments (I2 <= I1) and the angle from the x axis to
// the axis of I1, counterclockwise, in (-pi/2, pi/2].
type Principal[T Float] struct{ I1, I2, Theta T }

// The conversions T(x*y) forbid a fused multiply-add, so results match on every architecture.

// Shift moves centroidal moments to parallel axes through a point from which the centroid is
// at (dx, dy).
func Shift[T Float](m Moments[T], area, dx, dy T) Moments[T] {
	return Moments[T]{
		Ixx: m.Ixx + T(area*dy*dy),
		Iyy: m.Iyy + T(area*dx*dx),
		Ixy: m.Ixy + T(area*dx*dy),
	}
}

// Rotate gives the moments of the same area about axes turned by angle (radians,
// counterclockwise) from x, y.
func Rotate[T Float](m Moments[T], angle T) Moments[T] {
	// A zero rotation returns the input unchanged, so it adds no rounding error.
	if angle == 0 {
		return m
	}
	a2 := angle + angle
	s, c := sin(a2), cos(a2)
	mean := T((m.Ixx + m.Iyy) * 0.5)
	half := T((m.Ixx - m.Iyy) * 0.5)
	return Moments[T]{
		Ixx: mean + T(half*c) - T(m.Ixy*s),
		Iyy: mean - T(half*c) + T(m.Ixy*s),
		Ixy: T(half*s) + T(m.Ixy*c),
	}
}

// PrincipalOf gives the principal moments and the angle of the first principal axis. When
// Ixy is 0, the angle is 0 (Ixx >= Iyy) or pi/2.
func PrincipalOf[T Float](m Moments[T]) Principal[T] {
	halfPi := T(piOf[T]() * 0.5)
	if m.Ixy == 0 {
		if m.Ixx >= m.Iyy {
			return Principal[T]{I1: m.Ixx, I2: m.Iyy}
		}
		return Principal[T]{I1: m.Iyy, I2: m.Ixx, Theta: halfPi}
	}
	mean := T((m.Ixx + m.Iyy) * 0.5)
	r := hypot(T((m.Ixx-m.Iyy)*0.5), m.Ixy)
	theta := T(atan2(-(m.Ixy+m.Ixy), m.Ixx-m.Iyy) * 0.5)
	if theta <= -halfPi {
		// The rounded angle is the excluded end of the range: give the other end (same axis).
		theta = halfPi
	}
	return Principal[T]{I1: mean + r, I2: mean - r, Theta: theta}
}

// The math functions work in float64 and round once to T.

func sin[T Float](x T) T      { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T      { return T(math.Cos(float64(x))) }
func atan2[T Float](y, x T) T { return T(math.Atan2(float64(y), float64(x))) }
func hypot[T Float](x, y T) T { return T(math.Hypot(float64(x), float64(y))) }
func sqrt[T Float](x T) T     { return T(math.Sqrt(float64(x))) }

// fromF64 converts a float64 variable, as the Rust T::from_f64 does.
func fromF64[T Float](c float64) T { return T(c) }

func piOf[T Float]() T { return fromF64[T](math.Pi) }
